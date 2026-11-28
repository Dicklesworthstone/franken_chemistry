# R5 consolidation log · C-R5

Marching order: `planning/brenner/intake/MO-CONSOL-R5.md`. Consolidator: C-R5 (Claude).

Inputs:
- the plan at `7524191`: 15,203 lines, SHA-256 `dad53cdb53d9f66e…`, the hash J-DEL recorded;
- `R5_FIX_INTEGRATION_BRIEF.md`;
- the four fix logs: `R5_FIX_J-DEL_LOG.md`, `R5_FIX_J-STAT1_LOG.md`, `R5_FIX_J-STAT2_LOG.md` and `R5_FIX_J-EPI_LOG.md`.

Output: the plan at 15,206 lines (SHA-256 `e77a9130a7443aee…`, which includes one concurrent edit by another writer,
§9 item 5) and this log.

**Method:**
- Every plan change was an exact-string Edit: 37 hunks against `7524191`, with 57 lines added and 54 removed.
- No file was deleted. No ID was minted or renumbered; block 380–389 and PD-365–369 are unused.
- `planning/tools/check_beads_dag.py` is unmodified (SHA-256 `56232cb3c8ce9150…`, the hash J-DEL recorded). Its
  claims match its code (§1.1), so the MO's one licence to edit it did not apply.

Scratch files are in `$TMPDIR/c-r5/` (`/var/folders/vt/n2xyn_s51b97_j3yh2qbqcnc0000gn/T/c-r5/`). All are read-only
with respect to the repo:

| File | Purpose |
|---|---|
| `plan_wdiff0.txt`, `plan_wdiff.txt`, `checker_diff.txt` | The integrator diffs reviewed (`git diff 11e549e 7524191`) |
| `recompute.py` → `recompute_out.txt` | Every number the integrators added (numpy, scipy) |
| `gf54.py` | GF-54's three Stefan cases |
| `m1.md`, `m2.md`, `m3.md` | Mutated plans fed to the bead checker |
| `count.py` | The task 4 recount (imports `planning/tools/plan_beads_parse.py`) |
| `sweep.py` | The residue sweep, with hit counts at `7524191` and at the end |
| `presence.py` | The task 3a check for concurrent-write losses |

## 1. Hunk review

I read `git diff 11e549e 7524191 -- COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/tools/` hunk by hunk
against each finding and its log entry.

- Every integrator edit matches its log.
- Each log's section-5 re-verification holds: J-DEL 88 locations, J-STAT1 77 edits, J-STAT2 49 sites, J-EPI 20
  blocks.
- No integrator edit was reversed. The corrections in §2 are residue the integrators left, plus the items they handed
  to consolidation.

### 1.1 The six High findings

| Finding | Owner | What landed | Evidence | Verdict |
|---|---|---|---|---|
| R5-agy_1-01 | J-DEL | BD-183 is the no-runner host-availability recorder ("BD-183 records host availability. The host-availability record changes the forms of …"). The M1 beads that run the worker carry no-runner forms. KILL-WK-03 names three branches: G-WK-00 failure, measured G-WK-01 miss, and G-WK-01 `Unavailable`. G-WK-07 keeps its own status (ADR-112). | The checker's NR, NR_HOST and NR_WK0 projections pass. The controls "no-runner host forms use the later BD-082 recorder" and "no-runner host forms omit their recorder" refuse; the latter names BD-081, -082, -088, -097, -110, -130, -132, -136, -183, -186, -606 and -607. Mutation m2 (BD-183's declared recorder phrase removed) exits 1. | Correct |
| R5-agy_1-02 | J-DEL | The checker exits non-zero on failure. It parses shelved-input forms at clause level, adds the Sall+D3, Sall+D3+WK1 and no-runner projections, adds the R5 controls, and checks BD-187's widest form. | I read `check_beads_dag.py` in full. It ends with `sys.exit(0 if ok_all else 1)` and runs 75 projections and 29 controls. Every claim in §56.1, §56.7 and BD-003 corresponds to a check in the code. Mutations: m1 (BD-187's `**widest D-003 freeze form**` marker removed) exits 1, m2 exits 1, and m3 (gated BD-169 named as a Scoped D-003 producer) exits 1. The real plan exits 0. | Correct; the tool claims no check it does not run, so it was not edited |
| R5-cod_1-01 | J-STAT1 | G-RUNG-140 is split into the GR-8 endpoint-risk record and a separate `UtilityComparison` ("A comparative win creates no `EndpointValidation`"). KILL-RUNG-01, KILL-RUNG-40 and KILL-WEDGE-12 are utility kills that revoke no grant. | Rule 1 holds at every rewritten site. Twelve sites elsewhere still made grants depend on the utility gate, or still downgraded authority on a utility kill. | Correct; residue fixed (C1–C3) |
| R5-cod_1-02 | J-STAT1 | §20A.6 "one seal before any shared outcome". BD-306 seals the designs at month 9, BD-307 checks the seals, and BD-309 adopts BD-306's design or names untouched disjoint clusters. | The transient BD-307 → BD-309 edge that J-STAT1 noted is absent. The WP draws-on check passes, with the largest WP SCC at 35. | Correct |
| R5-cod_1-03 | J-STAT1 | G-CLM-71: the PD-121 winner's-curse truth law and envelope, the PD-170 island and PD-120. | python3, against the plan's stated values:<br>- P(\|e\| ≤ 3) = 0.9973 (plan "0.997"); the honest arm's P[≥ 34/37] = 0.9999967 (plan "> 0.9999").<br>- PD-170 random holdout 0.9988 (plan "about 0.999").<br>- PD-121 per-frame P[≥ 34/37] = 0.0041, by integration over the top-37 threshold's Beta law. A Monte Carlo run agrees: 6 of 1,200 frames, mean per-unit success 0.724.<br>- Envelope P[X ≤ 5] for X ~ Bin(400, 0.0041) = 0.99335 (≤ 4: 0.974; ≤ 6: 0.9985). The mutant that scores picks as unselected has P[X ≤ 5] = 0.<br>- Three-point truth law: 299 of 300 frames reach ≥ 34/37.<br>- PD-120: 0.99²⁰ = 0.818. | Correct |
| R5-cod_1-04 | J-STAT2 | DUR4 counts independent units (the lot, unless a clustered law is admitted); a new computed paragraph. | 0.95¹² = 0.540360; 0.95⁵⁹ = 0.048495; 1 − 0.05^(1/12) = 0.220922 (equal to the Beta(1, 12) 0.95 quantile); 1 − 0.05^(1/59) = 0.049508; one failure in 93 gives 0.049994. Every value matches the plan's table. | Correct |

