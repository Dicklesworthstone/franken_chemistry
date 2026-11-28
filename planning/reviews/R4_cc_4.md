# R4 plan review: cc_4

Reviewer cc_4 (Claude), round R4, prompt `planning/brenner/intake/MO-07-plan-review-R4.md` (focus row cc_4).

**What I reviewed.** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, 14,476 lines (`wc -l`). It is byte-identical to
`planning/reviews/snapshots/PLAN_R3.md` (`cmp` reports no difference).

**Method.** I read the plan as its first implementer would: Part 0 and Part I, then Part IX (§54–§56), then the
sections each early bead cites. I read the R3X integration logs and both consolidation logs.

**Conventions.**
- A bare line number is a plan line.
- Helper scripts are in `$TMPDIR/r4cc4/` (`/var/folders/vt/n2xyn_s51b97_j3yh2qbqcnc0000gn/T/r4cc4/`). All of them only
  read the plan:
  - `parse.py` parses the §56 bead tables.
  - `dag.py` checks structure, exits and projections.
  - `proj.py` runs branch projections and the R4 what-if cases.
  - `c_margin.py` runs the numbers for check (c).
  - `show.py` prints beads.
  - `diffcheck.py` checks the diffs in this file against the plan.
- In the diffs, many rows are long table rows. For those, each `-` line is an exact, contiguous substring of the cited
  line, and the `+` line replaces exactly that substring. A ` ` line is unchanged context. `diffcheck.py` confirms
  that every `-` line and every context line occurs exactly once in the plan (§5).
- **Severity scale.** I use the scale of R3 (`R3_agy_1.md:14-34`).
  - **High:** a fresh implementer who follows §56, on the main path or on a branch the plan allows, is blocked or
    builds the wrong thing.
  - **Medium:** two texts contradict each other, but a fail-closed reading exists, or a criterion is wrong and costs
    schedule or evidence.
  - **Low:** wording.

---

## 1. Verdict

**NOT STEADY.** No redesign is needed, and no finding changes an architectural decision or a month.

**Structural reason.** R3X added two new kinds of plan state, but the older machinery they depend on was not migrated:

- **Operation-scoped grants (§6.0, EP-02/03).** The composition rule and the staging of its M0 gate still assume an
  ordered permission (R4-cc_4-01).
- **Shelvable research modules on the wedge path (ADR-063; S10, S12, S15).** The branch-manifest mechanism of §56.7
  item 5 knows only the worker and D-003 branches. A shelving that ADR-063 permits therefore has no recorded form, and
  it blocks the M2 exit (R4-cc_4-02).

Both are local edits; the diffs are below. After them, I expect a further round to produce only marginal changes **[U]**
(this is a forecast).

**Counts:** 0 critical, 2 high, 4 medium, 4 low.

**Answers to the focus checks.**

- **(a) Can a shelvable research lane block G-WEDGE-02? Yes.**
  - BD-400 (S12, the capsule population) is a dependency of BD-180 and of the wedge row BD-169.
  - BD-403 (S15) and BD-404 (S10) are dependencies of BD-172, which reaches BD-180 through BD-177.
  - ADR-063 (12917) says each such module is "on failure shelved", but none of these beads has a shelved form. No
    recorder is named for a shelving, and §56.7 item 4 closes BD-180 only when every blocker is closed with evidence.
  - Projection: shelving any one of them without a manifest leaves BD-180 depending on a gated bead, and 8 to 10 live
    beads fail to reach the exit (`proj.py`).
  - ADR-063 also says "none takes critical-path budget before its gate"; these edges put the modules on the exit path.
  - The edge semantics I propose are in R4-cc_4-02.
- **(b) Scoped or whole-row D-003 freeze? §54.0 rule 7 and G-VV-101 are right.**
  - §56.5's whole-row manifest is defensible only as an upper bound.
  - By the beads' own done-when text, BD-144…BD-148 read dev oracles, synthetic fixtures and MVC data, not the PU
    series (11648–11653). The series-dependent core is BD-153 (ADR-016.3), and its closure gates only BD-155 (K1) and
    BD-171 (J-B-04).
  - That scoped manifest needs four released edges and no added edge. It projects cleanly alone and composed with
    either worker branch (`proj.py`).
  - Eight places still state the wholesale freeze, BD-143's done-when among them (R4-cc_4-03).
- **(c) Should the data-only margin gate the contrast grant? No.**
  - The "≥ 0.10 above the frozen data-only arm" margin and its paired lower bound are a `UtilityComparison`. They
    belong beside the validity verdict, in portfolio allocation (which arm a campaign uses by default to discard) and
    in the research and product value scorecard (§54.15). They do not belong in GR-3.
  - As wired, the same model with true sign accuracy 0.95 earns the grant with probability 0.855 against a weak
    data-only arm (0.55), but 0.076 against a good one (0.85) (`c_margin.py`). This is the failure that EP-15's
    acceptance test forbids.
  - KILL-GYM-03, a correctness consequence, can fire on the margin alone, against §51.0 (10198–10201).
  - Deleting the margin alone would loosen the rule, because the remaining "sign accuracy ≥ 0.75" is a point threshold:
    a model with true accuracy 0.70 passes it 41.6 % of the time at n = 20. The ordinal arm therefore becomes an
    exact lower-bound contract (R4-cc_4-04).
- **(d) Are the two NL-05 statements consistent? Not fully.** They agree on the core refusal. They differ in three ways:
  - Whether a measured-derived record must retain its measurement model and uncertainty.
  - Whether `data/chemdb` may hold fitted cards ("measured or reference only" against `data/chemdb/models/`).
  - Their gate lists.
  - In addition, §36.8 places `LatentStateInference` outputs in `data/chemdb`, which both NL-05 statements and §32.7
    item 4 refuse. This is the one epistemic loosening I found (R4-cc_4-05).

**Fallback branches.**
- **Worker never built, and worker not admitted.** These read consistently across §37.5, §43, §50, §51, §54.3,
  §54.10, §56.5, BD-016 and BD-082, with one exception: the BET-02 row in §2 still sends a budget miss to fail-closed
  KILL-WK-03, against ADR-112 (R4-cc_4-06).
- **D-003.** This branch is inconsistent; see R4-cc_4-03.

**Other epistemic rules.** I found no other loosening (§4).

---

## 2. Findings

