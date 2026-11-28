# R4 consolidation log · C-REG (registers, counts, residue)

Marching order: `planning/brenner/intake/MO-CONSOL-R4-C-REG.md`. Region: the whole plan except §54–§56 (C-GRAPH).
Baseline: commit `3f060fa`, with `git diff 3f060fa` empty at start (15,025 lines). End: 15,054 lines. C-GRAPH's
log (`R4_CONSOLIDATION_C-GRAPH_LOG.md`, PASS) was present before this pass finished, and its "Items for C-REG" are
handled in §3 below.

Every plan edit was a targeted Edit-tool replacement, re-read before editing. No file was deleted. No new ID was minted,
so the extra-ID block 290–299 / PD-320–324 is unused. No ID was renumbered, and no epistemic rule was loosened. Every
rule change below tightens a rule or makes copies agree.

Counter scripts (read-only, python3 `-I`), all under `$TMPDIR/c-reg/`
(`/var/folders/vt/n2xyn_s51b97_j3yh2qbqcnc0000gn/T/c-reg/`):

- `count_k.py`: App. K family headers against their table rows, plus the total;
- `count_regs.py`: the §48, §50, §51 and §53 register tables against App. K, per family with ID ranges;
- `count_fchem.py`: the two §29.6 tables, the alias table and the App. K FCHEM index;
- `count_gloss.py`: glossary rows and marks;
- `count_48.py`: §48 gates per tier and the PD numbers referenced;
- `sweep.py`: residue-pattern hit counts, in region and plan-wide;
- `ctx.py`: a context grep.

## 1. Counts (recounted from the text)

The `3f060fa` commit already carried corrected register counts; the earlier, interrupted C-REG attempt had made them.
Each count was recounted independently from the text, and every one of them was right except the glossary.

| Count | PLAN_R3 | At `3f060fa` | Recounted | Edit |
|---|---:|---:|---:|---|
| App. K total | 1,375 | 1,412 | 1,412 rows, 1,412 unique | none |
| K GOAL / NONGOAL / NS | 27 / 9 / 11 | 27 / 9 / 11 | 27 / 9 / 11 | none |
| K BET | 33 | 35 | 35 (BET-180, -181 added); §2 has 35 BET rows | none |
| K INV | 160 | 162 | 162 (INV-DATA-160, -161) | none |
| K NL | 13 | 13 | 13 | none |
| K G | 251 + 2 aliases | 252 + 2 | 252 + 2 (254 rows) | none |
| K KILL | 67 | 72 | 72; §51.1 has 72 rows, the same set | none |
| K ADR | 85 | 85 | 85 | none |
| K OPEN | 132 | 133 | 133; §53 has 133 rows, the same set | none |
| K FD / RISK / UA / J / TASK / PROT | 35 / 26 / 36 / 13 / 14 / 37 | same | same | none |
| K SR / W / DUR / ER / GF / MVC / NULL | 10 / 7 / 5 / 4 / 28 / 3 / 4 | same | same | none |
| K PD | 108 | 133 | 133; 133 distinct PD numbers referenced in the plan | none |
| K FCHEM | 255 | 256 | 256 = 218 canonical + 6 named + 32 numeric | none |
| §50.0 total | 251 (173 outside G-VV) | 252 (174) | 252 (174 outside; G-VV 78 = 74 CG + G-VV-100…103) | none |
| §50.0 per area (SUB, WK, DATA, ID, CLM, RUNG, DUR, PROT, GYM, IO, VV, WEDGE, PORT) | RUNG 29 | RUNG 30 | 18, 10, 29, 13, 16, 30, 8, 4, 35, 1, 78, 7, 3; each ID range matches K | none |
| §51.0 total | 67 | 72 | 72 | none |
| §51.0 per family | 8 / 7 / 6 / 18 / 6 / 14 / 8 | 8 / 7 / 6 / 20 / 6 / 14 / 11 | 8 / 7 / 6 / 20 (RUNG 15 + PORT 5) / 6 / 14 / 11 | none |
| §53.0 total | 132 (113 + 19) | 133 (114 + 19) | 133: SUB+WK 19, DATA 18, ID+CLM+DUR 20, RUNG+PORT 22, GYM 14, VV 12, WEDGE 9, OWN 19 | none |
| §29.6 canonical codes | 79 + 138 = 217 | 79 + 139 = 218 | 79 + 139 = 218, none in both tables, no duplicate | none |
| §29.6 aliases | 6 named, 32 numeric | same | 6 named, 32 numeric (all in K) | none |
| §29.6 area rows | 12 | 12 | 12 (CLM authority, CLM use, ID, DUR, RUNG, GYM, PROT, IO, WK, NUM, SUB, DATA); no count is stated | none |
| Glossary terms | 146 | **146** | **147** (5 †, 68 ⁺, 74 unmarked; "Measured card" added) | **146 → 147** in the generator comment and the prose; "84 added" → "85 added"; "R2, R3 and R3X additions" → "R2, R3, R3X and R4 additions" |
| §48 gates | 74 | 74 | 74 (CG0 13, CG1 6, CG2 11, CG3 13, CG4 5, CG5 5, CGX 5 + 3, CGR 9, CGO 4) | none |
| Part VIII map row 48 | 108 planted defects | 133 | 133 | none |
| Part VIII map rows 49–53 | 16 rules; 14 rows; 173/251; 67; 26/10; 113 + 19 | 16; 14; 174/252; 72; 26/10; 114 + 19 | 16 checker rules (§49.3); 14 M0 rows; 174/252; 72; 26 risks, 10 stories; 114 + 19 | none |
| Part IX map | 41 WPs, 257 beads | same | same (C-GRAPH verified) | none |
| Part 0 / Part I | — | — | MOR status counts sum to 152; ten research lanes A01–A10; §0.4 states no count | none |
| §0.6.1 R3X churn | "about 14,480" | same | PLAN_R3 has 14,476 lines; 193 → 257 beads and 453 → 657 edges (checker on PLAN_R2 and PLAN_R3) | corrected (item 7) |
| §44.3 M2 crate count | "26 without io, or before process's data condition" | same | 25 with both rows unopened (C-GRAPH item) | added "; 25 with both rows unopened" |