### 1.2 The other 26 findings

| Finding | Owner | Evidence | Verdict |
|---|---|---|---|
| R5-agy_1-03 | J-DEL | BD-026's tool registry lists `rch` and `sbh`, as §44.5 and §46.5 require | Correct |
| R5-agy_1-04 | J-DEL | The candidate is pinned: `candidate=$(git rev-parse --verify HEAD) && cargo xtask dsr-qualify "$candidate"`. I checked the citations read-only at `doodlestein_self_releaser@e58169f330`:<br>- `dsr:6665–6676, 6725–6736`: the `--work-dir` option;<br>- `src/quality_gates.sh:405–407`: cd into the work dir;<br>- `:673–689`: the run dir under `DSR_QUALITY_LOG_DIR`, and the source snapshot;<br>- `:732–734`: `DSR_QUALITY_RUN_DIR` exported. | Correct (rule 7) |
| R5-agy_1-05 | J-DEL | The licence check covers the normal, build and workspace-member dev-dependency closures (§47.2, G-SUB-10, BD-026) | Correct |
| R5-agy_1-06 | J-DEL | The harness manifest sets `exclude = ["a-star-check"]`, and the nested lock is checked | Correct |
| R5-agy_1-07 | J-DEL | `[[debt]]` and `[[amendment]]` have a persisted schema; PD-252 | Correct |
| R5-cc_5-03 | J-DEL | KILL-WK-03's definition names its three branches | Correct |
| R5-cc_5-04 | J-DEL | "G-WK-07 remains an independent performance measurement" | Correct |
| R5-cc_5-08 | J-DEL | BD-027 tests its own nonzero status. BD-603 plants an Actions-sourced receipt. | Correct (rule 7) |
| R5-cc_5-09 | J-DEL | §54.4 cites KILL-RUNG-40 and "G-CLM-72 (M2; R5 review)" by ID and phase | Correct (rule 8) |
| R5-cc_5-10 | J-DEL | Merged into R5-agy_1-02. BD-003 names the R4 and R5 planted manifest families. | Correct |
| R5-cod_1-05 | J-STAT1 | Recomputed:<br>- the smallest n with 0.5ⁿ ≤ 0.05/k is 5, 6 and 7 at k = 1, 3 and 6;<br>- Bin(200, 0.05): P(≤ 17) = 0.9879, P(≤ 18) = 0.9942;<br>- Bin(200, 0.8): P(X < 146) = 0.0066 and P(X < 147) = 0.0103, as stated;<br>- BD-505: P(Bin(500, 0.01) ≤ 11) = 0.994792 and P(Bin(500, 0.05) ≤ 11) = 0.001144. | Correct |
| R5-cod_1-06 | J-STAT1 | §9.7 "conforming prognosis": the model set resolves from a sealed mechanism bank in the registry, never from the payload (INV-DUR-80) | Correct; residue fixed (C4) |
| R5-cc_5-01 | J-STAT1 | KILL-RUNG-01 is a utility kill ("Stop J-B-04 screen investment") | Correct; residue fixed (C1, C2) |
| R5-cc_5-07 | J-STAT1 | The FCHEM-DUR-SERVICE-LIFE trigger agrees at §38.7, §39.8, §39.10, §29.6, App. K and the §23.3 PROT-AGE-06 refusal column | Correct; §39.4 row 10 handed to consolidation (X1) |
| R5-cod_1-07 | J-STAT2 | GF-41: t = 120·ln(37/5) = 240.18 s, θ = 25/37 K and T = 323.826 K, which an ODE solve reproduces.<br>GF-54 (`gf54.py`):<br>- λ = 0.220016, 0.189134 and 0.164309 at ΔT_s = 0, 4 and 8 K;<br>- the tail beyond 100 mm is 4.47e-6 J·m⁻² (8 K) and 2.31e-6 (4 K) at 300 s;<br>- the rear-face excess is 2.2e-8 K. | Correct |
| R5-cod_1-08 | J-STAT2 | CG0-80 records two results:<br>- PD-130's Kramers–Kronig residuals are −0.182, −0.333 and −0.208 at ω = 0.3, 0.7 and 1.5;<br>- its G″ = 2ω/(1 + 4ω²) peaks at 0.5 (ω = 0.5);<br>- PD-180's G″ minimum is −0.107 at 13.05 rad/s. | Correct; one residue fixed (C5) |
| R5-cod_1-09 | J-STAT2 | The Kendall ratio √(0.08/0.04) = 1.414; the arm is `Indeterminate`, never a pass | Correct |
| R5-cod_1-10 | J-STAT2 | PD-231: the co-rotated n·k·n = 4.0, against 2.5 for the frame-only mutant. PD-262: norms 1 and 2. PD-268: g = 0.24, 0.0525, 0.24 and −0.01. | Correct |
| R5-cc_5-02 | J-STAT2 | GF-55: card C reaches 0.5 + 0.5(1 − e^(−1800/7500)) = 0.6067 < 0.9; card B reaches 1.0 | Correct |
| R5-cc_5-15 | J-STAT2 | G-RUNG-04 lists CG0-80 beside CG0-10 | Correct (rule 4) |
| R5-cc_5-05 | J-EPI | "(level 1 of §37.6)" | Correct |
| R5-cc_5-06 | J-EPI | D11's calibrated-card wording at §12.6, §39.4 rows 3 and 6, the §20 table and §20.3 | Correct; extended to the S15 sites (X3) |
| R5-cc_5-11 | J-EPI | The App. K INV-SUB-12 row reads "Among the determinism classes only replay scope is ordered" | Correct; the §45.1 body was fixed (X4) |
| R5-cc_5-12 | J-EPI | "plus at most one family `RankGrant` where GR-2 holds" | Correct |
| R5-cc_5-13 | J-EPI | PROT-AGE-07 is "measured, or virtual only inside an admitted `SurfaceTransitionCard`'s box (M3; G-DUR-61 arm (c))" | Correct |
| R5-cc_5-14 | J-EPI | "carry evidence-action plans or irreducible-ambiguity results" | Correct; one residue fixed (C6) |

