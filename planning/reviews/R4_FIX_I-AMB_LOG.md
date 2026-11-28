# R4 fix integration: I-AMB log

Integrator I-AMB. Scope: ambition programs A01–A10, scorecards, novelty claims and the franken_manim route.
Findings owned: R3XA-V7-03…12, V7-14, V7-15 and V7-18 (`R3X_AUDIT_V7.md`). Every edit was made with the Edit tool and
located by content. Scratch scripts are in `$TMPDIR/I-AMB/`. Sibling repositories were read only, with `git show`.

## 1. Dispositions

| Finding | Sev | Disposition | Plan sections changed | New IDs | Note |
|---|---|---|---|---|---|
| R3XA-V7-03 | Medium | Applied with correction | §54.15 (worked-trace paragraph) | — | Uses the §49.3 rule 2 digest instead of §29.7, and drops the hard-coded chain counts (§2.1) |
| R3XA-V7-04 | Medium | Applied with correction | §0.4 (new item 17); Part I summary table ("The answer") | — | Adds a closing sentence naming the falsifiers (BET-49, BET-180) |
| R3XA-V7-05 | Medium | Applied with correction | §28A preamble; ADR-041; RISK-41; §52 RISK summary row; §54.5 M3 process row; §56.6 M3 lanes row; BD-310 Done when (text only, no edges) | — | The G-WEDGE-02 exception for A03's SRP part is now in the preamble itself |
| R3XA-V7-06 | Medium | Applied with correction | NS-07; §28.3; App. K `FCHEM-GYM-MODEL-CONDITIONAL` | PD-267 | §28.3's own rule now reads "toward acceptance", so the rule and its exception agree |
| R3XA-V7-07 | Medium | Applied with correction | G-GYM-43 (§50.2); BET-42; §28A.1 A01 acceptance cell | PD-263, PD-315, PD-316 | Adds a sharpness arm and types the factor refusal (§2.5) |
| R3XA-V7-08 | Medium | Applied with correction | G-GYM-41 (§50.2); BET-43 (bet and falsifier); §28A.1 A02 acceptance cell; NS-41 TARGET; App. K G-GYM-41 meaning | PD-261, PD-262 | Minimality is now tested against known minima (§2.6) |
| R3XA-V7-09 | Medium | Applied with correction | §31.1 (`SourcingRecord`); §31.4; §26.3 DESIGN; §4.3 item 8; G-ID-40; §28A.1 A04 capability and acceptance cells; §29.6 GYM row; App. K | PD-264; `FCHEM-GYM-SOURCING-UNRESOLVED` | Type fields corrected (§2.7) |
| R3XA-V7-10 | Medium | Applied with correction | G-GYM-42 (§50.2); BET-45 falsifier; §28A.1 A05 acceptance cell | PD-260 | §11.3 has no "model-inadequacy record"; uses its catch-all and an AN record (§2.8) |
| R3XA-V7-11 | Medium | Applied with correction | FD-34 (§41.3, three fragments); OPEN-SUB-40; G-IO-40; ADR-042 (text and source); §28A.1 A07 phase and capability cells; §44 `[V] fchem-viz` row; §54 crate-creation `fchem-viz` row; §54.5 and §56.6 M3 rows (through V7-05) | — | Repository re-verified at the pin and at HEAD; the audit missed the Python portal path (§2.9) |
| R3XA-V7-12 | Medium | Applied with correction | §2 (new BET-180 row); G-GYM-45; §28A.1 A10 acceptance and kill cells; §1.2; §1.4; App. I.4; G-CLM-90 On fail; §51.2 BET→KILL map; App. K (BET-180, PD-266, G-GYM-45 meaning) | BET-180, PD-266 | The ablation holds the selection policy fixed, and the synthetic arm can only falsify (§2.10) |
| R3XA-V7-14 | Medium | Applied with correction | §26.5 "J-A and J-B" | — | Water, catalyst and surfactant are formulation knobs, not §26.3 route actions (§2.11) |
| R3XA-V7-15 | Low | Applied | G-CLM-40 (§50.2); BET-46; §28A.1 A06 acceptance cell | — | Adds that the randomization seed is sealed before the first session |
| R3XA-V7-18 | Low | Applied | G-GYM-46 (§50.2); BET-47 falsifier; §28A.1 A08 acceptance cell | PD-268 | I-PROC's §56.6 M4 row (V7-02) already closes G-GYM-46 |