| ID | Severity | Section | Problem | Fix |
|---|---|---|---|---|
| R4-cc_4-01 | **High** | §6 table (887), §6.9 INV-CLM-04 (1176), G-CLM-03 (1187, 10053), §37.5/§54.2 G-WEDGE-00 (10728), WP-05 (11132), BD-047 (11417), BD-450 (11443), ADR-071 (12920), glossary (11882), App. K (13080) | "Weakest input wins on every axis" still governs permission, which contradicts INV-CLM-70 (no `Ord`, no min/max), NL-07, the §6.7 Permission row and §6.0 rule 1 (grants intersect). It is also mis-staged. BD-047 (M0) owns G-CLM-03 and an NL-07 grant test before BD-450 builds grants, and BD-450 depends on BD-047. G-CLM-03 also covers INV-CLM-03 (grants) and NL-70, but `EndpointValidation` first exists at BD-459 (M2), which itself "reruns G-CLM-03". G-WEDGE-00 requires G-CLM-03 at M0 with no deferral. This is a §56.7 item 3 planning error. | State the per-axis rule: weakest input on the ordered axes, intersection on validity and grants, no inherited authority. BD-047 keeps the ordered-axis arms. BD-450 reruns G-CLM-03's grant arms and takes the NL-07 metamorphic test. The NL-70 arm is deferred at M0 under §54.0 rule 2, with BD-459 as owner. Regenerate App. K. |
| R4-cc_4-02 | **High** | ADR-063 (12917), §56.7 item 5, BD-169, BD-172, BD-180, BD-400, BD-403, BD-404 | Check (a). ADR-063 modules on the exit path (BD-400; BD-403 and BD-404 via BD-172) have no shelved form and no shelving recorder. A permitted shelving blocks BD-169 or BD-172, then BD-177 and BD-180, so the M2 exit cannot close. Their kills (KILL-RUNG-61, KILL-DUR-60, KILL-DUR-61) fire only at the M4 exit. | Give each module bead on an exit path a shelved form: it closes on its §54.9 record and is its own recorder. A record edge is satisfied by that record. A science edge is satisfied only when the dependent has a declared shelved-input form (the module's kill fallback); otherwise the dependent is gated with it. Run a single-shelving projection per module, alone and composed. Writing a shelving record is allowed under any freeze. |
| R4-cc_4-03 | Medium | §56.5 (11616–11618), BD-143, §37.5 freeze row (6872), §34.2 (6271), BET-05 (573), §40.3 (7655), §44.5 (8752), §54.4 (10757, 10761), §54.10 (10850), §54.11 (10890–10894), ADR-016.12 (8671) | Check (b). The default manifest gates whole crates. Rule 7 and G-VV-101 scope the freeze to evidence dependencies, and G-VV-101's "On fail" calls the unscoped freeze a planning defect. BD-143's done-when ("marks thermo-bridge, rung-meso, durability and `fchem-laws` slipped") contradicts BD-123 one bead upstream. §54.4's row contradicts itself. | Make the scoped manifest the default; the widest stays an upper bound. Seed it from BD-610's query (today: BD-153, closure BD-155 and BD-171; 4 released edges, 0 added). Split the §37.5 freeze row per G-WEDGE-02 row. Rewrite the wholesale sentences. |
| R4-cc_4-04 | Medium | GR-3 (1045), §25.8 (4419–4420), G-CLM-01 (10029), KILL-GYM-03 (10239), §54.15 (scorecard row) | Check (c). The data-only margin gates `ContrastGrant`, so validity depends on how good the comparator is (`c_margin.py`). KILL-GYM-03 fires on a utility miss, against §51.0. The ordinal arm's 0.75 is a point threshold and not a risk contract (CP lower bound 0.544 at 15/20). | The ordinal validity arm becomes an exact one-sided lower bound ≥ p₀ (default 0.75) at its allocated α. The margin and the gain's lower bound move to the `UtilityComparison`, the discard default and the §54.15 scorecard. KILL-GYM-03 fires only on the validity arms. |
| R4-cc_4-05 | Medium | NL-05 §7.4 (1300), NL-05 §32.8 (5984), §36.8 (6654), §0.5 (216), App. K (13246), G-DATA-97 (6668, 10012) | Check (d). §32.8 drops §7.4's "measurement model and uncertainty retained" condition. "Measured or reference only" contradicts the `data/chemdb/models/` destination. The gate lists differ. §36.8 places `LatentStateInference` in `data/chemdb`, which §32.7 item 4 and §7.4 refuse. | Make §7.4 canonical, with §32.8 as the enforcement statement. Name both collections. A latent-state inference goes to `ledger/computed` with its role bound. Add a G-DATA-97 planted arm. |
| R4-cc_4-06 | Medium | §2 BET-02 (570) | The fallback column sends every BET-02 falsifier, the budget arm included, to fail-closed KILL-WK-03. ADR-112, §43.4, §43.5 (8474–8480) and §51.2 (10281) send a cost miss to KILL-WK-01 (performance status; correct results keep their authority). | Split the fallback: budget arm → KILL-WK-01; R002 arm → KILL-WK-03. |
| R4-cc_4-07 | Low | GR-3 (1045) | "GR-2 plus" makes a family-wide `RankGrant` record a precondition of every `ContrastGrant`, which is a residual ladder (the glossary, 11998: "no kind is above another"). A model that is accurate for local edits but has no family-wide rank record is denied. | "GR-1 plus" (included in R4-cc_4-04's GR-3 diff). This tightens nothing away: IR-3 still limits a contrast to its own pair. |
| R4-cc_4-08 | Low | §54.3 (10746) | "Network outputs Prior or SeedPrior" mixes the form axis with the grant label. | "in `Prior` form, holding only `PriorUse` (`SeedPrior`)". |
| R4-cc_4-09 | Low | §54.16 (11035–11084) | The items are numbered 1, 2, 4, 3. "The stress scenario governs" does not say how it combines with rule 8's "feasible only under the base scenario". | Renumber. The base scenario takes the stress inputs until OPEN-PORT-100 answers. |
| R4-cc_4-10 | Low | §0.6.1 (300, 310) | The snapshot list omits PLAN_R3, and the line count "about 14,480" is stale (actual: 14,476). | Update both. |

---

## 3. Revisions

### R4-cc_4-01 [High]: give "weakest input wins" its per-axis meaning, and stage G-CLM-03 by owner

**Evidence.**

The new contract:
- INV-CLM-70 (1177): "`UsePermission` implements no `Ord` or `PartialOrd`; no code compares, minimizes or maximizes
  over permissions". BD-450 enforces this with a compile-fail test (11443).
- The §6.7 Permission row (1120) and NL-07 (1302) make composition an intersection of grants carried by implication
  rules.
- §6.0 rule 1 (909–911): "a derived claim inherits only the uses justified by its load-bearing inputs".

The older text, which still reads "every axis":
- Line 887: "the weakest load-bearing input wins on every axis".
- INV-CLM-04 (1176): "Every axis of §6.7 composes weakest-input-wins".

That is false for four §6.7 rows:
- Permission is an intersection (1120).
- Authority is `None` unless the composite is itself admitted (1119).
- Validity is an intersection of domains (1123).
- ER rung is also bounded by the composite's own scoring record (1122).

The same phrase recurs in WP-05 (11132), BD-047's title (11417), ADR-071 (12920), the glossary (11882) and App. K
(13080).

Staging:
- BD-047 (M0) owns "G-CLM-03 over ≥ 10⁵ random provenance DAGs" and an "NL-07 metamorphic test (a weaker input never
  adds a grant)" (11417).
- Grants do not exist until BD-450, which depends on BD-047 (11443). "Weaker" has no meaning without an order.
- G-CLM-03 (1187, 10053) also covers INV-CLM-03, "Every `OperationGrant` is built by `grant()`" (1175), and NL-70.
- `EndpointValidation` is first built by BD-459 (M2, 11669), whose done-when says "G-CLM-03 rerun shows adding the
  receipt changes no component's grants".
- G-WEDGE-00 lists G-CLM-03 as an M0 acceptance gate (10728) with no deferral note.
- §56.7 item 3 calls a bead whose criteria need a later-phase gate "a planning error … reopened as a split".

**New evidence against the C-REG sweep.** `CONSOLIDATION_C-REG_LOG.md:132` kept all 22 hits because each is "the
composition default … None states a universal claim-permission rule".
- INV-CLM-04 and line 887 say "every axis", and Permission is a §6.7 axis.
- BD-047's done-when tests grants.
- So the default does state a permission rule, and that rule contradicts INV-CLM-70.

The R3X integration introduced it. `R3X_I-EP1_INTEGRATION.md:127` says "INV-CLM-04 restated … G-CLM-03 extended".

**Consequence.** An implementer of BD-047 has two options, and both are wrong:
- Compose permissions by a minimum. BD-450's compile-fail test and INV-CLM-70 then reject the code.
- Leave G-CLM-03 red. BD-075 then cannot close.

**Rationale for the fix.**
- No rule changes. Each axis keeps the rule its §6.7 row already states.
- The test arms move to the bead that builds the type they exercise.
- The NL-70 arm is a capability deferred under §54.0 rule 2 (10643–10653), with a named owner, as the plan already
  does for the cross-ISA arm.

```diff
@@ 887 (§6 table, Propagation row)
-Compositional default: the weakest load-bearing input wins on every axis.
+Compositional default, per axis (§6.7): the weakest input wins on the ordered axes (numerical kind, colour, ER rung, determinism class); validity domains and grants intersect, a grant surviving only through a registered implication rule or declared monotone map (NL-07; no order over `UsePermission`, INV-CLM-70); authority is never inherited.
@@ 1176 (§6.9)
-| INV-CLM-04 | Every axis of §6.7 composes weakest-input-wins unless the composite's own `EndpointValidation` resolves for that endpoint (GR-8, NL-70) | G-CLM-03 |
+| INV-CLM-04 | Every axis of §6.7 composes by its own row: weakest input on the ordered axes (numerical kind, colour, ER rung, determinism), intersection on validity domains and grants (NL-07, INV-CLM-70), no inherited authority; only the composite's own `EndpointValidation` changes this, for that endpoint (GR-8, NL-70) | G-CLM-03 |
@@ 1187 (§6.9)
-| G-CLM-03 | NL-01…NL-08, NL-70 and INV-CLM-04 hold over ≥ 10⁵ random provenance DAGs (mining PO-PLUMB-1 pattern); adding an endpoint receipt never changes a component's grants | **TARGET** 100%; M0 |
+| G-CLM-03 | NL-01…NL-08 and INV-CLM-04 hold over ≥ 10⁵ random provenance DAGs (mining PO-PLUMB-1 pattern): the ordered-axis arms at BD-047; the grant arms (INV-CLM-03, NL-07 intersection) at BD-450. NL-70 arm (adding an endpoint receipt never changes a component's grants): deferred at M0 under §54.0 rule 2, owner BD-459 | **TARGET** 100%; M0 (NL-70 arm M2) |
@@ 10053 (§50.2 G-CLM-03†)
-| `fchem-claim` | M0 | NL-01…NL-08, NL-70 and INV-CLM-04 hold over ≥ 10⁵ random provenance DAGs (mining PO-PLUMB-1 pattern); adding an endpoint receipt never changes a component's grants; TARGET 100 % |
+| `fchem-claim` | M0; NL-70 arm M2 (BD-459) | NL-01…NL-08 and INV-CLM-04 hold over ≥ 10⁵ random provenance DAGs (mining PO-PLUMB-1 pattern), ordered-axis arms at BD-047 and grant arms at BD-450; the NL-70 arm (adding an endpoint receipt never changes a component's grants) runs at BD-459 and is listed deferred at M0 (§54.0 rule 2); TARGET 100 % |
@@ 10728 (§54.2 G-WEDGE-00 acceptance)
-Claims and rungs: G-CLM-02, -03, -04 (K-VER and refusal arms)
+Claims and rungs: G-CLM-02, -03 (its NL-70 arm listed deferred with owner BD-459), -04 (K-VER and refusal arms)
@@ 11132 (WP-05)
-weakest-input-wins as the compositional default
+the per-axis compositional default (weakest input on ordered axes, grant intersection; NL-07)
@@ 11417 (BD-047)
-| BD-047 | Origin × form × permission, `EstimatedDeclaration`, weakest-input-wins (the compositional default; grants are BD-450's) | WP-05 | BD-046, BD-045, BD-023 | G-CLM-03 over ≥ 10⁵ random provenance DAGs; G-CLM-02 rejects a caller-minted `Color::Validated` at every boundary; NL-07 metamorphic test (a weaker input never adds a grant); e2e: `J0-touch`/latent budget declared Prior |
+| BD-047 | Origin × form, `EstimatedDeclaration`, and the ordered composition axes (weakest input on numerical kind, colour, ER rung and determinism; grants and their intersection are BD-450's) | WP-05 | BD-046, BD-045, BD-023 | G-CLM-03's ordered-axis arms over ≥ 10⁵ random provenance DAGs; G-CLM-02 rejects a caller-minted `Color::Validated` at every boundary; metamorphic: weakening one input's numerical kind, colour or ER rung never strengthens the composite on that axis; e2e: `J0-touch`/latent budget declared Prior |
@@ 11443 (BD-450)
-G-CLM-70 both arms (PD-171 fails; the honest disjoint pair passes);
+G-CLM-70 both arms (PD-171 fails; the honest disjoint pair passes); G-CLM-03's grant arms (INV-CLM-03, NL-07) rerun over ≥ 10⁵ random provenance DAGs, with the NL-07 metamorphic test moved from BD-047 (removing a grant from one load-bearing input never adds a grant to the composite);
@@ 12920 (ADR-071)
-Composition keeps the weakest-input default (NL-07)
+Composition keeps the per-axis default of §6.7, weakest input on ordered axes and intersection of grants (NL-07)
@@ 11882 (glossary, ComposedEvidence)
-every §6.7 axis composed by the weakest-input default (NL-07)
+every §6.7 axis composed by its own row (weakest input on ordered axes, grant intersection; NL-07)
@@ 13080 (App. K; regenerate per ADR-117)
-| INV-CLM-04 | Every axis of §6.7 composes weakest-input-wins unless an endpoint validation resolves | §6.9 |
+| INV-CLM-04 | Every §6.7 axis composes by its own row (ordered axes weakest-input; grants intersect) unless an endpoint validation resolves | §6.9 |
```

**Optional wording, not required.** NL-07's "a stronger use" (1302) and INV-CLM-71's "a stronger use for any method
family" (1178) read as an order. "A use outside its policy row" says the same thing without implying one.

---

### R4-cc_4-02 [High]: shelving edge semantics for ADR-063 modules on the exit path (check a)

**Evidence.**

What ADR-063 promises (12917): every S10–S23 module is "on failure shelved with its design, harness and kill record in
one §54.9 state; none is dropped and none takes critical-path budget before its gate". §54.0 rule 7 (10688–10689)
adds: "A stopped lane stays a design with re-entry criteria".

Where the modules sit:
- **BD-400 (S12; deps BD-145, BD-152).** Its direct dependents are BD-169 and BD-180.
  - BD-169 is G-WEDGE-02 row 2. Its done-when requires "the population kernel's recovered fraction (BD-400) reported
    beside the scalar crystal-fraction reduction" (11687).
  - BD-180 cites "G-RUNG-61 (BD-400)" (11720).
- **BD-403 (S15) and BD-404 (S10).** Their only dependent is BD-172, which requires "BD-403's surface state and
  BD-404's structural-state slot" (11697). BD-172 feeds BD-177 (row 8) and then BD-180.

What is missing:
- None of BD-400, BD-403 or BD-404 has a shelved form (11686, 11695, 11696).
- Their kills fire only at the M4 exit: KILL-RUNG-61 (10276), KILL-DUR-60 (10273) and KILL-DUR-61 (10274).
- The branch-manifest recorders are only BD-016, BD-082 and BD-143 (§56.7 item 5).
- §56.7 item 4: "The exit records … close only when every blocker is closed with evidence".

Why the other non-wedge records under BD-180 are fine. C-GRAPH says BD-180 "waits on their records, not on PASS"
(`CONSOLIDATION_C-GRAPH_LOG.md:198-199`). That holds for the record beads, which close on any outcome:
- BD-307 closes on "pass, `MEASURED-MISS` or `UNMEASURED-KILLED`".
- BD-309 closes even "if no family is eligible".
- BD-301 and BD-310 are records.

It does not hold for the build beads BD-400, BD-403 and BD-404, whose done-when criteria require their tests to pass.

**Projection** (`python3 proj.py`, section "R4 what-if: shelving one ADR-063 research module"):

| Case | BD-400 shelved | BD-403 shelved | BD-404 shelved |
|---|---|---|---|
| No manifest: BD-180 still depends on a gated bead | yes | yes | yes |
| No manifest: live beads that lose the exit | 10 (BD-152, BD-172, BD-184, BD-187, BD-191, BD-352, BD-354, BD-403, BD-404, BD-504) | 8 | 8 |
| Release-only manifest (BD-180 → BD-400, BD-169 → BD-400; BD-172 → BD-403; BD-172 → BD-404): projection check | OK | OK | OK |

A released science edge is honest only if the dependent's form changes with it.

**Why not remove the edge (C-GRAPH's "sink rule").** Removing BD-180 → BD-400 orphans BD-400 on both worker branches
(`CONSOLIDATION_C-GRAPH_LOG.md:49-50, 91`). The edge stays, and its closure semantics change.

**Proposed semantics.** The pattern already exists for the worker: BD-082's "G-WK-01 miss form" closes the bead on a
`MEASURED-MISS` record, keeping the built crate and its receipts (11483). The proposal extends that pattern to ADR-063
modules.

1. **Shelved form.** An ADR-063 module bead on an exit path closes on its §54.9 shelving record:
   - The record is `MEASURED-MISS`, or `UNMEASURED-KILLED` at the phase cut under E036.
   - The design, harness, planted defects and kill record are kept.
   - The module's refusal arms must still pass. The fail-closed minimum is the refusal path that the kill fallback
     keeps.
   - The module bead is its own recorder. It is an ancestor of every dependent whose form changes, which §56.7 item 5
     requires.
2. **Record edge** (an exit or record bead citing the module's gate). This edge is satisfied by the shelving record.
3. **Science edge** (a bead consuming the module's output). This edge is satisfied only when the dependent has a
   declared **shelved-input form**, the module's kill fallback brought forward. A dependent without one is gated with
   the module through the branch manifest.
4. **No ordinary edge changes.** The polishing round adds, per module bead, the single-shelving projection, alone and
   composed with WK0, WK1 and D-003. The planted failing manifest is a science edge released with no shelved-input
   form.
5. **Freezes.** Writing a shelving record is allowed under any freeze (KILL-WEDGE-06's month-12 arm, KILL-VV-01).
   Without this, a red G-WEDGE-02 that waits on a module and a freeze on research work could deadlock.

```diff
@@ §56.7 item 5 (after the worker-branch sentence)
    is deferred or refused `FCHEM-WK-NOT-ADMITTED`, and no batch diagnostic appears among its receipt producers
    (R2 ruling).
+   **Shelving (R4 review).** An ADR-063 research module whose bead lies on an exit path (today BD-400, BD-403 and
+   BD-404) is shelved through that bead's **shelved form**: it closes on its §54.9 record (`MEASURED-MISS`, or
+   `UNMEASURED-KILLED` at the phase cut, E036) with design, harness, planted defects and kill record kept and its
+   refusal arms passing, and it is its own recorder. A record edge into it (a bead citing its gate) is satisfied by
+   that record. A science edge into it is satisfied only by the dependent's declared shelved-input form, the module's
+   kill fallback brought forward; a dependent without one is gated with it. The polishing round runs each module's
+   single-shelving projection alone and composed with the worker and D-003 branches. Writing a shelving record is
+   permitted under any freeze (KILL-WEDGE-06, KILL-VV-01).
 6. **Generated registers from one typed specification (ADR-117; R3X review, AR22).** The same rule appears in an
@@ 11686 (BD-400)
-e2e: the J-A-02 recharge journey logs per-population survival and the tail in JSON-lines |
+e2e: the J-A-02 recharge journey logs per-population survival and the tail in JSON-lines. **Shelved form** (ADR-063; §56.7 item 5): if G-RUNG-61's synthetic arms cannot pass by the M2 cut, the bead closes on its §54.9 record with the harness and planted defects kept and KILL-RUNG-61's fallback in force early: recharge claims measured per hold condition, `FCHEM-PROT-SUPERCOOL-UNMODELLED` for every unmeasured condition, and every scalar reduction refused (INV-RUNG-65) |
@@ 11687 (BD-169)
-the population kernel's recovered fraction (BD-400) reported beside the scalar crystal-fraction reduction, which is used only where G-RUNG-61 admits it; fresh receipt on every merge |
+the population kernel's recovered fraction (BD-400) reported beside the scalar crystal-fraction reduction, which is used only where G-RUNG-61 admits it; **shelved-input form**: under BD-400's shelved form the row cites the shelving record in place of the kernel output and runs KILL-RUNG-61's fallback; fresh receipt on every merge |
@@ 11695 (BD-403)
-e2e: J-B-05's cleaner-wipe segment logs surface state and extract mass in JSON-lines |
+e2e: J-B-05's cleaner-wipe segment logs surface state and extract mass in JSON-lines. **Shelved form** (ADR-063): closes on its §54.9 record with the surface slot measured-only (KILL-DUR-61's fallback; every virtual PROT-AGE-07 run refuses `FCHEM-PROT-NO-PHYSICS`) |
@@ 11696 (BD-404)
-e2e: the J-B-05 measurement plan lists PROT-AGE-60 with its erasure and marker arms, logged in JSON-lines |
+e2e: the J-B-05 measurement plan lists PROT-AGE-60 with its erasure and marker arms, logged in JSON-lines. **Shelved form** (ADR-063): closes on its §54.9 record with the `structural` slot measured-only and no response coupling (KILL-DUR-60's fallback); the flag, erase-and-retest and `FCHEM-DUR-STRUCTURAL-STATE-UNKNOWN` refusals still pass |
@@ 11697 (BD-172)
-with BD-403's surface state and BD-404's structural-state slot and PROT-AGE-60 plan rerunning their J-B-05 e2e checks inside the stage (§56.0 rule 3);
+with BD-403's surface state and BD-404's structural-state slot and PROT-AGE-60 plan rerunning their J-B-05 e2e checks inside the stage (§56.0 rule 3), or, under BD-403's or BD-404's shelved form, that slot measured-only with its refusals (KILL-DUR-61's or KILL-DUR-60's fallback);
@@ 11720 (BD-180)
-G-RUNG-61 (BD-400), G-ID-91 (BD-562)
+G-RUNG-61 (BD-400) or BD-400's §54.9 shelving record (§56.7 item 5), G-ID-91 (BD-562)
@@ 12917 (ADR-063)
-none is dropped and none takes critical-path budget before its gate |
+none is dropped and none takes critical-path budget before its gate; a module bead on an exit path carries a shelved form and each consuming bead a shelved-input form (§56.7 item 5; R4 review) |
```

---

### R4-cc_4-03 [Medium]: make the scoped D-003 manifest the default, and split the rows (check b)

**Which reading is right.** §54.0 rule 7 (10680–10693), G-VV-101 (10137) and BD-610 (11562) are right. Rule 7 says a
consequence "propagates only along evidence dependencies … never by phase adjacency". G-VV-101's planted test is:
"Remove only the PU-series dataset … PCM thermal and crystallization work still schedules". Its "On fail" is: "BD-123
records the unscoped freeze as a planning defect".

§56.5 (11607–11618) and the consolidation sentence that reconciles them keep "the freeze at its widest" as the default
and open rows only by exception. That inverts rule 7's default. The seeds are not evidence-dependent on the series by
the beads' own text:

| Seed | What its done-when reads (line) | Depends on the PU series? |
|---|---|---|
| BD-144 thermo-bridge | CG0-05/06/07 and CG2-07 against the dev oracle; CG2-80 benchmark (11648) | No |
| BD-145 rung-meso | G-RUNG-04 enthalpy closure, analytic contact, HS brackets, KK and passivity (11649) | No |
| BD-146 durability | Schema, three state variables, G-DUR-01 (11650) | No |
| BD-147 DUR adapters | G-DUR-02's synthetic arms, G-DUR-04 machinery (11651) | No |
| BD-148 `fchem-laws` | Worker adapters and the supercooling fixture (11653); the worker branch governs it, not D-003 | No |
| BD-153 kinetic MC | "ADR-016.3: kinetic MC waits for D-003" (11608) | Yes, by ruling |

BD-155 (K1) needs "crosslinked-PU orderings" (11665), and it is already in BD-153's closure.

The per-bead data dependencies are read from outline text. BD-610's query is authoritative **[U]** until the M2
polishing round expands the beads.

**Projection** (`python3 proj.py`, section "corrected closures", core = {BD-153}):

| Branch | Gated | Released edges | Added edges | Projection check |
|---|---|---|---|---|
| Scoped core alone | BD-153, BD-155, BD-171 | 4: BD-176 → BD-171, BD-177 → BD-171, BD-178 → BD-153, BD-180 → BD-155 | 0 | OK |
| Scoped core + WK0 | — | 8 | — | OK |
| Scoped core + WK1 | — | 7 | — | OK |

Under this manifest, BD-145, BD-148, BD-400, BD-169, BD-170, BD-165 and BD-302 all stay live.

Do not seed BD-352 (the swelling potential; GF-50 is synthetic, and the output is `SeedPrior`). Seeding it gates
BD-172 and orphans BD-504, BD-191, BD-354, BD-403 and BD-404 (`proj.py`, core = {BD-153, BD-352}).

**How the G-WEDGE-02 rows split** under the scoped default:

| Row | Under the scoped default |
|---|---|
| 3 (J-B-04) and 7 (K1) | Freeze forms |
| 1 (J-A-03 foam, MVC-1) | Runs on its own data |
| 2 (J-A-02 recharge, PCM DSC) | Runs on its own data |
| 6 (three state variables) | Runs on BD-146 |
| 4, 5, 8 | Unchanged |

**Where the wholesale freeze survives** (these contradict BD-123 at 11563 and §54.15 at 10999–11002):
- BD-143's done-when (11647). An implementer runs this text one bead after BD-123.
- §37.5 freeze row (6872).
- §34.2 (6271).
- BET-05 (573).
- §40.3 (7655).
- §44.5 (8752).
- §54.4 (10757, 10761). Row 10757 contradicts itself: it says "whose scoped evidence depends on the series" and then
  "those of thermo-bridge, rung-meso, durability, `fchem-laws` and rung-md slip".
- §54.10 (10850): "rows 1–3 on tooling only".
- §54.11 (10890–10894).
- ADR-016.12 (8671).

BET-05's falsifier needs both searches to fail; the D-003 trigger is the PU series alone (§34.2). That mismatch is
consistent once the freeze is scoped, so the BET-05 diff below states it.

**Rationale.** The scoped default is still fail-closed for every claim. Gated beads stay open and are never dropped. The
widest manifest stays available for any seed that BD-610 cannot yet resolve. Only schedule is recovered.

```diff
@@ 11616–11618 (§56.5)
-gated, R3X review). This is the freeze at its widest, with no slipped row holding its own eligible data; where
-BD-123's scoped record opens such a row (§54.0 rule 7, §54.10), BD-143's manifest gates only the closure that
-remains and reruns the projection check. Each released edge
+gated, R3X review). This is the freeze at its widest: an upper bound, used only for a seed whose evidence dependency
+BD-610 cannot yet resolve. The default is the scoped manifest (§54.0 rule 7): its seeds are the beads whose scoped
+evidence depends on the PU series, as BD-610 computes and BD-123 records. At the current bead text that is BD-153
+(ADR-016.3), whose closure gates BD-155 and BD-171 and releases BD-176 → BD-171, BD-177 → BD-171, BD-178 → BD-153
+and BD-180 → BD-155, with no added edge, alone or composed with either worker branch (R4 review). BD-143's manifest
+gates exactly that closure and reruns the projection check. Under the widest manifest each released edge
@@ 11647 (BD-143)
-`schedule.toml` opens the rows the branch allows, or marks thermo-bridge, rung-meso, durability and `fchem-laws` slipped;
+`schedule.toml` opens the rows the branch allows; under the freeze branch it marks slipped exactly the closure of BD-123's scoped seed set (BD-610), the §56.5 widest list being only an upper bound;
@@ 6872 (§37.5 freeze row)
-rows 1–3 exit on tooling only, their gated stages returning typed refusals through BD-177's CLI/MCP run (J-A-03 and J-B-04 `FCHEM-PROT-NO-ADMITTED-RUNG`, J-A-02 recharge `FCHEM-PROT-SUPERCOOL-UNMODELLED`), row 1's ranking unscored and KILL-WEDGE-12 moving with J-B-04 under the same re-dating ruling;
+each row follows BD-123's scoped record (§54.0 rule 7): row 3 (J-B-04, in BD-153's closure) exits on tooling only, its gated stage returning `FCHEM-PROT-NO-ADMITTED-RUNG` through BD-177's CLI/MCP run, with KILL-WEDGE-12 moving with J-B-04 under the same re-dating ruling; rows 1 and 2 run on their own data (MVC-1 foams; PCM DSC) and fall back to tooling only (J-A-03 `FCHEM-PROT-NO-ADMITTED-RUNG`, J-A-02 recharge `FCHEM-PROT-SUPERCOOL-UNMODELLED`, row 1's ranking unscored) only where that record gates them;
@@ 6872 (§37.5 freeze row, continued)
-no physics crate beyond the month-6 row is created.
+no physics crate whose scoped evidence depends on the series is created; row 6 runs on BD-146 unless BD-123's record gates `fchem-durability`.
@@ 6271 (§34.2)
-| No series; no lab | No new physics crate beyond the month-6 row.
+| No series; no lab | No new physics crate whose scoped evidence depends on the series (§54.0 rule 7; BD-123).
@@ 573 (BET-05)
-D-003 branch: no physics crate beyond the month-6 row; network outputs stay Prior. |
+D-003 branch (triggered by the PU series alone, §34.2): only work whose scoped evidence depends on the series is frozen (§54.0 rule 7); network outputs stay Prior. |
@@ 7655 (§40.3)
-| The last branch freezes physics crates beyond the month-6 row |
+| The last branch freezes the work whose scoped evidence depends on the series (§54.0 rule 7) |
@@ 8752 (§44.5)
-| The D-003 freeze leaves J-A and J-B without physics crates |
+| The D-003 freeze leaves the series-dependent J-B rows without physics crates |
@@ 10757 (§54.4)
-those of thermo-bridge, rung-meso, durability, `fchem-laws` and rung-md slip and are re-dated by owner ruling
+the rows BD-123's scoped record lists (at the current bead text, kinetic MC, K1 and J-B-04; §56.5) slip and are re-dated by owner ruling
@@ 10761 (§54.4)
-Under the D-003 freeze `fchem-process` is gated with the bridge and re-dated by the evidence-dependency rule (R3X review, AR19) |
+Under the D-003 freeze `fchem-process` follows BD-123's scoped record, opening on its own data condition (R3X review, AR19) |
@@ 10850 (§54.10)
-G-WEDGE-02 exits in its freeze form (rows 1–3 on tooling only, rows 4–8 as the §37.5 freeze row states)
+G-WEDGE-02 exits in its freeze form (rows gated by BD-123's scoped record on tooling only, the others on their own data, as the §37.5 freeze row states)
@@ 10890–10894 (§54.11)
-| `fchem-thermo-bridge` | Ladder | M2 | Month-3 data branch (D-003) | J-B kinetics cards | 2–5 | — |
-| `fchem-rung-meso` | Ladder | M2 | Month-3 data branch | J-A foam scaling | 6–12 | — |
-| `fchem-durability` | Patina | M2 | Month-3 data branch | J-B forecast | 5–10 | — |
+| `fchem-thermo-bridge` | Ladder | M2 | Month-3 data branch (D-003), scoped by BD-123 | J-B kinetics cards | 2–5 | — |
+| `fchem-rung-meso` | Ladder | M2 | Month-3 data branch, scoped by BD-123 | J-A foam scaling | 6–12 | — |
+| `fchem-durability` | Patina | M2 | Month-3 data branch, scoped by BD-123 | J-B forecast | 5–10 | — |
@@ 10893 (§54.11, `fchem-process`)
-under the D-003 freeze it is gated with the bridge, never dropped, and re-dated by the evidence-dependency rule (R3X review, AR19)
+under the D-003 freeze it follows BD-123's scoped record and is never dropped (R3X review, AR19)
@@ 10894 (§54.11)
-| `fchem-laws` (worker) | Airlock | M2 | Month-3 data branch | J-A cellular law | 4–10 | — |
+| `fchem-laws` (worker) | Airlock | M2 | Month-3 data branch, scoped by BD-123; the worker branch governs its use | J-A cellular law | 4–10 | — |
@@ 8671 (ADR-016.12)
-| thermo-bridge, rung-meso, durability, `fchem-laws`, rung-md slip and are re-dated by owner ruling;
+| the rows BD-123's scoped record lists slip and are re-dated by owner ruling;
```

---

### R4-cc_4-04 [Medium]: the data-only margin is utility, not validity (check c)

The MO places GR-3 in "§7". It is at §6.4, line 1045.

**Evidence.**
- GR-3 (1045) requires "a passed contrast record with both G-CLM-01 arms".
- G-CLM-01's ordinal arm (10029) is "sign accuracy ≥ 0.75 and ≥ 0.10 above the frozen data-only arm, one-sided 95%
  paired lower bound on the gain > 0". §25.8 (4419–4420) agrees.
- EP-15, as integrated:
  - GR-2 (1044) says the comparison with R∅ "is a mandatory `UtilityComparison` … not a validity condition".
  - §25.5 (4276–4280) says "every permission comes from the use's registered absolute or ranking risk contract".
  - §51.0 (10198–10201) says "a correctness kill never fires on a utility comparison alone".
- KILL-GYM-03 (10239) fires when "G-CLM-01 fails" and makes contrasts "advisory ordinal and cannot discard
  candidates", which is a correctness consequence. It therefore fires when only the margin is missed.

**Integration history.** This point was not rejected. I-EP2 left the margin "on purpose" as "the discard permission's
decision requirement", owned with GR-3 by I-EP1 (`R3X_I-EP2_INTEGRATION.md:164-166`). C-REG recorded it as "not
reconciled" (`CONSOLIDATION_C-REG_LOG.md:184`).

**New evidence against I-EP2's premise.** I-EP2 held that the arm "already carries an absolute risk contract (sign
accuracy ≥ 0.75)". It does not. The 0.75 is a point threshold, not a bound at an allocated level.

**Numbers** (`python3 c_margin.py`; n = 20 independent held-out pairs, errors of the two arms independent; correlated
errors change the values but not the dependence on the data-only arm):

| Case | Probability |
|---|---|
| Current ordinal arm passes, model true sign accuracy 0.90, data-only arm 0.55 | 0.686 |
| Same model, data-only arm 0.85 | 0.032 |
| Model at 0.95, data-only arm 0.55 | 0.855 |
| Model at 0.95, data-only arm 0.85 | 0.076 |
| Point threshold alone (acc ≥ 0.75) passes, true accuracy 0.60 | 0.126 |
| Point threshold alone passes, true accuracy 0.70 | 0.416 |

One-sided 95 % Clopper–Pearson lower bounds at n = 20: 15/20 → 0.544, 18/20 → 0.717, 19/20 → 0.784.

The same contrast-accurate model therefore earns a `ContrastGrant` or not depending on how good the comparator is.
EP-15's acceptance test forbids exactly this ("Two equally valid models retain equal validity status",
`R3X_deep_review_external.md:660`). Simply deleting the margin would loosen the rule.

**Fix.**
- The ordinal validity arm becomes an exact lower-bound contract, the same form as the magnitude arm, §10.5 and
  GR-2's ranking-risk contract.
- The margin and the paired lower bound on the gain move to the `UtilityComparison` printed beside the verdict.
  There they drive:
  - which arm a campaign uses by default to discard (portfolio allocation, §25.5 at 4294–4295);
  - the research and product value scorecard (§54.15).
- KILL-GYM-03 fires on the validity arms only.
- GR-3 drops its "GR-2 plus" ladder (R4-cc_4-07).

This does not make discard authority depend on beating an arbitrary comparator. A campaign still prefers the data-only
arm when that arm is as good, because that is allocation.

```diff
@@ 1045 (§6.4 GR-3; includes R4-cc_4-07)
-| GR-3 | GR-2 plus a measured in-family anchor (INV-CLM-13) under the same rung, protocol and edit class, and a passed contrast record with both G-CLM-01 arms, ordinal and magnitude (§25.8) |
+| GR-3 | GR-1 plus a measured in-family anchor (INV-CLM-13) under the same rung, protocol and edit class, and a passed contrast record with both G-CLM-01 validity arms, ordinal and magnitude (§25.8); the comparison with the frozen data-only arm is a mandatory `UtilityComparison` printed beside it, not a validity condition (§25.5; R3X review, EP-15) |
@@ 4419–4420 (§25.8)
-measured contrasts within a frozen edit class (R1 review). The **ordinal arm** uses §50.2's sign and discard criteria
-and a paired lower bound on improvement over the frozen data-only arm. The **magnitude arm** predeclares a tolerance δ
+measured contrasts within a frozen edit class (R1 review). The **ordinal arm** uses §50.2's sign and discard criteria
+as an exact lower-bound contract; its paired improvement over the frozen data-only arm is a `UtilityComparison`
+(§25.5), printed beside it and never a validity condition (EP-15). The **magnitude arm** predeclares a tolerance δ
@@ 10029 (§50.2 G-CLM-01)
-Ordinal arm: ≥ 20 held-out measured pairs in a declared edit class with a powered independent-block design: sign accuracy ≥ 0.75 and ≥ 0.10 above the frozen data-only arm, one-sided 95% paired lower bound on the gain > 0; any discard also needs Kendall τ ≥ 0.5 (§26.4).
+Ordinal arm (validity): ≥ 20 held-out measured pairs in a declared edit class with a powered independent-block design; the exact one-sided lower bound on sign accuracy at its allocated α reaches the registered p₀ (default 0.75; §10.5's test); any discard also needs Kendall τ ≥ 0.5 (§26.4). Utility, beside it and never a validity condition (§25.5; EP-15): the paired gain over the frozen data-only arm with its one-sided 95% lower bound against the registered 0.10 decision margin; a validity pass that misses the margin keeps its grants, reports "no decision gain over the data-only arm", and campaigns then default to the data-only arm for discards.
@@ 10239 (§51.1 KILL-GYM-03)
-| KILL-CONTRAST | G-CLM-01 fails at its terminal eligible look under §25.7's one-repair attempt policy (R2 review) |
+| KILL-CONTRAST | G-CLM-01's validity arms fail at its terminal eligible look under §25.7's one-repair attempt policy (R2 review); a missed data-only margin alone is a utility result (§51.0) |
@@ §54.15 (scorecard table, Research and product value row)
-| G-GYM-40, G-GYM-43…46, the discovery benchmark (G-GYM-45), extension reuse counts (§28A.3) |
+| G-GYM-40, G-GYM-43…46, the discovery benchmark (G-GYM-45), G-CLM-01's data-only `UtilityComparison`, extension reuse counts (§28A.3) |
```

---

### R4-cc_4-05 [Medium]: one canonical NL-05 and a fail-closed latent-state destination (check d)

**Evidence.**
- **The model-retention condition.** §7.4 (1300) makes a record measured-derived only "with its measurement model and
  uncertainty retained". §32.8 (5984) drops that condition. §32.7 item 4 (5944–5946) keeps it.
- **The scope of `data/chemdb`.** §32.8, §0.5 (216) and App. K (13246) say "measured or reference data only". But
  `data/chemdb/models/` holds `ConstitutiveFit` cards (§32.7 item 4 at 5949–5950; §36.8 at 6653), and G-DATA-97
  admits "the card to `data/chemdb/models/`" (6668).
- **Latent-state destination.**
  - §36.8 (6654) sends `LatentStateInference` outputs (ν_e from E′) to "`data/chemdb` with role bound, or
    `ledger/computed`".
  - §32.7 item 4's first clause admits a `Chemdb` record only when "every step on it is an acquisition, instrument
    correction or observable extraction". That excludes a latent-state step.
  - §7.4's list ("measured, measured-derived or reference") excludes "Inferred" origin.
  - G-DATA-02 (6015) and G-DATA-97 refuse such a step only when it is "offered as an observation". No gate settles a
    role-bound latent record placed in chemdb.
- **Gate lists.** §32.8 lists G-DATA-97; §7.4 does not.

C-REG called the two statements consistent (`CONSOLIDATION_C-REG_LOG.md:182-183`), but did not compare the
destinations; that comparison is the new evidence here.

**Rationale.** §36.8's destination is the one loosening. A latent-state inference stored beside measurements is the
laundering path NL-05 exists to close: a ν_e inferred from E′ that is later read as independent evidence for a ν_e
prediction. Sending it to `ledger/computed` with its role bound keeps it usable as `IndirectUnderModel` evidence (§34.7)
and keeps chemdb pure.

```diff
@@ 1300 (§7.4 NL-05)
-`data/chemdb` holds measured, measured-derived or reference data only; provenance resolving to a forward-prediction `RunReceipt` (any computed or virtual output) is refused.
+`data/chemdb` holds measured, measured-derived or reference data only, and `data/chemdb/models/` holds `ConstitutiveFit` cards only (canonical statement; §32.8 states its enforcement); provenance resolving to a forward-prediction `RunReceipt` (any computed or virtual output), a virtual specimen or a Shadow world is refused, and a latent-state inference is never placed in either collection (it goes to `ledger/computed` with its role bound, §36.8).
@@ 1300 (§7.4 NL-05, test column)
-| `fchem-packs lint` lineage walk | G-DATA-02 (A-9) |
+| `fchem-packs lint` lineage walk | G-DATA-02 (A-9); G-DATA-97 |
@@ 5984 (§32.8 NL-05)
-| NL-05 | `data/chemdb` holds measured or reference data only: every observation's provenance chain reaches a physical acquisition root through acquisition, correction and extraction steps only; a chain rooted in a `RunReceipt`, virtual specimen or Shadow world, or a forward prediction or latent-state inference offered as an observation, is refused. A fit or extraction receipt on the chain is not itself a refusal (§6.0 rule 5; §36.8; R3X review, D11) | `place(Chemdb)` role-and-root lint; G-DATA-02; G-DATA-97 |
+| NL-05 | Stated in §7.4. Enforcement: `place(Chemdb)` admits a chain only when it reaches an authenticated acquisition root through acquisition, correction and extraction steps, each keeping its measurement model and uncertainty; `place(ChemdbModels)` admits `ConstitutiveFit` cards only; a chain rooted in a `RunReceipt`, virtual specimen or Shadow world, or holding a latent-state inference or forward prediction, refuses `FCHEM-DATA-ROLE-DESTINATION`. A fit or extraction receipt on the chain is not itself a refusal (§6.0 rule 5; §32.7 item 4; §36.8; R3X review, D11) | `place(Chemdb)` role-and-root lint; G-DATA-02; G-DATA-97 |
@@ 6654 (§36.8 role table)
-| `data/chemdb` with role bound, or `ledger/computed` |
+| `ledger/computed` with role bound; never `data/chemdb` (§32.7 item 4; NL-05) |
@@ 216 (§0.5)
-`data/chemdb` is measured or reference only.
+`data/chemdb` is measured, measured-derived or reference only, with fitted cards under `data/chemdb/models/`.
@@ 13246 (App. K; regenerate per ADR-117)
-| NL-05 | data/chemdb holds measured or reference data only | §7.4 (also §32.8) |
+| NL-05 | data/chemdb holds measured, measured-derived or reference data only; fitted cards in data/chemdb/models | §7.4 (also §32.8) |
@@ 6668 (§36.8 G-DATA-97)
-a ν_e inference counted as an independent measurement |
+a ν_e inference counted as an independent measurement; a role-bound ν_e `LatentStateInference` record offered to `Chemdb` refuses `FCHEM-DATA-ROLE-DESTINATION` |
@@ 10012 (§50.1 G-DATA-97†)
-| Planted: a forward trace offered as an observation; a prediction relabelled `ObservableExtraction` | Block merge |
+| Planted: a forward trace offered as an observation; a prediction relabelled `ObservableExtraction`; a role-bound latent-state record offered to `Chemdb` | Block merge |
```

---

### R4-cc_4-06 [Medium]: BET-02's fallback in §2 predates ADR-112

**Evidence.**
- BET-02's falsifier (570) is "Round trips break the budget after batching; or the worker fails the R002 probe". Its
  fallback column applies "KILL-WK-03 (fail-closed …): while the worker is unadmitted, every continuum-backed claim or
  verdict refuses" to both arms.
- ADR-112, as written in §43.4 (KILL-WK-01, amended), says the opposite. A cost miss "is no longer a G-WK-01 miss"
  and "A correct, domain-valid result stays usable within its authority".
- §43.5 (8474–8480) and §51.2 (10281) map the budget arm to KILL-WK-01 and the R002 arm to KILL-WK-03.

A first implementer reads Part 0 and Part I first, so §2 is where this contradiction lands.

```diff
@@ 570 (§2 BET-02)
-| Months 2–6 (M1) | KILL-WK-03 (fail-closed, R2 ruling): while the worker is unadmitted,
+| Months 2–6 (M1) | Budget arm: KILL-WK-01, a performance status with cost disclosure and redesign; correct, domain-valid results keep their authority (ADR-112). R002 arm: KILL-WK-03 (fail-closed, R2 ruling): while the worker is unadmitted,
```

---

### R4-cc_4-07 [Low]: GR-3 should start from GR-1

"GR-2 plus" (1045) makes every `ContrastGrant` holder also hold a family-wide `RankGrant` record. That is an order
between kinds, which INV-CLM-70 and the glossary (11998, "no kind is above another") deny.

A model can predict local edits accurately from an anchor while lacking a family-wide ordering record. GR-3's own
evidence (the anchor and both validity arms) already covers that use. IR-3 (1057) limits the ordering it yields to the
anchor and the edited candidate.

The diff is included in R4-cc_4-04 (line 1045).

---

### R4-cc_4-08 [Low]: §54.3 mixes the form axis and the grant label

```diff
@@ 10746 (§54.3 May claim at exit)
-Network outputs Prior or SeedPrior beside R∅;
+Network outputs in `Prior` form, holding only `PriorUse` (`SeedPrior`), beside R∅;
```

---

### R4-cc_4-09 [Low]: §54.16 numbering and default scenario

```diff
@@ 11051 (§54.16)
-4. **Coverage of new beads.** The per-bead record covers every bead in the tables, the R3X beads (BD-300…BD-610)
+3. **Coverage of new beads.** The per-bead record covers every bead in the tables, the R3X beads (BD-300…BD-610)
@@ 11057 (§54.16)
-3. **Pulled forward.** High-information probes, witness qualification, data acquisition and solver feasibility are
+4. **Pulled forward.** High-information probes, witness qualification, data acquisition and solver feasibility are
@@ 11084 (§54.16)
-- *Default inputs.* Until OPEN-PORT-100 supplies the capacity inputs, the stress scenario governs.
+- *Default inputs.* Until OPEN-PORT-100 supplies the capacity inputs, the base scenario takes the stress scenario's inputs (fail-closed), so §54.0 rule 8's feasibility test runs on them.
```

---

### R4-cc_4-10 [Low]: §0.6.1 bookkeeping

```diff
@@ 300 (§0.6.1)
-`planning/reviews/snapshots/` (PLAN_R0, PLAN_R1, PLAN_R2); each integration log
+`planning/reviews/snapshots/` (PLAN_R0, PLAN_R1, PLAN_R2, PLAN_R3); each integration log
@@ 310 (§0.6.1 R3X row)
-about 14,480 after consolidation
+14,476 after consolidation (PLAN_R3)
```

---

## 4. Checked and sound

**DAG and IDs** (`python3 dag.py`; `python3 parse.py`):
- 257 beads (week 1: 17, M0: 72, M1: 94, M2: 74) and 657 distinct edges.
- No duplicate ids, unknown dependencies, duplicate dependencies or dependency listed later in the table. Kahn's
  algorithm visits 257 of 257.
- Sources are BD-001 and BD-013. The single sink is BD-180.
- On the ordinary graph, every bead reaches its own phase exit (allowing the documented week-1-to-BD-075 exception).
- No M2 bead is upstream of BD-075 or BD-142. Only BD-173, BD-174, BD-188 and BD-189 sit outside BD-143's
  descendants.
- Longest chains: BD-016 7, BD-075 27, BD-142 41, BD-180 50.

**Gate and kill registers.**
- §50.1–§50.3 hold 177 gate rows with no duplicates. The per-area counts equal the §50.0 table (SUB 18, WK 10, DATA 29,
  ID 13, CLM 16, RUNG 29, DUR 8, PROT 4, GYM 35, IO 1, VV-10x 4, WEDGE 7, PORT 3).
- §48 holds 74 unique CG gate rows. The total is 251, as stated (9921–9937).
- §51 holds 67 kill rows with no duplicates.

**Branch projections** (`python3 proj.py`). Each passes BD-003's rules: no live bead depends on a gated one, every
release is an existing edge, and every live bead reaches its exit.

| Branch | Gated | Released | Added |
|---|---|---|---|
| WK0 | 5 | 4 | 0 |
| WK1 | 3 | 3 | 0 |
| D-003 widest | 29 | 17 | 5 |
| D-003 + WK0 | 32 | 19 | 5 |
| D-003 + WK1 | 30 | 18 | 5 |

- §56.5's listed closure equals the computed one (`closure_stop`; 23 beads beside the six seeds). C-GRAPH's fixes for
  the BD-500 and BD-400 holes hold.

**Worker branches** (never built, and not admitted). The fail-closed wording is consistent across §43.4 (8442–8466),
KILL-WK-03 (10245), §54.10 (10852), §56.5 (11630–11637), BD-082 (11483), §43.5 (8474–8480) and §51.2 (10281). The
only exception is §2 BET-02 (R4-cc_4-06). §43.4 item 3 correctly keeps qualification runs out of the diagnostic class.

**The §6.0 contract has no loosening.**
- Rule 1 (909–911) and rule 2 (912–914) are intact.
- `Validated` stays deny-all (155, 213, 938, 955).
- GR-4 needs a claim-bound K-PROMO or K-OBS admission that resolves for the consuming query (1046).
- GR-8 grants only for the frozen pipeline's endpoint (1049).
- `check-chem-claims` rule 8 refuses `AbsoluteThreshold` on X-Est rows without a matching `EndpointValidation`
  (9863–9867).
- §14.4 (2624–2628) and §17.5's transfer row are consistent with GR-8 and INV-CLM-71.
- OPEN-VV-10 and §48.12 cap `permitted_uses` at {`SeedPrior`, `Rank`} until G-CLM-01 passes (9635, 10460).

**Numbers re-derived.**
- IR-2 (1056): z = 2.2414 for two intervals at 97.5 % each, disjointness at a separation of 2.287 K, and a reversal
  probability of 0.4449 at 0.1 K. All as stated.
- EP-15's G-RUNG-06 fixture (2400; `R3X_I-EP2_INTEGRATION.md:155-158`): n = 37 passing at ≥ 34 has size 0.045 at
  p₀ = 0.8 and power 0.888 at 0.95. A provider at 0.70 passes 0.0014 of the time. All as stated.

**Other checks.**
- **ER-V multiplicity typing.** OPEN-CLM-02 (1194) keeps FWER (Holm or Bonferroni) apart from e-BH FDR, and an FDR
  guarantee "never satisfies an FWER-required" target.
- **The C-REG ladder fixes.** G-RUNG-06's grant language (10031) and §12.5 items 2 and 2b (2357–2371) separate validity
  from utility correctly.
- **The BD-180 record edges** to BD-301, BD-307, BD-309 and BD-310 have closure semantics that admit a miss or an
  absent family, which is correct. Only the build beads of ADR-063 modules lack them (R4-cc_4-02).

## 5. Verification commands

```
cd /var/folders/vt/n2xyn_s51b97_j3yh2qbqcnc0000gn/T/r4cc4
python3 parse.py         # 257 beads, phase counts, malformed rows
python3 dag.py           # structure, exits, chains
python3 proj.py          # worker, D-003, scoped D-003 and shelving projections
python3 c_margin.py      # check (c) probabilities, CP bounds
python3 diffcheck.py     # every '-' and context line of this file's diffs occurs exactly once in the plan
cmp /Users/jemanuel/projects/franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md \
    /Users/jemanuel/projects/franken_chemistry/planning/reviews/snapshots/PLAN_R3.md
```

PASS R4 DONE planning/reviews/R4_cc_4.md