**Disposition tally.** The four logs give 8 applied as proposed, 23 applied with a correction, 1 merged and 0
rejected:

| Integrator | Applied | With a correction | Merged |
|---|---:|---:|---:|
| J-DEL | 5 | 6 | 1 |
| J-STAT1 | 0 | 7 | 0 |
| J-STAT2 | 1 | 6 | 0 |
| J-EPI | 2 | 4 | 0 |

The `7524191` commit message says "22 with a correction", but the logs give 23, and the §0.6.1 row uses 23. The
commit message is not edited here.

## 2. Corrections made by this pass

Line numbers are those of the final plan.

| # | Site(s) | Before → after | Evidence |
|---|---|---|---|
| C1 | §40.3 month-6 row (KILL-RUNG-01), line 8040 | "Network rungs stay Prior/Rank tooling; …" → "No further rung investment for the PU network observables (the tested scope; §54.0 rule 7); a utility kill, so each output keeps only the grants its own records support (network outputs are Rank-capped by INV-RUNG-11; a Rank earned under GR-2 stands; §51.0; R3X review, EP-15)". Another writer later changed the parenthesis to "network outputs are Rank-only under INV-RUNG-11; a `RankGrant` earned under GR-2 stands" (§9 item 5). | Rule 1 and the rewritten §51.1 KILL-RUNG-01. "Stay … tooling" read as a loss of authority. |
| C2 | RISK-08, line 10867 | "rungs stay tooling; no further value spend …" → "no further value spend for that family and observable; a utility kill, so grants earned under their own records stand (§51.0)" | Rule 1 |
| C3 | "SeedPrior until G-RUNG-40", at 10 sites (lines 551, 573, 770, 2280, 3796, 3945, 7422, 7423, 7785, 11285):<br>- the Part I achieved-state row and the claims-by-horizon paragraph;<br>- NS-40;<br>- the Part III map row 20A;<br>- the §20A.4 `open_cell_fraction` law row and the §21 compute-budget row;<br>- the §38.2 SRP and foam-morphology rows;<br>- the §39.4 row 1b;<br>- the §54.4 Process row. | → "SeedPrior until the (or its, or each) slot's own §12.5 admission (G-RUNG-06; R5 review)". The foam-morphology row adds "`Indeterminate` where KILL-RUNG-40 fired and no admission stands". The §54.4 row adds "G-RUNG-40 is its `UtilityComparison`". The Part I paragraph says "G-RUNG-40 scores their utility" and was re-wrapped, which added one line. | §20A.6 as J-STAT1 left it: G-RUNG-40's comparison "decides SRP's value and further investment … never a grant. An SRP slot earns a grant beyond `PriorUse` only through per-slot admission under its use's risk contract on the same sealed held-out clusters (§12.5; G-RUNG-06)". 10 hits → 0. |
| C4 | "sealed" or "conditioned" `ConditionalPrognosis`, 9 phrases on 8 lines:<br>- Part 0 rule 10, line 187 (also "(§9;" → "(§9.7;");<br>- lines 802, 1649 (§9 summary table), 2188 (§10 table) and 7919;<br>- OPEN-OWN-12 (both cells, line 11063);<br>- BD-172 (line 12324, "conditioned" → "conforming … (§9.7)");<br>- line 13440. | → "conforming" | §9.7 now defines a conforming prognosis: its model set resolves from a sealed bank in the registry. A prognosis can be sealed while its model set is not resolved that way, so "sealed" was the weaker R4 test, and leaving it would loosen rule 3. On whitespace-normalised text, `(sealed\|conditioned),? (unqualified )?ConditionalPrognosis` goes 9 → 0 and the "conforming" form 10 → 20 (C4 plus X1). |
| C5 | §54.4 Acceptance, line 11278 | "(PD-130 fails -10 and passes -80)" → "(PD-130 fails -10, passes only -80's loss-sign arm and records `no-prony-representation`, so it gets no -80 pass; R5 review)" | Rule 4; §48.3 CG0-80 "Two results, recorded separately"; App. K PD-130. J-STAT2 left this §54.4 residue (§54.4 is owned by J-DEL). |
| C6 | NS-01 (the PCM example), line 783 | "the next measurement (for example capsule DSC cycling …" → "the head of its `EvidenceActionPlan` (for example …" | R5-cc_5-14's rule. The remaining "the next measurement" (line 7957) already reads "(the head of its `EvidenceActionPlan`)". |
| W | Line wraps | My edits are wrapped to ≤ 118 characters. Re-wraps were needed at NS-01, line 7919, the INV-SUB-12 body and the §1.6 paragraph (C3; one added line). | No new overlong prose line. Overlong non-table lines went from 306 to 305. |