Totals: 13 findings. 2 Applied, 11 Applied with correction, 0 Rejected, 0 Merged.

New IDs: BET-180; PD-260, PD-261, PD-262, PD-263, PD-264, PD-266, PD-267, PD-268 (proposed by the audit); PD-315,
PD-316 (my extra block, each grepped unused first); `FCHEM-GYM-SOURCING-UNRESOLVED` (proposed by the audit). Each has
its App. K row placed with its family; the refusal code also has its §29.6 GYM-row entry. No gate, kill, OPEN, ADR or
bead ID was minted.

## 2. Corrections to the proposed fixes, with evidence

### 2.1 V7-03

The finding was verified with python3 (`$TMPDIR/I-AMB/v703.py`, over `plan_beads_parse`):
- BD-300's dependencies are BD-112, BD-116, BD-117 and BD-132;
- it has 124 ancestors, BD-047, BD-450 and BD-075 among them;
- BD-136 is neither its ancestor nor its descendant;
- the longest chains are 27, 41 and 50 vertices to BD-075, BD-142 and BD-180 today, and 27, 43 and 52 with the edge
  BD-136 ← BD-300. That edge creates no cycle.

Correction 1. The proposed reopen mechanism was "rerun through the evidence dependency graph (§29.7)". That graph
belongs to replay capsules, an M3 row (§56.6), and it covers claims and decisions, not gates. So it does not exist at
M1. The mechanism that does exist at M1 is §49.3 rule 2. A change to any input a gate reads, including its obligation
definitions, invalidates the gate's execution-input digest, and the row falls to `ungated`. The text now uses that
rule, and it adds that each reopened gate's predicate is re-checked against the changed contract, because a rerun
alone does not catch a predicate that still encodes the old semantics.

Correction 2. The proposal wrote the chain counts (41, 50, 43, 52) into the plan. I-SUB, I-DEL and I-PROC are
editing beads now, so those counts would go stale. The text states the trade-off without numbers.

Also note for the stricter option: BD-300 sits below BD-136 in the §56 table, so the edge BD-136 ← BD-300 would also
need BD-300 moved up.

### 2.2 V7-04

The executive-judgment promise was checked against `R3X_deep_review_external.md:29-31`. Item 17 adds "architecture"
to the review's "chemistry and processing choices", which is owner ambition 3. Item 17 also gains one closing
sentence: "That the composition improves decisions is a bet, never a premise (BET-49, BET-180)." A Part 0 product
promise would otherwise read as an assertion.

### 2.3 V7-05

The review's map was checked (`R3X_deep_review_external.md:71`): the first workstream is "S01, A01, A03". Corrections:
- **The preamble's exception.** The proposal kept "No lane draws critical-path budget before G-WEDGE-02" unchanged in
  the §28A preamble, but excepted A03's SRP part only in ADR-041 and RISK-41. The preamble now carries the exception
  itself.
- **Tranches stay.** Being outside the cap does not exempt A01 and A03 from tranches, gates or kills; the text says
  so.
- **Residue.** The §52 RISK summary row ("at most three active lanes") was aligned.

### 2.4 V7-06