Counter output at the end (abridged): every K family `OK` (G is 252 + 2 aliases = 254 rows by design);
`TOTAL K rows 1412 unique 1412`; gates and kills: no ID in K that is missing from the register tables, and none the
other way; OPEN: the same in both directions, 114 technical + 19 owner; FCHEM: no canonical code missing from either
side; glossary 147 rows; §48 total 74.

## 2. Notes items (`R4_CONSOLIDATION_NOTES.md`)

| Item | Disposition |
|---|---|
| 2 (§47.2) | **Applied.** §47.2 item 3 now states the rule: a manifest can understate its repository's licence (frankenscipy `license = "MIT"` at `f16c708bc`, `LICENSE` byte-identical to the rider text, FD-19). `check-licenses` hashes the root `LICENSE` of every repository pinned in `franken-stack.lock`, maps the repository's packages to the registered rider text whatever their SPDX field says, and fails a frankenscipy package mapped to plain MIT (planted in BD-026). `frankenscipy/LICENSE` was added to the rider list. BD-026 already carried this; it is C-GRAPH's. |
| 3c (KILL-RUNG-03 / BET-07) | **Applied** on the V2-01 pattern. In §14.4, §51.1 and §50.2 (G-RUNG-14 On fail), BET-07's fallback is now a `UtilityComparison` kill on investment: stop QSPR investment; stop GC contrast and threshold investment and report the miss beside R∅. It revokes no grant: GC's `Rank` stands or falls on GR-2's ranking-risk record (G-RUNG-06 arm (c)), and an unadmitted estimate stays SeedPrior. The BET-07 fallback in §2 and the NS-05 TARGET in §5 were corrected the same way ("BET-07 decides whether GC earns a `RankGrant`" now reads "GR-2's ranking-risk record decides …"). The same residue in the KILL-WEDGE-02 fallback ("kill the bottom-up prediction claim") and in the §40.3 month-6 row ("network rungs stay Prior tooling") was also fixed; see §4. BD-134 is C-GRAPH's (§5). |
| 3d (`ClaimOrigin::Computed`) | **Applied.** In §6.3, `Computed { rung: RungId, … }` became `Computed { by: ModelSource, run }`, and `ModelSource` gained `FittedCard(ModelCardRef)`. A forward prediction from a fitted card (E′ at a new T from a Prony card) names that card, whose own origin names its fitter. This plan's own latent-state inference names its frozen §36 workflow, and no source names a rung it did not run. The §36.8 origin map now states the `by` of each case and was reflowed (I-EV note 6). The App. A `ClaimOrigin` row names `ModelSource`. The §6.8 examples (`Computed{SR0}`, `{SR1a}`, `{SR1b}`) are rung outputs, so they are unchanged. |
| 7 (§0.6.1; closes R4-cc_4-10) | **Applied.** The snapshot list is now PLAN_R0 … PLAN_R4, with the meaning of each; R4 fix logs and consolidation logs are listed; churn now carries bead and edge counts. R3X row: "about 14,480" → "PLAN_R3 14,476 after consolidation; beads 193 → 257, edges 453 → 657". New R4 row: agy_1 (Gemini) and cc_4 (Claude), both NOT STEADY, 18 findings (8 + 10); seven-auditor second-pass audit V1–V7 (model family not recorded), 138 findings; 21 high, 77 medium, 58 low; 155 by ten integrators (72 applied as proposed, 81 with a correction or extension, 2 merged, none rejected; tallied from the ten logs' disposition tables), R4-cc_4-10 at consolidation; PLAN_R3 14,476 → 15,025 → PLAN_R4 15,054; 257 beads, edges 657 → 667. R5 row: "Pending". The Version row moved 0.4 → 0.5 to name R4 and the audit. **The PLAN_R4 snapshot file itself was not created** (this pass writes only the plan and this log). The lead creates `snapshots/PLAN_R4.md` and corrects the 15,054 figure if the plan changes first. |
| 8 (alias case) | **Applied.** The one `j0-touch` (NS-01, §5) became `J0-touch`, the form used 93 other times. |
| 9 (L prefix) | **Applied** as a glossary note. The `L1–L5` row now says that crate layers L0–L6 (§44.2; confirmed L0…L6 in the §44 tables) and the §7.5 rows L1–L22 are unrelated series, cited in context (for example, G-CLM-04's L12 arm), and that none is an ID family. |
| 11 (chatter) | **Swept, nothing to convert.** Zero hits for "R3X audit", "audit V[1-7]", "I-<X> correction", "R4_FIX", every R4 and R3X integrator name, "R3XA-", "R4-cc_4"/"R4-agy_1", "C-REG"/"C-GRAPH", "second-pass" and "R4 audit". "integrator" (30 hits) is a domain term (time integrator, BDF and so on) everywhere except §0.6.1 provenance. "R4 fix" matched only "DUR4 fixed". Tags are "(R3X review, <entry>)" or "(R4 review)" (25 plain, 63 as "; R4 review)"). |
| 13 (VOI admission) | **Verified consistent; no edit.** §27.4, the §50.2 G-GYM-08 row, KILL-GYM-02 and BD-162 all have four arms and the same per-objective admission: decision campaigns (b), (c), (d); characterization campaigns (a), (c), (d). Arm (d) is PD-120's selection arm, and the PD-120 K row exists. |
| 14 (§9.6 reading rule) | **Applied.** The sentence "Elsewhere in this plan 'no DUR4 under a 24-month cap' means that flagship claim, not the capability" was deleted: the phrase now occurs nowhere else. OPEN-OWN-08's fail-closed default ("No DUR4 within the plan") is unchanged in Part 0, §53.2 and §54. The "≥ 59" reading rule stays, because it declares the 59/59 regression fixture. |
| 3, 3a, 3b, 4, 5, 6, 10, 12 | Not in C-REG's list (§54 rows, BD-081, BD-606, checker, edges, BD-302). Observed: `check_beads_dag.py` passes ALL OK, with BD-400 shelving negative controls refused; the BD-302 GF-40 shared-NCO phrase is present; C-GRAPH's log records 3, 3a, 3b, 6 and 10. |

## 3. Cross-integrator items in this region

| Source | Item | Disposition |
|---|---|---|
| I-AMB 2; C-GRAPH | G-GYM-40's frozen baseline lacked the fixed-selection-policy ablation | **Applied** to the §50.2 G-GYM-40 row. The baseline is now the separate components under the same frozen selection policy, at equal data, compute and experiment budgets, so that a "fewer assays" win cannot come from the selection policy alone. The gap ladder is reported beside it as a cheaper null (§54.15; BET-180). The (r) and (p) phases are unchanged. |
| I-AMB 3 / I-DEL | BET-181 after BET-180 in §2 and App. K; the §51.2 map; the §28A.1 A07 kill cell | Verified present: A07's kill cell reads "BET-181; KILL-PORT-40". |
| I-AMB 5 | PD-265 between PD-264 and PD-266 | Verified. |
| I-AMB 7 | GOAL-40 "mixing" | Verified present. |
| I-DATA 1 | §7.2 A8 bare ancestry ban | Already fixed: A8 is a rooting rule, plus "a run, fit or extraction receipt on an authenticated-root chain is not by itself a refusal". The App. K SYNTHETIC-PROVENANCE meaning matches. |
| I-DATA 2 | INV-CLM-13 and latent-state steps | Already fixed in §7.7 and App. K. |
| I-DATA 3; I-EV 5 | `Calibrated { rung }` and `Computed { rung }` | Calibrated was fixed by I-EV; Computed was fixed here (item 3d). |
| I-DATA 4 | Glossary R∅ row merge (V2-02 + V5-04) | Verified merged. |
| I-DATA 5; I-EV 4 | "measured card" for fitted cards in §9.3.1 and §16.8 | Both already read "a calibrated card fitted from …". The sweep is in §4. |
| I-DATA 6 | L prefix | Item 9. |
| I-DEL | KILL-RUNG-01 tested-scope restatements (§15.4, BET-01, §40.3, F8, RISK-08) | Consistent with §51.1. §40.3's month-6 row was fixed: "Prior tooling" → "Prior/Rank tooling … a Rank earned under GR-2 stands". |
| I-DEL; C-GRAPH | G-WEDGE-02 row 2 fallback column (KILL-RUNG-61 shelving) | **No edit.** The shelving is a module form already cited in the row body, not a §37.5 fallback. Making the fallback column exhaustive would be a design change. |
| I-EV 6 | Short lines in the §36.8 origin map | Reflowed (≤ 118 characters) with the item 3d edit. |
| I-EV 7 | G-WEDGE-02 (1) "beating NULL-0/1/2" | **No edit.** It is an exit value gate, not admission. |
| I-RT 1 | Part I propagation row: "determinism class" among the ordered axes | Already fixed: "never as one weakest-wins determinism class (ADR-107)". The glossary row "Determinism class" was tightened: replay scope composes by the weakest owner (§49.3 rule 4), while numerical semantics and bound provenance compose by their own rules (INV-SUB-12). |
| I-RT 5 | Glossary row and the `CONTRACT.md` heading | Consistent: `## Determinism class` is used verbatim in §44.5, §45.5, BD-022, BD-604 and the glossary. |
| I-RT 8 | G-PORT-102; FCHEM-WK-DETERMINISM-UNMET | No edit; left as I-RT left them. |
| I-SCI1 4 | "R3X audit V3" tags | None in the plan. |
| I-SCI1 (PD-222/223 K rows) | | Present; `check_plan_ids` shows them defined. |
| I-SCI2 | App. K PD block not in numeric order | **No edit.** App. K is not declared numeric, and moving the rows is cosmetic. The order follows the audit's anchors. |
| I-SUB 1 | §41.4 FD-19 dev-kind confinement for `fsci-integrate` in `fchem-process` | Verified (§41.4 "dev dependency only (PD-143; ADR-040)"). |
| I-SUB 3 | §37.3 `JourneyReceipt` `determinism: DeterminismClass` | No such field remains: the receipt carries `properties: PropertyProduct` ("replay scope is the weakest owner's, the rest by their own rules"). `DeterminismClass` survives only as the adapter-boundary name in §43 (per §45.1). |
| I-SUB 4 | §44.1 tree lacks `upstream.lock` | **No edit.** §32.5 never states its path, so placing it would be a new design decision. Left for BD-181's owner. |
| I-TST 4–6 | §9.6 rules; OPEN-OWN-08 defaults; VOI summary rows | Item 14; the defaults stay; the summary rows are consistent. |
| I-PROC (§19 / §20A) | V3-01 intro text | Unchanged. The §19 bridge sentence was tightened in the residue sweep (§4). |
| C-GRAPH | Add BD-606 to the App. K PD-250 source cell | **Applied**: "(G-SUB-08, G-SUB-100; BD-183, BD-606)". |
| C-GRAPH | §44.3 conditional crate count | **Applied** (§1). |
| C-GRAPH | Retain the checks on INV-DATA-161, `Computed`, the capsule card, KILL-RUNG-03 and §9.6 | Done (above and §2). |

Items whose target lies in §54–§56 (I-AMB 1, 4, 6; I-DEL; I-PROC; I-RT 2–4, 6, 7; I-SCI1 1–3, 5; I-SCI2; I-SUB 5)
are C-GRAPH's. Its log records them.

## 4. Residue sweep (region = everything outside §54–§56; counts from `sweep.py`)

| Sweep | Regex (abridged) | Hits at `3f060fa` → end (region / plan) | Disposition |
|---|---|---|---|
| "weakest input wins" for permissions | `weakest…(permission\|grant\|use)` | 1 / 2 → 1 / 2 | The remaining hits are App. A ComposedEvidence and §55: "weakest input on ordered axes, grant intersection", which is correct. No residue. |
| "beating a cheaper null" as admission | `beat… (null\|R∅\|NULL-x)` | 8 / 8 → 8 / 8 | All are bets, value kills or exit value gates: BET-01, BET-07 (×2), the B5 row, KILL-RUNG-03 (×2), G-WEDGE-02 (1) and KILL-WEDGE-02. These are utility, consistent with rule 2. The KILL-WEDGE-02 fallback was tightened ("a utility kill: grants earned under their own risk contracts stand"). |
| admission by beating | `admissible…beaten` | 1 / 1 → 0 / 0 | **Fixed**: the §12.2 W1 row "admissible only where GC lacks groups or is beaten" now reads "admitted per slot by its risk contract (G-RUNG-06); run only where GC lacks groups or loses the `UtilityComparison`". |
| "deciding measurement" without the experiment-set or ambiguity clause | `deciding (measurement\|assay)…` | 7 / 8 → 7 / 8 | All correct: negations (§6.0 rule, §7.6, §26.5), PD-187's planted failure, the §7.1 table (already "or experiment set, or an irreducible-ambiguity result") and §15's single identifiable Tg case (a one-step plan is allowed). The phrase "the measurement or experiment set that would decide the question" appears in the abstract, §0.4, §1.3 and §1.4. |
| "measured card" for fitted cards | `[Mm]easured cards?` | 16 / 18 → 16 / 18 | None found that names a fitted card. ψ_mix "or a measured card" means a measured sorption isotherm (§16.7 table); Prony/WLF are "calibrated from a measured card"; surface and exposure rows are observations. **Tightened** §24's S10 rule: the structural-history identity axis applies to a measured card *and every calibrated card fitted from one*. Before, a fitted card for a glass family escaped it. |
| `RunReceipt` ancestry bans | `(no\|never\|ancestry)…RunReceipt` | 1 / 1 → 1 / 1 | The remaining hit, §43's "never a `RunReceipt` verdict" for diagnostics, is correct. The A8, NL-05, §32 and G-DATA-02 rules are rooting rules ("rooted in"). |
| single weakest-wins determinism class | `weakest…determinism` | 1 / 1 → 2 / 2 | Both hits are correct: Part I's "never as one weakest-wins determinism class", and the tightened glossary row ("replay scope composes by the weakest owner"). |
| "no DUR4 under a 24-month cap" | `no DUR4 under` | 1 / 1 → 0 / 0 | **Fixed** (item 14). |
| hard-coded "≥ 59" | `≥ ?59` | 2 / 2 → 2 / 2 | §9.6's FACT was qualified ("a zero-failure ≤ 5% claim at that 95% level needs ≥ 59"). The other hit is the fixture-declaring reading rule. Every other "59" is "(59 in the worked case)" or a fixture. |
| unqualified service-life kills | `service[- ]life` | 43 / 52 → 43 / 52 | No unqualified kill: KILL-WEDGE-05 fires on a *qualified* claim, grant, DUR rung or bare lifetime. G-DUR-80 (e) exempts the full-model-set conditional prognosis, and the single-Arrhenius prognosis still fires (I-TST's correction). The rest are MR47 refusals, the non-goal and planted queries. |
| PU cure kinetics through the bridge | `cure…(through\|via\|on) the bridge` | 1 / 1 → 1 / 1 | **Fixed** §19.2: "integrate … on bridge-supplied or measured rates" → "on measured cure trajectories by default, and on bridge-supplied forward rates only at §20A.3's K0 stage (OPEN-OWN-40 (a))". The remaining hit is that corrected sentence. |
| "max permission" columns | `(max\|highest\|top) permission` | 0 / 0 → 0 / 0 | None. The "Ceiling (policy v1)" columns are permission-policy v1 rows (§6.0 rule 4; INV-CLM-71). They are deliberate, not an order. |

Kill-driven grant removals found while sweeping (the class of item 3c):

- §40.3 month-6 KILL-RUNG-01 row: "Prior tooling" → "Prior/Rank tooling … a Rank earned under GR-2 stands".
- KILL-WEDGE-02 fallback: clarified as a utility kill (above).
- No other "Rank-only after/until", "stays Prior tooling" or "restrict to Rank-only" text remains in the region.

## 5. Items for C-GRAPH (§54–§56; C-GRAPH had signed off, so these pass to the lead or the next pass)

1. **BD-134 Done when** still reads "KILL-RUNG-03 recorded (drop QSPR, or restrict GC to Rank-only)". To match the
   rewritten KILL-RUNG-03, it should read: "KILL-RUNG-03 recorded (stop QSPR investment, or GC contrast and threshold
   investment; no grant revoked: GC's `Rank` follows its GR-2 record, G-RUNG-06 arm (c))". This is High residue,
   the same class as 3c.
2. **BD-026** has a typo: "mapped to its registered text,, every pinned frankenscipy package". One comma too many.
3. BD-352's "ψ_mix (through `fchem-thermo-bridge` or a measured card)" is a correct use (a measured sorption
   isotherm). No change.
4. The §56 sentence "The consolidation after it added 27 edges and no bead …" is bead-graph history. If it counts as
   review chatter, C-GRAPH should decide; it is not a review tag.
5. **Snapshot.** §0.6.1 now lists PLAN_R4 at 15,054 lines. Create `planning/reviews/snapshots/PLAN_R4.md` from the
   final plan, and if any later edit changes the line count, correct the R4 churn cell.

## 6. Checker outputs (final run, plan at 15,054 lines)

```text
$ python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
defined=1708 referenced=1632 undefined=21 dup_in_K=0
  UNDEF: AN-001 BET-1 BET-2 BET-7 G-FC-4 GF-1 NL-1 NL-4 NL-8 OPEN-GYM-1 OPEN-OWN-LAB OPEN-OWN-RIDER UA-1 … UA-9
         (the known source-document false positives; the same 21 as at 3f060fa)
beads=257 edges=667 unknown_deps=[]
cycles=0 []
sinks_not_named_elsewhere=0 []
topo_order_violations=0 []

$ python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
… R4 projections: 37 of 37 OK; every R4 negative control refused …
BD ids cited in Part IX but missing []
largest WP SCC 35 outside ['WP-04', 'WP-15', 'WP-16', 'WP-21', 'WP-39', 'WP-41']
ALL OK

$ python3 -I planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md \
    COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews
entries=99 logs=['I-A', 'I-AR', 'I-D', 'I-EP1', 'I-EP2', 'I-S1', 'I-S2']
owner logs not yet written: []
no disposition in owner log (0): []
no R3X citation in plan (0): []

Code fences: 108 fence lines, balanced; every closer is a bare ``` (python3 toggle check).
Added prose lines (git diff 3f060fa, excluding table rows): none over 118 characters.
```

## 7. Plan sections changed by C-REG

Header Version row; §0.6.1; §2 (BET-07); §5 (NS-01 alias, NS-05 TARGET); §6.3; §9.6 (two edits); §12.2 (W1 row);
§14.4 (KILL-RUNG-03); §19.2; §24 (S10 identity rule); §36.8 (origin map); §40.3 (month 6); §44.3 (M2 count);
§47.2 item 3; §50.2 (G-RUNG-14, G-GYM-40); §51.1 (KILL-RUNG-03, KILL-WEDGE-02); App. A (count line, `ClaimOrigin`,
Determinism class, L1–L5); App. K (PD-250 source cell).

PASS C-REG DONE planning/reviews/R4_CONSOLIDATION_C-REG_LOG.md