## 3. Reconciliation rules 1–9, checked across partitions

| Rule | Check | Result |
|---|---|---|
| 1. A utility kill never revokes a grant; G-RUNG-140's GR-8 record is separate from its `UtilityComparison` | §20A.6, §20A.7, §51.1 (KILL-RUNG-01, -40; KILL-WEDGE-12), §15.4, §54.10, BET-01, BET-40 and the "win-grant" sweep | Holds after C1–C3. The four remaining win-grant hits are statements of the rule itself (§3 sweep). |
| 2. One seal before any shared outcome | §20A.6 DESIGN paragraph; BD-306, -307 and -309; §54.15; synthetic arms; one sealed decision function for both route arms | Holds; no BD-307 → BD-309 edge |
| 3. Conforming `ConditionalPrognosis`; FCHEM-DUR-SERVICE-LIFE covers everything else | §9.7 and INV-DUR-80; the trigger at §29.6, §38.7, §39.4 row 10 (X1), §39.8, §39.10, §23.3 PROT-AGE-06, App. K; the exemption at KILL-WEDGE-05 and G-DUR-80 (e) | Holds after X1 and C4. Every FCHEM-DUR-SERVICE-LIFE site that mentions a prognosis states the conforming exemption (5 of 5). |
| 4. CG0-80's two results; PD-130 gets no default pass; BD-404 arm (a) at M2, the rest at M3; G-RUNG-61 at its measured predicate's phase | §48.3, App. K PD-130, BD-145, G-RUNG-04, BD-404, §54.4 and §54.5 | Holds after C5 and X5 |
| 5. No-runner: BD-183 records; KILL-WK-03 has three branches; G-WK-07 is independent | §37.5, §43.4, §46.1, §51.1, §54.3, §54.10, §56.4, §56.7, BD-081, BD-082 and BD-183; the checker's NR projections and controls | Holds (§3 sweep: KILL-WK-03 and G-WK-07; the M1 bead check) |
| 6. The checker exits non-zero; 75 projections, 29 controls | Code read in full; mutations m1–m3 exit 1 | Holds |
| 7. DSR hosting: `dsr quality --tool franken_chemistry --work-dir`, `DSR_QUALITY_RUN_DIR`, the run dir outside the Git root | §47.6, OPEN-SUB-103 and BD-603 against `e58169f330` | Holds |
| 8. §54.4 cites KILL-RUNG-40 and G-CLM-72 by ID and phase only | §54.4 | Holds. My X5 line cites module arms by ID and bead only. |
| 9. J-EPI's residue rows stay local | §1.2, §53.3, §12.6, §39.4, §6.8 example 3, PROT-AGE-07, ADR-107, the INV-SUB-12 index row, §37.6, GOAL-16 | Holds. Rule 9 restricted the integrators, so the §39.4 row 10 fix fell to consolidation (X1). |

## 4. Cross-integrator items

| # | Raised by | Item | Disposition |
|---|---|---|---|
| X1 | J-STAT1 §4 | §39.4 row 10 still read "`FCHEM-DUR-SERVICE-LIFE` for any field time" (rule 9 kept J-STAT1 out of §39.4) | **Applied:** "… for any field time outside a conforming `ConditionalPrognosis` (§9.7; R5 review)" (line 7794) |
| X2 | J-EPI note 1 | Check the §23.3 PROT-AGE-06 refusal column | **Already correct.** J-STAT1 applied it under R5-cc_5-07: "any mapping of radiant dose to field time outside a conforming `ConditionalPrognosis` (FCHEM-DUR-SERVICE-LIFE; §9.7)". Verified; no edit. |
| X3 | J-EPI note 2 | The S15 sites call `SurfaceTransitionCard`s, which are fitted to measured series, "measured cards" (D11) | **Applied at 10 sites:**<br>- the §9 state-table J-B surface row (1697);<br>- the §9.8 G-DUR-61 phase cell (1903) and the KILL-DUR-61 trigger (1905);<br>- the §39.2 struct comment (7719);<br>- §50.2 G-DUR-61† (10622) and §51.1 KILL-DUR-61† (10785);<br>- BD-146 (12277) and the §56.6 M3 row (12389);<br>- ADR-060 (13607) and App. K KILL-DUR-61 (14227).<br>Each now reads "cards calibrated on measured series" (D11). "measured … transition" hits: 7 → 0. |
| X4 | J-EPI note 3 | The §45.1 INV-SUB-12 body compressed weakest input and weakest step into "weakest owner" | **Applied** (line 9245): "Its numerical semantics are the weakest input's and its bound provenance the weakest step's (§45.5), so no property is ever stronger than its weakest contributor (R5 review)." |
| X5 | J-STAT2 note 2 | §54.4 and §54.5 do not name G-DUR-60 arm (a) (BD-404, M2) or G-RUNG-61's synthetic arms | **Applied.** §54.4 Acceptance: "Modules (§54.9; each passes or is shelved under §56.7 item 5, never blocking the exit): G-DUR-60 arm (a) (BD-404), G-DUR-61 arms (a), (b), (d) and (e) (BD-403) and G-RUNG-61's synthetic arms (BD-400) (R5 review)". §54.5 Acceptance: "Modules (§54.9; §56.6): G-DUR-60 arms (b)–(d), G-DUR-61 arm (c) and G-RUNG-61's measured arm recorded, their kills due at the M4 exit (R5 review)". No bead edge was added; BD-404 is not a BD-180 dependency, as J-STAT2 noted. |
| X6 | J-STAT1 §4 | §6.7's chain example earns GR-8 "of the kind G-WEDGE-02 (1) runs" | **No edit.** GR-8 needs a GR-2 or GR-3 record or K-PROMO, and G-WEDGE-02 (1) ranks beside NULL-0/1/2, so this is not utility-as-validity. I agree with J-STAT1's judgment. |
| X7 | J-STAT2 note 4 | The PROT-TACK-60 panel rows say "at least one equal-G′(1 Hz) pair" | **No edit.** It is a panel minimum, consistent with G-RUNG-62's "each eligible pair". |
| X8 | J-STAT1 §4 (J-DEL) | A transient BD-307 → BD-309 edge tripped the draws-on check | **Absent** from the final graph; the WP check passes. |
| X9 | J-STAT2 note 1 | Concurrent-write loss: the §5 A02 TARGET sentence was lost and reapplied | **Present** ("each returned restoring change restores feasibility and is minimal … on the cases whose minimum the battery certifies independently; elsewhere a change is reported as restoring"). Covered by 3a below. |