The proposal left §28.3's own first clause, "cannot be promoted or spend lab budget". The very next sentence lets a
diagnostic measurement be bought, which is lab spend, so the two contradicted. §28.3 now reads "toward acceptance",
like NS-07 and App. K. The honest control names its gate (G-GYM-03, which tests every detector's honest control) and
its refusal code (`FCHEM-GYM-MODEL-CONDITIONAL`). PD-267's App. K row cites §28.3 (G-GYM-03).

### 2.5 V7-07

- **Vacuous sets.** Coverage at the nominal level alone passes a vacuous inverse pass that always returns the prior
  support. Arm (a) now also requires the set to be strictly narrower than the prior support on worlds whose traces
  identify the state, and adds the planted vacuous pass, PD-315.
- **Coverage tolerance.** Coverage is judged at an exact binomial tolerance over a frozen number of worlds, with seeds
  sealed before the run.
- **The factor refusal is typed.** The proposal said "refuses at graph build" without a code, and every refusal is
  typed. It now uses `FCHEM-GYM-EXTENSION-GAP`. Per §37.6, "gaps are contracts": the refusal names the contract a
  missing capability must satisfy (schema, units, domain …), and §28A.3 requires every new law to carry that
  contract. The planted incomplete factor is PD-316. No new refusal code was minted.
- **The A01 cell.** The §28A.1 A01 acceptance cell now names both arms.

### 2.6 V7-08

The proposal tested minimality with "the change shortened by one resolution step stays certified infeasible". That
checks only one ray of a multi-dimensional change. The test now also places battery cases with a minimal change
known by construction, and requires the returned change to lie within the declared resolution of that minimum. BET-43's
bet text and NS-41's TARGET carried the same one-directional wording and were aligned.

### 2.7 V7-09

- **`yield_frac` type.** It is `RatInterval`, not `QtyInterval`. A dimensionless uncertain fraction uses
  `RatInterval` in §31.1, as `core_mass_fraction` does; `QtyInterval` carries dimensioned quantities, as thickness
  does.
- **`Catalogue` field.** It is `Catalogue { ingredient, spec }` rather than `grade`, because an `IngredientRef` can be
  a `Molecule` or `Polymer` as well as an `OpaqueGrade`.
- **Purification operations.** `purification: Vec<Operation>` reuses the route-step type. The comment says that new
  route operations (purification steps) enter through §28A.3's extension path, which lists "synthesis route"
  explicitly.
- **A missing record also refuses.** The refusal now also covers a sheet with no record at all, which is the base
  rule "no `lab.sheet` without a `SourcingRecord`".
- **Wrapping.** The proposed §26.3 line exceeded the wrap width and was rewrapped.
- **Residue.** The A04 capability and acceptance cells still said "sourcing record(s)"; they were fixed. `§31.4` was
  added to the §29.6 GYM row's section list.

### 2.8 V7-10

- **No such record in §11.3.** The proposal returned "a model-inadequacy record (§11.3)", but §11.3 defines no such
  record. What it defines is a decision-facing claim's catch-all ("other mechanism") and the anomaly record `AN-###`.
  The text uses those.
- **Detection is probabilistic.** With finite data, "always returns inadequacy" cannot be tested, and a selector that
  always reports inadequacy would pass that arm. The arm now bounds recovered-family reports in out-of-bank worlds by
  a declared false-recovery rate. The in-bank recovery arm still prevents the always-inadequate selector from passing.
- **Residue.** BET-45's falsifier and the A05 cell were aligned.

### 2.9 V7-11: franken_manim, verified read-only

| Repository point | Revision |
|---|---|
| The pin | `81001ba65b` (2026-11-27) |
| HEAD | `bb9b9fec6c` (2026-11-28), 5 commits later, all `perf(render)` |

`git diff --stat 81001ba65b HEAD -- crates/fmn-cli` is empty. Results, identical at both revisions:

| Claim | Evidence | Result |
|---|---|---|
| Standalone `fmn` input surface | `crates/fmn-cli/src/lib.rs:6996-7067`, `resolve_native_render_input`: `@builtin` names, or a path whose extension is `.fmtl`; anything else is a `capability` error ("the standalone native artifact reader currently accepts the authoritative FMTL/1 .fmtl format"); `README.md:514` | Confirmed: the CLI cannot read an fchem-written view file |
| FMTL/1 authorship | `docs/FMNT1_TIMELINE_BUNDLE.md:52-56` ("the writer PROVES reconstructibility … through the engine and through record-lerp, and requires bit-identity"); `docs/NATIVE_SCENE_BUNDLES.md` (`fmn::export_bundle` runs a `SceneConstruct`) | Confirmed: writing FMTL/1 requires linking `fmn` |
| Cross-platform bit identity | `README.md:812`, `:827` (1.0 target text); `README.md:719-721` ("single-host identity holds in v0.5.0; the cross-platform matrix has not been re-verified since the 2026-09-24 CI run") | Confirmed: target tense only |
| Version, asupersync pin | `Cargo.toml:33` (`0.5.0`), `:44` (rev `a5d23e8dd2c8…`) | Confirmed |
| A path the audit missed | `README.md:551-566`: `fmn-python scene.py Scene --format png --reproducible` is shipped at v0.5.0; `docs/dist/python_wheel.md`: host CPython `>=3.13,<3.14`, NumPy exactly 2.5.2 | A Cargo-free route exists only if fchem emits Python scene source for a host CPython. Appendix I ("no Python … at runtime") excludes it, and FD-34 now says so |

The franken-manim-mega-skill's front-door table agrees: the `fmn` CLI takes "builtins, FMTL bundles", and its CLI.md
says "any other file | Exit 4: only `.fmtl` is accepted".

So the audit's conclusion holds, and the fix was applied:
- the default (a) is plain views with no renderer;
- franken_manim is reachable only through (b);
- cross-host identity is claimed only after the pinned build re-verifies its platform matrix.

Residue beyond the audit's list was fixed in:
- the §44 `[V] fchem-viz` row;
- the §54 crate-creation `fchem-viz` row;
- the A07 capability text;
- ADR-042's source cell.

FD-35 (franken_threed) was left as stated, since the audit verified it.

### 2.10 V7-12: the novelty claim made falsifiable

The proposal's ablation baseline was "per-property models, the formulation-only process baseline and the gap ladder,
no shared graph". The complete system selects experiments with campaign state and VOI. A baseline that selects with
the gap ladder would let a VOI-versus-heuristic gain count as an integration gain, and that question is BET-13's, not
§1.2's. The ablation therefore keeps the same selection policy, run per property, and reports the gap ladder beside it
as a cheaper null. "Same pieces used separately" then means exactly that.

**The synthetic arm can only falsify.** Hidden worlds drawn from the system's own model family favour the joined
system by construction. So BET-180 states "a synthetic pass is necessary, never sufficient: only the physical arm can
show the claim", and G-GYM-45 requires the custodian's synthetic worlds to include generators outside the system's
own model set.

**The falsifier is powered.** BET-180's falsifier says "no powered … reduction at its declared effect", following the
§2 preamble's definition of "powered". An unmeasured arm is `UNMEASURED-KILLED` at that arm's date (E036).

**§1.2 says what happens on failure.**
- BET-180 is the falsifier.
- BET-42 and BET-49 test the claim in one family each, and a pass of either supports only that family.
- If BET-180 fails or cannot be measured, the claim "is reported as not shown, whatever the engineering gates show".

Keeping BET-49 there is correct only because I-PROC had already applied V7-02 (G-GYM-40's baseline is now "the same
components used separately"); I checked the plan before writing it. §1.4 and App. I.4 cite BET-180 and BET-42.

**Residue fixed:**
- G-CLM-90's On fail ("no novelty claim beyond BET-42 and BET-49") now includes BET-180;
- the §51.2 BET→KILL map adds BET-180 → KILL-PORT-40, whose miss reports §1.2's claim as not shown.

### 2.11 V7-14

The proposal listed "(water, catalyst, surfactant, mould temperature, venting, mixing energy)" as "the route actions
of §26.3". Water, catalyst and surfactant are formulation actions: §26.3's formulation row, and §31.3's left column
("Water pphp, surfactant, mould, vent, capsule pphp"). They reach achieved state through SRP, but they are not route
actions. J-A's formulation knobs now name blowing level (water), catalyst and surfactant. The route actions are those
§26.3 actually lists from M2: mould temperature, venting, mixing energy, entrained-air level and conditioning. "SRP's
lumped-film domain" was checked: it exists (§20A; BD-304).

## 3. Counts affected (for the consolidation pass; none edited)

| Count | Change |
|---|---|
| App. K "BET — Bets (33)" | +1 (BET-180). It becomes 35 if I-DEL adds BET-181 |
| App. K "PD — Planted defects (108)" | +10 (PD-260, -261, -262, -263, -264, -266, -267, -268, -315, -316) |
| App. K "FCHEM — Refusal codes (FCHEM-*) (255)" | +1 (`FCHEM-GYM-SOURCING-UNRESOLVED`) |
| App. K total ID count (if stated in its preamble) | +12 |
| §0.4 "the most important sentences" | Now 17 items. No count of them is stated anywhere (grep `§0.4`: none) |
| Gates, kills, OPEN, ADR, beads | Unchanged. No new IDs; G-GYM-43's arms are arms of an existing gate |

## 4. Cross-integrator notes

1. **I-PROC (V7-02), §54.6 M4 process row.** It reads "A01's J-B demonstration (G-GYM-43)" and "A10's synthetic
   benchmark". For consistency with the §56.6 M4 row that I-PROC already wrote, these should read "G-GYM-43 (b)" and
   "A10's synthetic benchmark with its ablation arm (G-GYM-45; BET-180)". I did not edit the row; V7-02 owns it.
2. **I-PROC (V7-02), G-GYM-40's frozen baseline.** It is "the formulation-only model, independently fitted
   per-property models and the gap ladder". If the joined chain selects assays by VOI or campaign state, a
   "fewer assays" win could come from the selection policy rather than from integration (BET-13's question). G-GYM-45's
   ablation now holds the selection policy fixed and reports the gap ladder beside it. I suggest the same rule for
   G-GYM-40, or the consolidation pass should check it.
3. **I-DEL (V7-17).**
   - BET-180 is in place after BET-49, in §2 and in App. K. Insert BET-181 after BET-180.
   - Add BET-181 to the §51.2 BET→KILL map, which now reads "BET-42 to BET-48 and BET-180 (A10) each end their lane
     through KILL-PORT-40".
   - The §28A.1 A07 kill cell is still "KILL-PORT-40"; V7-17's "BET-181; KILL-PORT-40" applies there. I edited only
     A07's phase and capability cells.
4. **I-DEL (V7-13).** The §54.12 calendar and §54.0 rows can use these arm names, which now exist: G-GYM-43 (a) and
   (b); G-GYM-45 synthetic (BET-180); G-GYM-46; G-GYM-40 (r) and (p).
5. **I-EV (V7-01).** BET-180 exists, so the §54.15 value-scorecard source cell can cite "(G-GYM-45; BET-180)" as
   proposed. In the PD table, PD-265 belongs between PD-264 and PD-266.
6. **I-SUB or I-PROC (BD-300).** BD-300's Done when could cite the §49.3 rule 2 reopen rule that §54.15 now states. It
   is optional; I did not edit the bead.
7. **I-PROC (V7-16), optional.** GOAL-40 still reads "thickness, mould and scale", without "mixing". The audit marks
   adding "mixing" there as optional.
8. **Checkers, run after my edits:**
   - `check_plan_ids.py`: none of my IDs is undefined, and there are no App. K duplicates.
   - The open undefined IDs belong to others' work in progress: PD-120, PD-121, PD-222, PD-223, PD-250 and
     OPEN-SUB-170.
   - `check_beads_dag.py`: `cycles=0`, `topo_order_violations=0`. Its one FAIL ("a negative control was not refused")
     is identical on `snapshots/PLAN_R3.md`, so it predates this pass.
   - `r3x_coverage.py`: no missing entries.