**3a. Concurrent-write losses.** `presence.py` searches the whitespace-normalised final plan for one distinguishing
string from each finding's logged change. Output:

```
OK   J-DEL    R5-agy_1-01  x1  BD-183 records host availability. The host-availability record changes the forms
OK   J-DEL    R5-agy_1-02  x1  `planning/tools/check_beads_dag.py` exits non-zero on failure
OK   J-DEL    R5-agy_1-03  x1  `rch`, `sbh`,
OK   J-DEL    R5-agy_1-04  x1  candidate=$(git rev-parse --verify HEAD) && cargo xtask dsr-qualify "$candidate"
OK   J-DEL    R5-agy_1-05  x2  normal, build and workspace-member dev-dependency closures
OK   J-DEL    R5-agy_1-06  x1  The harness manifest sets `exclude = ["a-star-check"]`
OK   J-DEL    R5-agy_1-07  x1  Persist `[[debt]]` and `[[amendment]]`
OK   J-DEL    R5-cc_5-03   x1  **KILL-WK-03** fires on a
OK   J-DEL    R5-cc_5-04   x1  G-WK-07 remains an independent performance measurement
OK   J-DEL    R5-cc_5-08   x1  Actions-sourced receipt or a candidate with a tracked workflow
OK   J-DEL    R5-cc_5-09   x1  G-CLM-72 (M2; R5 review)
OK   J-DEL    R5-cc_5-10   x1  the R5 no-runner recorder, release incidence
OK   J-STAT1  R5-cod_1-01  x1  A comparative win creates no `EndpointValidation`
OK   J-STAT1  R5-cod_1-02  x1  **DESIGN (one seal before any shared outcome; R5 review).**
OK   J-STAT1  R5-cod_1-03  x1  in each of 400 sealed independent frames of 10⁵ candidates
OK   J-STAT1  R5-cod_1-05  x1  Five is the floor at an unadjusted 0.05 only
OK   J-STAT1  R5-cod_1-06  x1  **DESIGN (conforming prognosis; R5 review).**
OK   J-STAT1  R5-cc_5-01   x2  Stop J-B-04 screen investment
OK   J-STAT1  R5-cc_5-07   x2  other than a conforming `ConditionalPrognosis`: bare, offered as a qualified cla
OK   J-STAT2  R5-cod_1-04  x1  **Computed (python3; R5 review).** 59 coupons cut from 12 lots
OK   J-STAT2  R5-cod_1-07  x3  Q_max/C_min
OK   J-STAT2  R5-cod_1-08  x1  Two results, recorded separately (R5 review). (i) Loss sign:
OK   J-STAT2  R5-cod_1-09  x1  the arm is `Indeterminate`, never a pass
OK   J-STAT2  R5-cod_1-10  x3  k = diag(1, 1, 4)
OK   J-STAT2  R5-cc_5-02   x1  fixture thresholds f_min = x_min = 0.9
OK   J-STAT2  R5-cc_5-15   x1  CG0-80 passivity (G″ ≥ 0; Prony Eᵢ ≥ 0; R5 review)
OK   J-EPI    R5-cc_5-05   x1  (level 1 of §37.6), a
OK   J-EPI    R5-cc_5-06   x1  calibrated foam Prony card fitted to measured curves
OK   J-EPI    R5-cc_5-11   x1  Among the determinism classes only
OK   J-EPI    R5-cc_5-12   x1  plus at most one family `RankGrant` where GR-2 holds
OK   J-EPI    R5-cc_5-13   x1  measured, or virtual only inside an admitted `SurfaceTransitionCard`'s box (M3;
OK   J-EPI    R5-cc_5-14   x1  carry evidence-action plans or irreducible-ambiguity results
32 findings, 32 present, 0 missing
```

The full diff review (§1) also found every logged edit in place. No concurrent-write loss remains.

## 5. Counts (recounted from the text; `count.py`)

`count.py` reads the plan text only, never the logs. It compares each stated count with the rows it counts, and was
run on the `7524191` text and on the final text. The only difference between the two outputs is the plan line count.

| Count | PLAN_R4 / `7524191` | Recounted at the end | Edit |
|---|---|---|---|
| App. K total | 1,412 | 1,412 rows, 1,412 unique | none |
| App. K family headers (25) | GOAL 27, NONGOAL 9, NS 11, BET 35, INV 162, NL 13, G 252 (+2 aliases), KILL 72, ADR 85, OPEN 133, FD 35, RISK 26, UA 36, J 13, TASK 14, PROT 37, SR 10, W 7, DUR 5, ER 4, GF 28, PD 133, MVC 3, NULL 4, FCHEM 256 | Each header equals its row count | none |
| §50.0 total | 252 (174 outside G-VV) | 252, with 174 outside G-VV; G-VV 78 = 74 CG + G-VV-100…103 | none |
| §50.0 per area (SUB, WK, DATA, ID, CLM, RUNG, DUR, PROT, GYM, IO, VV, WEDGE, PORT) | 18, 10, 29, 13, 16, 30, 8, 4, 35, 1, 78, 7, 3 | Same, each matching App. K | none |
| §51.0 total and per family | 72; 8 / 7 / 6 / 20 / 6 / 14 / 11 | Same. §51.1 has 72 rows, the same set as App. K. | none |
| §53.0 total and per register | 133 (114 + 19); 19 / 18 / 20 / 22 / 14 / 12 / 9 / 19 | Same. §53.1's 114 rows plus §53.2's 19 give App. K's 133, with nothing on only one side. | none |
| §53.2 owner packet | OPEN-OWN-01…14, -40…43, -100 | 19 rows | none |
| §29.6 catalogue | 79 + 139 = 218 canonical; 6 named aliases; 32 numeric | Same; no code in both tables, no duplicate. App. K FCHEM 256 = 218 + 6 + 32. | none |
| Glossary | 147 terms (62 R1 + 85 added; 5 †, 68 ⁺) | 147 rows; 5 †, 68 ⁺, 74 unmarked | none |
| §48.0 | 74 gates (13 / 6 / 11 / 13 / 5 / 5 / 5 + 3 / 9 / 4); 29 live at month 2 | Same | none |
| §48.14 staging | 29 / 47 / 64 / 74 | Gates added per row, counted by hand: 29, +18, +17, +10 | none |
| PD numbers | 133 | 133 distinct numbers. PD-183a, PD-183b and PD-185b are arms of PD-183 and PD-185, present since PLAN_R4. | none |
| Part VIII map | Row 48: 74 (64 + 3 + 7) plus the four §50.3 gates, and 133 PD. Row 49: 16 rules, 14 rows (13 + 1). Row 50: 174 / 252. Row 51: 72. Row 52: 26 risks, 10 stories. Row 53: 114 + 19. | Same. §49.3 rules 1–16; §49.4 has 13 seed keys; §52.1 F1–F10; §52.2 26 RISK rows. | none |
| Part IX map | 41 WPs; 257 beads; nine codenames | §55.1 has 41 WPs; §56 has 257 beads; §0.5 names nine codenames | none |
| §56 | 257 beads (17 / 72 / 94 / 74), 667 edges | Same (`plan_beads_parse.load`; both checkers) | none |
| Part 0 and Part I | MOR 152 claims; ten research lanes; three scorecards; four licence tiers | VERIFIED 91 + PARTIALLY_SUPPORTED 50 + HYPOTHESIS 9 + REJECTED 1 + DUPLICATE 1 = 152 = C001–C152; §28A.1 A01–A10; §54.15 "the three scorecards"; T-OPEN, T-SHAREALIKE, T-FACTS, T-QUARANTINE | none |
| Plan lines | PLAN_R4 15,054; 15,203 at `7524191` | 15,206 | §0.6.1 R5 row |

Counter output at the end (abridged; 88 `OK` lines, no `BAD`):

```
OK  K GOAL: stated 27 | counted 27            … every App. K family OK …
OK  K G (+2 aliases): stated 254 | counted 254
OK  K FCHEM: stated 256 | counted 256
OK  K total: stated 1412 | counted 1412
OK  K unique: stated 1412 | counted 1412
OK  §50.0 total vs K gates: stated 252 | counted 252
gates outside G-VV (K): 174 | G-VV (K): 78     … every §50.0 area OK …
OK  §51.0 total: stated 72 | counted 72        … every §51.0 family OK …
OK  §51.1 register rows vs K: stated 72 | counted 72
OK  §53.0 total: stated 133 | counted 133
OK  §53.0 technical: stated 114 | counted 114
OK  §53.0 owner: stated 19 | counted 19        … every §53.0 register OK …
OK  §53.2 owner packet rows vs K OPEN-OWN: stated 19 | counted 19
§53.1 register rows 114 | + §53.2 owner rows 19 | union vs K 133 133
OK  §29.6 first table: stated 79 | counted 79
OK  §29.6 register: stated 139 | counted 139
OK  §29.6 canonical total: stated 218 | counted 218
OK  §29.6 named aliases: stated 6 | counted 6
OK  §29.6 numeric aliases: stated 32 | counted 32
OK  K FCHEM = canonical + named + numeric: stated 256 | counted 256
OK  glossary rows (comment): stated 147 | counted 147
OK  glossary rows (prose): stated 147 | counted 147
OK  glossary † marks: stated 5 | counted 5
OK  glossary ⁺ marks: stated 68 | counted 68
OK  §48.0 total: stated 74 | counted 74        … every tier OK …
OK  §48.0 live at month 2 (sum of tiers): stated 29 | counted 29
OK  §49.3 checker rules (Part VIII map: 16): stated 16 | counted 16
OK  §49.4 seed rows (Part VIII map: 13 B6 seeds): stated 13 | counted 13
OK  §52.1 failure stories (Part VIII map: 10): stated 10 | counted 10
OK  §52.2 risk rows (Part VIII map: 26): stated 26 | counted 26
§55.1 WPs 41
§56 beads 257 | edges 667 | per section {'56.2': 17, '56.3': 72, '56.4': 94, '56.5': 74}
plan lines 15206
BAD: none
```

## 6. §0.6.1 and the version row (task 5)

- **Snapshot sentence.** "PLAN_R0 … PLAN_R4" → "PLAN_R0 … PLAN_R5". It adds "the lead freezes each" and lists the
  `R5_FIX_J-<area>_LOG.md` logs. The churn clause now reads "with §56's bead and edge counts from R3X on".
- **R5 row:**
  - reviewers: agy_1 (Gemini), cod_1 (Codex) and cc_5 (Claude), one reviewer per family;
  - verdicts: NOT STEADY, NOT STEADY, STEADY;
  - cc_5's seeded sample of 15 R3X entries: 10 REFLECTED, 5 PARTIAL, 0 MISSING;
  - four integrators: J-DEL (Codex), J-STAT1 and J-STAT2 (Claude) and J-EPI (Gemini), then one consolidator
    (Claude);
  - date 2026-11-28;
  - 32 findings (agy_1 7, cod_1 10, cc_5 15): 6 high, 12 medium, 14 low;
  - dispositions: 8 / 23 / 1 merged (R5-cc_5-10 into R5-agy_1-02) / 0 rejected, with the per-integrator split;
    no ID minted;
  - churn: "PLAN_R4 15,054 → 15,203 after the four integrations → PLAN_R5 15,206 after consolidation; 257 beads and
    667 edges (both unchanged)".
- **R6 row:** "Pending".
- **Version row:** 0.5 → 0.6, "incorporates review rounds R1–R5 …; the R3X, R4 and R5 integrations were each
  followed by a consolidation pass".

## 7. Residue sweep (whole plan; `sweep.py`; hits are lines, at `7524191` → end)

| Sweep | Regex (abridged) | Hits | Disposition |
|---|---|---|---|
| A win or miss that creates, blocks or revokes a grant | `(win\|wins\|beat…\|loses\|miss)…(EndpointValidation\|RankGrant\|grant)` | 4 → 4 | All four state rule 1: §20A.6 "A comparative win creates no `EndpointValidation`"; the KILL-RUNG-40 row "a utility kill that revokes no grant"; the §54.15 validity cell "never grants or revokes"; the GC contrast bead "no grant revoked". Correct. |
| A grant conditioned on a win | `(EndpointValidation\|grant)…(only if\|unless)…(win\|beat\|UtilityComparison)` | 0 → 0 | None |
| A utility kill as loss of authority | `rungs? stay (Prior\|tooling)\|Prior/Rank tooling\|Rank-only (after\|until)` | 2 → 0 | **Fixed** (C1, C2) |
| SRP grant tied to the utility gate | `SeedPrior until G-RUNG-40` | 10 → 0 | **Fixed** (C3). A wider grep for G-RUNG-40 as a pass, admission or grant condition finds one more: OPEN-RUNG-10, where SRP replaces the declared conversion interval "only after G-RUNG-40 and G-RUNG-06". It is conjunctive and stricter, a value choice of default source plus the per-slot admission, so it is left. |
| "no predictive claim" from a utility kill | `no predictive( value)? claim` | 1 → 1 | BET-01: "no predictive value claim; … a utility kill, so each output keeps only the grants its own records support". A value claim is a utility claim, so this is correct. |
| Refusal as the consequence of a utility kill | `KILL-RUNG-(01\|40\|140)…refus` | 1 → 1 | The §38 foam-morphology row (C3). The refusal is the row's own last alternative, not an effect of the kill; the kill's effect is the `Indeterminate` route edit, as §20A.6 states. Correct. |
| M1 beads that run the worker with no no-runner form | Structural check on §56.4 beads naming the worker or runner | 19 beads | 15 carry a no-runner, `Unavailable` or KILL-WK-03 form. The other four do not run the worker: BD-077 (frames and codecs), BD-078 (opens only on G-WK-00's PASS and stays open as gated under KILL-WK-03), BD-609 ("worker counts" as concurrency) and BD-118 (a cost refusal). The checker's recorder controls bite on the 12 recorder-form beads. Correct. |
| KILL-WK-03 without the no-runner branch | `KILL-WK-03` | 71 → 71 | J-DEL kept the routing in the kill's definition: "**KILL-WK-03** fires on a" names all three branches, as do BET-02, §43.4, §46.1, §54.3, §54.10 and BD-082. The other hits cite the kill as a state ("while KILL-WK-03 holds") or as a bead form. None restricts it to G-WK-00. Correct. |
| G-WK-07's status tied to G-WK-01 | `G-WK-07…(after\|once\|until\|when) G-WK-01` | 0 → 0 | All 14 G-WK-07 hits keep its own measured status (ADR-112) |
| FCHEM-DUR-SERVICE-LIFE triggered by a conforming prognosis | `(sealed\|conditioned),? ConditionalPrognosis` / `conforming…ConditionalPrognosis` / `FCHEM-DUR-SERVICE-LIFE…ConditionalPrognosis` | 6 → 0 / 10 → 19 / 4 → 5 (lines; on normalised text with "unqualified" allowed: 9 → 0 and 10 → 20) | **Fixed** (C4, X1). All 5 trigger sites exempt only a conforming prognosis. The looser `qualified` regex keeps 6 hits, all "conforming, unqualified". |
| "measured Prony / WLF / film" for fitted cards | `measured (foam )?(Prony\|WLF\|film)` | 0 → 0 | J-EPI fixed these (R5-cc_5-06) |
| "measured" transition cards (S15 under D11) | `[Mm]easured (surface-)?transition` / `calibrated on measured` | 7 → 0 / 0 → 10 | **Fixed** (X3) |
| Other "measured … card" | `[Mm]easured…cards?` | 55 → 46 | The remaining hits name observation cards: the glossary "Measured card"; measured `CureTrajectory`, DSC, isotherm, sorption, moisture-shift and tribology cards; the R∅ definition ("measured cards, and calibrated cards fitted only from them"); §36.8 "calibrated from a measured card"; G-DUR-50's "measured-card arms", which score "against measured mass, extract and surface records". None calls a fitted card measured. Correct. |
| "names the next measurement" without the plan wording | `(names?\|naming) the next measurement` / `the next measurement` | 0 → 0 / 2 → 1 | **Fixed** (C6). The remaining hit reads "(the head of its `EvidenceActionPlan`)". Correct. |
| "only replay scope is ordered" | `only replay scope is ordered` | 1 → 1 | App. K INV-SUB-12: "Among the determinism classes only replay scope is ordered" (J-EPI's qualification). The §45.1 body is fixed (X4). Correct. |
| "not new code" / "without new crates" | `not new code` / `(without\|zero\|no) new crates` | 1 → 1 / 4 → 4 | §37.6 "(level 1 below) is a new directory, not new code"; "zero new crates" in NS-09's TARGET, the §37.0 row, §54.4 (BD-184) and BD-184. All are scoped to level 1 of the two-level contract. Correct. |
| PROT-AGE-07 "measured only" | `PROT-AGE-07…measured` | 2 → 2 | BD-191's M2 "measured-ingest-only cards" (correct at M2) and the App. K row's M3 wording (J-EPI). Correct. |
| The earliest DUR4 at M6 | `earliest…DUR4` / `earliest 36-month` | 1 → 1 / 1 → 1 | Part 0's M5–M6 row: "the earliest 36-month DUR4 claim in M6 on the design's computed count through the full horizon" (J-STAT2). Correct. |
| PD-130 passing CG0-80 | `PD-130…-80` | 2 → 2 | §54.4 (fixed, C5) and App. K PD-130 ("passes CG0-80's loss-sign check, with no Prony representation"). Correct. |

## 8. Checker outputs (final plan, 15,206 lines)

`python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (exit 0):

```
defined=1708 referenced=1632 undefined=21 dup_in_K=0
  UNDEF AN-001 BET-1 BET-2 BET-7 G-FC-4 GF-1 NL-1 NL-4 NL-8 OPEN-GYM-1 OPEN-OWN-LAB OPEN-OWN-RIDER UA-1 … UA-9
beads=257 edges=667 unknown_deps=[]
cycles=0 []
sinks_not_named_elsewhere=0 []
topo_order_violations=0 []
```

The 21 UNDEFs are the same known set as before this pass: provenance citations, pattern examples and the two named
sub-rulings inside OPEN-OWN-06 and -13.

`python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md; echo exit=$?`:

```
beads 257 edges 667 badcols []
beads not reaching their own phase exit: []
beads not reaching BD-180: []
Projections: 75 of 75 OK
… 29 negative controls, each "-> refused"; 0 "CONTROL FAILED" …
§55.1 WPs 41 | draws-on mismatches (wp, listed-only, derived-only):
WPs without beads [] | bead WPs unknown []
BD ids cited in Part IX but missing []
largest WP SCC 35 outside ['WP-04', 'WP-15', 'WP-16', 'WP-21', 'WP-39', 'WP-41']

ALL OK
exit=0
```

The same checker on the mutated plans gives m1 `exit=1`, m2 `exit=1` and m3 `exit=1`: it fails closed.

`python3 -I planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews`
(exit 0):

```
entries=99 logs=['I-A', 'I-AR', 'I-D', 'I-EP1', 'I-EP2', 'I-S1', 'I-S2']
owner logs not yet written: []
no disposition in owner log (0): []
no R3X citation in plan (0): []
```

Other checks:
- Code fences are balanced: 108 fence lines, the same as at `7524191`.
- `git diff --check` is clean.
- No new prose line is over 118 characters.

## 9. For the lead

1. **Snapshot.** This pass did not create `planning/reviews/snapshots/PLAN_R5.md`; the MO leaves the freeze to the
   lead. The lead has since frozen it: the snapshot's hash `e77a9130a7443aee…` equals the plan's, and §0.6.1's
   15,206-line churn cell is correct.
2. **Commit message.** The `7524191` message says "22 with a correction"; the logs and §0.6.1 say 23.
3. **Working tree.** I did not touch `planning/brenner/intake/MO-CONSOL-R5.md` (modified before this pass) or the
   untracked `planning/brenner/intake/MO-07-plan-review-R6.md`. Nothing is committed.
4. **Residue left by the R5 rules, now cleared.** The pattern R5 named recurred again: a rule fixed at its home site
   (§20A.6, §9.7, §48.3) stood unchanged at summary sites in other parts. Those sites were Part I, the Part III map,
   NS rows, §38–§40, §54 and App. K. An R6 reviewer should find no "SeedPrior until G-RUNG-40", "sealed
   `ConditionalPrognosis`", "measured transition cards" or "PD-130 … passes -80" anywhere.
5. **A concurrent edit, by the lead.** At 16:47:39, after my last plan edit, the plan changed while this pass was
   writing its log. Commit `6c0e883` records it as the lead's: "The lead replaced 'Rank-capped', which the
   consolidator had introduced in section 40.3, with the canonical 'Rank-only'". The session transcript shows that at 16:30 I wrote, in the §40.3 month-6 cell (C1),
   "network outputs are Rank-capped by INV-RUNG-11; a Rank earned under GR-2 stands". The plan now reads "network
   outputs are Rank-only under INV-RUNG-11; a `RankGrant` earned under GR-2 stands".
   - A full word-level diff against `7524191` shows no other change: the other 120 changed spans are all this
     pass's edits.
   - The file was then stable for over 45 seconds, and no process held it open.
   - I kept the new wording rather than overwrite another writer. It uses the glossary's "Rank-only" term and the
     typed `RankGrant` (R5-cc_5-12's wording), and loosens nothing.
   - All three checkers, `count.py` (no `BAD`) and `presence.py` (32 of 32) were re-run on this exact text
     (`e77a9130a7443aee…`) with the results in §5, §4 and §8.

PASS C-R5 DONE planning/reviews/R5_CONSOLIDATION_LOG.md
