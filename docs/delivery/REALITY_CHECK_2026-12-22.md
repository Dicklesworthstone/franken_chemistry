# Reality check, 23 December 2026

**A formulator can catch a bad weighing today. A formulator cannot yet use this system to choose a cooling
foam or qualify a coating against tack.** The most useful thing to finish next is one reproducible run of
the public examples, the required refusals and the M0 exit checks on the same source. Preserve the failed
physical forecasts. They tell us which inputs a new model would have to predict.

**One result changes what I would measure first.** In a [two-contact simulation](#does-a-first-use-win-survive-a-second-use),
a rival foam absorbed 0.46 kJ/m² more on the first use but 6.02 kJ/m² less after resting overnight.
Reducing the assumed supercooling from 4 K to 2 K preserved its lead. These are conditional estimates.
Test freezing and repeat uptake on the intended lot before trusting a first-contact ranking.

This update uses `c2fe160ab97b2c9269f9cd597e2097f9c2371da0` on `main` as the reference, including its tracker.
The [next commit](#what-changed-in-the-next-commit) changed the CLI inventory and one test result.
The shared checkout was changing. The website and driver runs below used the local files on 23 December UTC.
The receipt comparison used an export of the commit. The [bridge](BRIDGE_PLAN_2026-12-22.md) gives the work order,
tests and stopping rules. The [22 December review](#reality-check-2026-12-22) below describes an earlier revision.

**Where that leaves the project**

| Decision | Evidence to use |
|---|---|
| Use it today | Check a recipe, test a weighing for consistency or inspect a refusal. [The public and reviewed engines](#what-can-someone-use) agree on the example bounds. Their receipts differ. |
| Call M0 complete | **Blocked.** [One of nine exit rows](#why-m0-is-blocked) met. None of the six green claims has a complete set of matching receipts. [28 January is at risk](#is-the-january-m0-date-credible). |
| Claim the design system works | [Of 27 goals](#vision-checklist), 20 are partial, two await proof, four are absent and one has only an ID. [Of 11 user scenarios](#can-a-user-finish-the-eleven-scenarios), seven are partial, three absent and one unproven. These include later milestones. |
| Trust a structure-only forecast | [No prospective success demonstrated](#can-structure-predict-phase-behaviour). The useful thermal calculations take material inputs. None of the 42 sealed forecasts supplies an eligible sequential comparison. |
| Choose the next work | [Close the candidate evidence gap](BRIDGE_PLAN_2026-12-22.md#which-results-will-the-verifier-read) and [test the same foam twice](BRIDGE_PLAN_2026-12-22.md#decide-when-two-answers-apply-to-the-same-foam). For coatings, [report what the measured panel can establish](BRIDGE_PLAN_2026-12-22.md#give-the-coating-user-the-answer-the-traces-support). |

## What can someone use?

| Question | Result I could reproduce | Limit |
|---|---|---|
| Can the batch have been weighed as ordered? | **Working.** On the illustrative coating, water at 0.060 g is compatible. At 0.061 g every separate range still fits. The common scale would have to be at most 10/11, below the allowed 99/100. Both calls succeed. Inspect `command_match.status` and its conflict certificate. | This checks one shared calibration. It cannot certify the physical batch. |
| Can the arithmetic reject an unjustified answer? | **Working.** Propane balances 1, 5, 3, 4. Carbon plus oxygen to CO and CO₂ refuses because the ratios are ambiguous. The illustrative two-component recipe gives nominal index 105 and an achieved interval of about 100.25–110.08. | A recipe target is a command. The datasheet inputs and conversion conventions determine the range. |
| Can a result claim authority it has not earned? | **Working for this test.** K-VER accepted the recomputed water molar-mass enclosure. It refused all four altered submissions, including the same bounds with a model card attached. | This covers that definition on that table. No test here admits a physical prediction. The staged [passport](../../annex/fchem-cli/src/passport.rs) cannot hold an admission. |
| Can I run the examples from one installed product? | **Partial.** The [staged dispatcher](../../annex/fchem-cli/src/verbs.rs) has 30 verbs, including four comparisons, the melting screen, touch and recharge, scoring and journey replay. The [driver](../../planning/tools/fchem_e2e.py) enumerated them, 4 root examples, 12 annex examples and 6 first-session steps. Its 29 self-tests passed. | Three source imports from examples remain in [commands.rs](../../annex/fchem-cli/src/commands.rs). No main-workspace CLI, daemon, MCP adapter, installed release or end-to-end native run at this candidate was demonstrated. |

The two engines tested were the one linked by the [public home page](https://frankenchemistry.com/) on
23 December and the local reviewed module. The public asset was `engine-990a9c1a8c.wasm`. Their SHA-256 digests were
`70059fcbe5823a91d501a853611c121ab531722dee06472a4cbee611f02a6c1c` and
`08408c2e4f27c1cd12de016581cab570c3f1556c974e740164b303651df44371`, respectively. The latter matches the
[review](../../web/src/claim-review.json). Both ran without imports using the [Rust ABI](../../web/wasm/src/lib.rs).
A second fetch around 04:08 UTC returned the same public module, byte for byte.

Thirteen of fourteen JSON outputs matched byte for byte. The honest water result agreed on bounds, policy,
table and colour. Its receipt ID differed. Only the local result included both checker records and
`effective_passes = 2`. Only the local binary exported `fc_build_manifest` (215 files in 10 crates). This
comparison establishes an evidence difference. Whether the public build ran a second check remains unknown.
The [probe list](#reproduction) gives the inputs for all fourteen calls.

**Read the error as well as the exit status.** The [staged contract](../../annex/fchem-cli/CONTRACT.md#codes-that-are-not-in-the-catalogue-yet)
labels four [codes](../../annex/fchem-cli/src/envelope.rs) as proposals outside the 254 catalogue entries.
Malformed input and internal failures take exit 1. A pack rule with no registered code and a red journey
without its own refusal have proposed fallbacks. Keep the `proposed` field visible when saving a result.
The [catalogue test](../../annex/fchem-cli/tests/staged_cli.rs) compares declared and published codes.
It still needs a native run. Schema conformance alone does not exercise the decisions in a payload.

### What changed in the next commit?

**A useful new lookup and a failing test.** At `216f64a09aeee862e1fcac8e867ee627ff0e9107` the
[registry](../../annex/fchem-cli/src/verbs.rs) has 31 paths with distinct dispatch targets, matching
schemas and generated examples. Seventeen default to Estimated and fourteen to NoClaim. The new
[lookup](../../annex/fchem-cli/src/catalog.rs) checks permission to publish and recompiles the sealed
pack. It reports ranges by pack and property. Adding `--property thermal_conductivity` requests
individual entries. I matched its [example](../../annex/fchem-cli/tests/golden/catalog-query.example.json)
to the 15 rows read from the seal. They span 0.035–0.086 W/(m K) across **two methods**. This is a
literature search. It does not estimate conductivity for the user's foam.

The [output schema](../../annex/fchem-cli/schemas/catalog-query.schema.json) gives the property, sample,
method and citation context. It lacks a separate marker for the 28 model-dependent quantities identified
by [FW-50](FW-50/inspect_anchors.py). The five foam fractions derived from DSC and the pure PCM
reference share a property name. Only the former use the enthalpy-ratio model. Preserve that distinction
when importing a value into another calculation. See the [source exceptions](FW-50/ANOMALIES.md).

| Check on the exported source | What happened |
|---|---|
| `sh annex/fchem-cli/scripts/e2e.sh --check` | Passed. Four root examples, 16 annex examples including both lookups, six session steps and all 31 commands. The [comparison oracle](FW-51/compare_oracle.py) also passed its self-test. |
| Same driver with `--self-test` | **28 of 29 passed.** The [coverage assertion](../../planning/tools/test_fchem_e2e.py) still expects 12 annex examples, so it stops before testing omissions. Calling [coverage](../../planning/tools/fchem_e2e_cases.py) directly rejected each of 406 single omissions and a swap of the first two entries in each of 11 groups. |
| Can a wrong value survive a valid envelope? | **Yes, in this driver.** [`assess`](../../planning/tools/fchem_e2e.py) accepted both a change to 0.036 from 0.035 for PUF and an unchanged list of 15 with the total set to 14. The independent row check rejected both. The driver rejected a string total, another command and a false admission. |
| M0 inputs after the change | Still 9/29 standalone and 7/24 claim-specific matches, 0/6 complete batteries. With the **revised local** composite checker the diagnostic draft returned exit 3, 85 reasons, 12 green gates and the same one of nine rows. The additional blocker is the previously overstated round trip. |

To reproduce the reply test, use the FW-51 `annex_screen_melting` envelope fixture as in
`test_attempts_reconcile_before_the_repeat_mask`. Substitute the generated catalogue example, its
command and replay arguments, `NoClaim`, no declared authority and the annex provenance. Pass the
registered common and verb schemas and a success exit to `assess`. Vary only one field per trial.
Compare the multiset of pack, property, sample, method, place and value and the row total to the
filtered FW-50 reader output. The unchanged reply passed both checks. This tests the Python driver.
The [native tests](../../annex/fchem-cli/tests/catalog.rs) separately compare all values with article
records and exercise seal and rights failures. I could not run that binary here.

## What a green journey means

The [runner](../../crates/fchem-vv/src/journey/runner.rs) judges required stages for the selected phase and
profile. Reading only `verdict.colour` loses the distinction between evaluation, correct refusal and absence.

| Receipt in [the ledger](../../ledger/journeys) | Evaluated | Refused | Absent | What it settles |
|---|---:|---:|---:|---|
| J-A-01 known answer, `e9bd4caca70f` | 3 | 0 | 7 | Synthetic identity, recipe and latent inventory. No worker call, contact, sustained absorption, baselines, decision or passport. |
| J-A-01 real anchor, `e9bd4caca70f` | 0 | 3 | 7 | All three return `FCHEM-DATA-RIGHTS-PURPOSE`. The specified matrix is outside the seal and lacks a usable rights basis. This green run exercised zero material calculations. |
| J-B-01, `a903b22c5c2c` | 2 | 0 | 4 | Identity and stoichiometry. No network, plateau eligibility, verdict or passport. |
| J-B-02, `a903b22c5c2c` | 2 | 1 | 2 | Parses the request, refuses `FCHEM-DUR-SERVICE-LIFE` and supplies a measurement plan. No DUR0 result or passport. |

The [pack reader](FW-50/inspect_anchors.py) found four sealed literature packs. The 344 rows split
87 + 75 + 77 + 105. Of these, 209 have no reported uncertainty and 28 are explicitly model-dependent.
Those counts can overlap. The unmarked rows have no presumption of independence. The packs cite papers,
and the reader returned no grants. The missing matrix is `fchem-matrix-fsri-memory-foam-pad-2022`.
Its synthetic PCM companion and the licence-pending octadecane card are separate obstacles.

### What can a coating formulator learn today?

**One coupon exceeded the limit when wet and cleared it on drying.** That statement concerns an
authored example with two coupons. It illustrates why “did it happen?”, “did it last?” and “is it
still there?” need separate answers. Nothing in that example predicts years of use.

I checked the [withdrawal](../../annex/fchem-durability/examples/inputs/withdrawal.tack) and
[panel](../../annex/fchem-durability/examples/inputs/tack-panel/panel.exposure) by independent exact
arithmetic against the [test expectations](../../annex/fchem-durability/tests/probe_tack.rs).
The [Rust reduction](../../annex/fchem-durability/src/tack.rs) and
[panel evaluation](../../annex/fchem-durability/src/tack_panel.rs) have example front ends.
I found no direct invocation for these two operations in the 30 staged verbs. I could not rerun
the native examples at this revision.

* The synthetic withdrawal has samples at 0, 2 and 5 mm with forces −2, 2 and −1 N over 100 mm².
  Split each line at zero and integrate only the positive part using its midpoint. Tension runs
  from 1 to 4 mm. The peak stress is 20,000 Pa and work per original area is 30 J/m². Evaluating
  the 16 corners of the test's offset, force gain, travel gain and area box gives
  `[243/22, 275/4]` J/m². This is calibration support under linear interpolation.
* The two-coupon fixture uses different traces, a shared gain from 1 through 2 and a strict
  **above 20 J/m²** test. A gives 30–60 when wet and 10–20 when dry. B gives 20–40 wet and has
  no dry reading. Equality is clear. Retain both coupons in every denominator.

| B at the wet inspection | B at the dry inspection | Ever over, out of two | Over at the end | Over at both inspections 10 s apart |
|---|---|---:|---:|---:|
| Clear | Clear | 1 | 0 | 0 |
| Clear | Over | 2 | 1 | 0 |
| Over | Clear | 2 | 0 | 0 |
| Over | Over | 2 | 1 | 1 |

B's dry status settles the terminal count. For the other two questions a dry result alone does
not always suffice. Resolving whether the common gain equals 1 or exceeds it settles the wet
classification in this control. If the two observations cannot distinguish the possibilities, show
the surviving rows. The three interval summaries alone would also allow impossible triples such as
`(1, 0, 1)`. An inspection cannot detect every excursion between visits.

The [separate example law](../../annex/fchem-durability/examples/inputs/tack-crossing.exposure)
assumes a population, a 40 J/m² threshold and probabilities for four paths. It yields 0.19, 0.10
and 0.01 in the three columns. Knowing only its two 0.10 marginals would instead give [0.10,0.20],
0.10 and [0,0.10]. The probability of both failures can range from zero to 0.10. Subtract it from
0.20 to obtain the first column. These are assumptions about paths, never rates estimated from A
and B. The calculation used exposed controls, recorded before recomputation in
`mem_01MAGF0W3PEQ5BRXXZZH7E397Z`.

## Why M0 is blocked

The [exit draft](BD-075/exit_record.py) for `c2fe160a` returned exit 3 with 84 reasons. These include
repeated consequences of missing evidence. Only **one of nine** §37.5 rows was met, row 9 on the owner
packet and source searches. The search result does not imply that any author has sent data.

| §37.5 rows | Missing at this candidate | Evidence and next check |
|---|---|---|
| 1, 2, 8 | Certified merge run covering the pin, firewall and dependency-closed schedule | The recorded merge at `6faa81507f79` has 14 passes. The unversioned file has 14 failures and 48 unavailable stages. Neither qualifies this tree. Run the whole [lane](CI.md) and its failing controls. |
| 3, 6 | Named pack round trip and authority tests | Bind the complete test outcomes to this revision, including the honest and planted cases. An old test name in a closure is insufficient. |
| 4 | Current parse report | The [historical check](G-WEDGE-00-row4.parse.toml) at `2615b8d7` plus uncommitted changes parsed 7,237 of 7,367 and refused 130 with codes. Repeat on the pin, retaining the denominator and the missed target. |
| 5 | Incremental test build time | The [five-run record](BD-069/build_time_record.json) reports 41.686 s at `6d029021` against 60 s. Time the specified edit set again. Queue wait and a web test are different measurements. |
| 7 | Both coating journeys on that merge | Replay the stoichiometry and refusal through the real harness with the current inputs and full resource charges. |

**Three counts answer three different questions.**

1. **9/29** standalone M0 verification receipts matched all five input digests in the commit. The extra
   round-trip receipt matched too. Of 34 declarations, four had no standalone receipt. The shared checkout
   matched 0/30 in the same audit, including changes under ignored build output. The [freeze checker](FW-74/freeze_check.py)
   diagnoses drift. A match alone cannot pass a gate.
2. **7/24** claim-specific receipts still matched across the six rows stored as green in
   [fchem-claims.json](../../fchem-claims.json). Seventeen differed in the dependency digest. Every row needs
   the stale `G-VV-CG5-01`. Thus **0/6** had a complete matching battery. Five declare enclosures and the
   structure row declares an estimate. The other twelve rows are ungated.
3. The draft lists **13 green gates** across several families. One is overstated. It marks `G-RUNG-01`
   met from the round trip while its own `G-VV-CG0-04` line is stale after a change to
   `crates/fchem-specimen/tests/mutation_kills.rs`. The [Rust evaluator](../../xtask/src/check_gates/mod.rs)
   requires **all five** components and the round trip. The [draft](BD-075/exit_record.py) copies the
   top-level receipt. Reconcile them before using a partial count to decide what to rerun.

The first failure is missing evidence at one revision. It says little about whether every affected kernel
changed. Four paths accounted for the observed standalone drift. Rebuild on one controlled candidate and
record the real dependency sets before narrowing a declaration. An ignored local artifact cannot be allowed
to turn a shared build into evidence for another source tree.

### Can the refresh reach the verifier?

**The command in the old plan cannot do it.** In the reference tree,
[`activate_gates.py run`](records/activate_gates.py) accepts `--gate` and requires `--out`.
[`xtask check-gates`](../../xtask/src/check_gates/mod.rs) has no `--gate` option.
Its [store resolver](../../xtask/src/check_chem_claims/receipts.rs) looks up `ledger:b3:…` in a
content-addressed directory. All 30 top-level references in the candidate use `receipt:` paths in the
source tree. Handing it a directory full of new activations leaves those references unchanged. The
old work order performed the check **before** recording the new results.

The bundle has another subtlety. The gate verifier reads the nested `round_trip` and can reject a
malformed component list or explicit failure. The draft reads the outer `last_run`. They happen to
agree on the round trip here. They need independent disagreement tests even when the six input
dispositions are right. An exact revision tag alone does not establish that a stored body was read.

The [bridge](BRIDGE_PLAN_2026-12-22.md#which-results-will-the-verifier-read) specifies the missing handoff.
Preserve the full 29-gate requirement and the separate composite. The six row batteries also name
`G-DATA-15` and `G-ID-92`, giving **32 distinct gate jobs** for a complete refresh at this revision.
The two remaining declarations are `G-VV-CG0-05` and `G-VV-CG2-01`. Neither is in this union.
They do not become M0 obligations merely by having an input declaration.

**A fast way to expose a broken handoff.** I called the in-memory `row_receipts` writer on all 1,024
subsets of the ten IDs used by those six rows. The simulated successful arms supplied the cited test
names for the right subject. In 764 subsets the writer emitted no new claim row. Supplying only the six
IDs with stale row digests produced just the atomic-weight row. The other five rows also require results
whose digests still match. All ten IDs together produced the expected 24 row-specific records. Withhold
the tests cited under CG5-01 and the count drops to zero. This measures which inputs the writer needs.
No gate ran in this test.

### Do the tests still cover today's gates?

**One newly registered exact gate lacks the earlier false-alarm check.** The [FW-60 log](FW-60/log.jsonl)
covered all 46 exact top-level definitions at `b021e73`. At `c2fe160a` and `216f64a0` the
[registry](../../crates/fchem-vv/fchem-gate-tolerances.toml) has 47. I compared names, taking the
top-level `semantics` field in the parsed TOML. Of 53 passing `FW-60.02/*/null-variants` rows, 52
report zero false alarms for those original 46 exact gates. The other row covers the numerical
`cg1-02`. The log retains seven failed rows from two earlier attempts. These counts say nothing
about independent coverage of the eleven named exact arms.

The missing ID is `G-DATA-15`, added in `af0dc95a`. Its [worked examples](../../crates/fchem-formulation/tests/g_data_15.rs)
check both recipes and three deliberately bad inputs. The [variant test](../../crates/fchem-formulation/tests/null_variants.rs)
exercises other gates. FW-60.07–08 require the same exact recipe answers under valid changes in
presentation. This gap in calibration is separate from the missing claim receipts.

**What the mutation evidence can support.** Five logged mutation records for four completed crate
scopes reconcile with the [audit](../rigor/MUTATION_AUDIT.md). Of 2,188 mutations, 432 could not
run. After hardening the tests caught 1,680, 47 timed out and 29 surviving changes were reported
equivalent. The report counts timeouts as detected and explains the loops involved. I did not rerun
these mutations or independently prove equivalence.

For a sensitivity check, exclude the reported equivalents and count every timeout as unresolved.
Before hardening, the elements scope then has 153 of 698 unresolved (21.9%) and formula has 75 of
349 (21.5%). With the original timeout treatment those ratios are 116/698 and 65/349, both under
20%. After hardening, even the conservative shares are 37/698 and 10/349, both under 6%. The
admission and specimen scopes have zero recorded timeouts. The formulation and claim scopes were
unfinished in this snapshot. These are crate-level diagnostics. KILL-VV-04 requires an independent
review of the specified CG0 scope and family dispositions at the scheduled checkpoint.

## Can structure predict phase behaviour?

**No successful prospective demonstration yet.** This is the owner's long-range question. The
[charter](FW-73/CHARTER.md) keeps it outside the delivery plan pending an owner decision. Three experiments
that sound similar have very different inputs and tests.

1. **Structure and physical assumptions only.** The [frozen gas calculation](BD-554/origin/PROTOCOL.md)
   uses a rigid dimer electronic calculation and an approximate fluid free energy. The screen required
   absolute errors at most 15%, 35% and 15% for critical temperature, critical pressure and normal boiling
   temperature, with all three present. Nitrogen missed all three (+35.5%, +48.8%, +40.9%). Hydrogen
   met two (−13.3%, −5.2%) and lacked an eligible boiling reference. Neither passed. The
   [later pressure comparison](BD-554/origin/README.md#can-pressure-determine-the-coexistence-temperature)
   reached 0.27% agreement against **simulations of the finite model** at two pressures. That checks
   internal prediction. It leaves the experimental misses intact.
2. **Measured neighbours.** The [melting comparison](FW-73/NEIGHBOUR.md) uses temperatures of other chains.
   The exposed polar panel had 18/20 within 3 K, with C6 and C22 misses. The record supports an independent
   replay of the 11/11 Bradley alkane comparison. The WebBook panel shares those targets and predictions.
   Its outcomes and the ThermoML references were unavailable for the independent check. I reproduced
   59 excluded structure identities (177 graph reads), 26 past-error records and the synthetic parity
   table (586 explicit and 354 library cases). These checks cannot establish coverage on new molecules.
3. **Decision with assumed material properties.** I ran the [slab calculator](FW-73/decision.py) against
   the [refined table](FW-77/touch_grid.json). It assumes a material and a duty. Its numerical allowance
   omits error against a physical foam. All five results below are **Estimated**, with no admission or grant.

| Contact for 30 minutes, rival versus reference | Error in melting point | Error in fusion heat | Difference in absorbed heat, kJ/m² | Decision inside this model |
|---|---:|---:|---:|---|
| 26.19 °C, 113.4 J/g | ±0.20 K | 0 | +0.081093 to +0.839721 | Rival leads |
| Same | 0 | ±2 J/g | +0.144258 to +0.774736 | Rival leads |
| Same | ±0.20 K | ±2 J/g | −0.136805 to +1.060156 | Unresolved |
| 23.50 °C, 88 J/g | ±0.10 K | ±1 J/g | +0.225298 to +0.918899 | Rival leads on the refined table |

For the fifth case, overnight recharge at 27.10 °C, 100 J/g and 4 ±0.10 K supercooling gives 86.997% to
95.158%. The nominal result meets 90%. The interval crosses it. The older grid even reversed the winner in
the fourth case ([correction](FW-73/ACCURACY.md)). A user who copies the central melting estimate into a
new command can lose the reference assumptions, model discrepancy, phase identity and units. A reference
perturbation interval supplies no model error bound. Preserve these distinctions across the two verbs.

### Can the same material do both jobs?

**In one test case, each job is possible and their combination is impossible within the table.**
I used the [exposed grid](FW-77/touch_grid.json) under its [fixed scenario](FW-73/scenario.toml).
The two jobs are an advantage over the reference in heat absorbed in 1,800 s and recovery above
90% after eight hours from a fully melted start. The latter is an illustrative threshold. The rival has
113.4 J/g of core, 4 K supercooling and an uncertain melting point from 26 to 27.50 °C. The reference
for contact is fixed at 25.69 °C and 103.4 J/g.

| Allowed melting points | Model result with the published numerical allowances |
|---|---|
| At 26 °C | Contact leads by at least 0.6336 kJ/m². The recharge fraction stays below 50%. |
| At 27.50 °C | Recharge exceeds 99%. Contact falls short by at least 1.35 kJ/m². |
| 26 through 26.75 °C | Even the highest recharge falls short by more than 12.18 percentage points. |
| 26.75 through 27.50 °C | Even the highest contact margin falls short by more than 0.245 kJ/m². |

The last two intervals cover the entire range. Each excludes one required outcome even in its most
favorable case. A separate positive control at 26.19 °C, 113.4 J/g and **2 K** supercooling clears
both tests. All of this concerns the interpolant with the stated widening. The physical model error
is unknown. These examples cannot qualify a material or rule out a family.

**The two jobs also start from different states.** At 22 °C the rival in that range starts on the
solid branch. A 25 mm slab at 118.2 kg/m³ has 2.955 kg/m² of foam. Raising it to a uniform 34 °C
requires 57.4452 kJ/m² of sensible heat at 1,620 J/(kg K), plus 33.5097 kJ/m² for melting at 10%
loading. The recharge trial starts there. In 30 minutes, the insulated contact calculation takes in
at most 60.6229224 kJ/m² including the single-surface allowance. The gap to 90.9549 kJ/m² is over
30.33 kJ/m². Treating the two calculations as consecutive stages would silently add that heat or more.

### Does a first-use win survive a second use?

**The ranking reversed in one of the two hypothetical rivals.** The [slab](BD-554/slab.py)
already supports transfer of the temperature, energy and phase inventory in every cell. I used that
path to run two identical contacts with an eight-hour rest between them. I kept the fixed-temperature
boundary from FW-73, the same 22 °C initial preparation and an insulated rear. I varied only the
assumed supercooling of the rival. The data are **Estimated**. There is no measurement, admission
or grant for this comparison.

| Assumed foam parameters | First contact, kJ/m² | Released during rest as % of inventory at unloading | Released as % of full capacity | Repeat contact, kJ/m² |
|---|---:|---:|---:|---:|
| Reference, 25.69 °C, 103.4 J/g, 2 K | 59.880 | 100.0 | 89.5 | 59.880 |
| Rival, 26.19 °C, 113.4 J/g, 2 K | 60.339 | 100.0 | 83.1 | 60.339 |
| Same rival with 4 K | 60.339 | 48.0 | 39.9 | 53.857 |

At 200 cells the first-use advantage of 0.459 kJ/m² became a second-use deficit of 6.023 kJ/m²
for the 4 K case. At 100 cells the differences were +0.458 and −6.024 kJ/m². The 2 K case stayed
ahead on both grids. Refining in space and time preserved the signs. It does not establish the error
against a physical sample. Even **100% returned** in the middle row means only the part that melted
in the first place. The full-capacity denominator answers a different question.

The [pre-test record](#how-to-repeat-the-two-contact-check) fixed the signs, both rival settings,
reference shift, energy checks and two resolutions after the separate table results were known.
This is an exposed engineering challenge. The sharp experimental question is whether the **same lot**
recovers enough usable heat on the next contact. Compare the temperature and heat traces through loading,
the hold at the actual return temperature and the next loading. Retain partial melting, supercooling,
the isothermal induction-time distribution and compression. A slow cooling scan alone cannot answer it.
The existing [finite-probe examples](BD-554/README.md#finite-contact-rest-and-reuse) have another boundary
condition. The staged command currently interpolates single-duty tables.

### Can incoming measurements settle the question?

The [notebook history checker](../../planning/tools/check_freezes.py) passed its integrity checks. Across
54 trials on 23 pages, all 54 freezes were asserted and all scopes reconstructed. Forty-two lacked strict
precedence, eleven had only a digest and one was ordered against a summary. **Zero** were ordered against
outcomes by that test. This is a limit on what the history proves. It is no evidence of misconduct.

The [author-data inventory](FW-78/INVENTORY.md) covers 25 quantities in three source groups. The
[seal](FW-78/SEAL.toml) verifies 42 unaltered bodies, all marked pre-access and unwitnessed. All three
[requests](../../data/chemreg/leads/requests.toml) were queued. The seal records a basis of `024a3dd6` and
a local time of 10:32:33 UTC on 22 December. The first commit containing the seal and bodies was
`4bb4c7be` at 11:53:46 UTC. These are different events. Neither independently witnesses first access.
No returned observations were demonstrated. Keep the unwitnessed label on any future score.

| Denominator | What it counts |
|---|---|
| 10 | Quantities with no forecast in this inventory |
| 3 | Only two baselines each, for Serrano density and compressive stress and Vevere compressive stress |
| 12 | Model plus two baselines each. Ten target direct endpoints. Palle crosslink density and Serrano effective conductivity are conditional reductions. |
| 42 | 12 models, 15 lookup baselines and 15 additive baselines. The 27 intervals register Winkler loss. The 15 quantile grids register weighted interval loss. |
| 1 per quantity | Distinct declared dependence groups for each model comparison. Extra scans, specimens within the source, split replies and extra arms cannot supply additional independent groups by themselves. |

The [scorer](../../annex/fchem-cli/src/score.rs) reports separately registered scores. Its common 90%
comparison is explicitly descriptive. The caller supplies group labels and arrival time. Only 12 of 24
model-versus-baseline pairs share a registered scoring rule. None registered the planned sequential
comparison. Even a perfect first comparison gives an e-value of **1** under the pinned method.
Even with perfect follow-ups a single comparison at 5% needs at least nine eligible groups. The
[reachability calculation](BRIDGE_PLAN_2026-12-22.md#what-can-the-sealed-comparisons-establish)
shows why no amount of replay of these three leads can establish the proposed win. Useful outcomes still
include a disclosed discrepancy, a tighter input range, or a named missing measurement.

## What would count as delivering the vision?

The [README](../../README.md#status) marks where the runnable examples end and the future work begins.
I used [§4.1 and §5](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md#4-goals-non-goals-and-anti-goals)
for the complete promises, the [typed registers](../../plan/spec) for their tests, and the
[actual crate schedule](../../registries/schedule.toml) for when work may start. The owner added the independent
molar-mass checker on 15 December. That explains 13 crates plus `xtask` against 12 in the original M0 table.

**Engineering integrity** has live demonstrations and incomplete release evidence. **Scientific capability** stops
at specific arithmetic, conditional estimates and refusals. **Product and research value** has no measured
improvement in selected materials, cost of assays or regret on independent designs. The first coupled decision
in §54.15 needs a frozen comparison against the separate models on real candidates. A successful build cannot
answer that question.

### Vision checklist

Each row tests the **whole** promise. Partial means a real part exists. Unproven means the implementation
has yet to clear the stated test. Absent means I found no implementation of that operation in the product.
“ID only” identifies a placeholder. Later milestones are scheduled scope, and their absence today is expected.
Paths below are relative to [crates](../../crates), [annex](../../annex) or [xtask](../../xtask).
The last column points to the work that can supply the missing evidence. A test file named here is source
evidence unless the [run list](#reproduction) also reports its execution.

| Goal | Status | Present evidence and decisive missing check | Accountable work |
|---|---|---|---|
| GOAL-01 | Partial | `fchem-claim/src/{claim,slot,permission}` separates declaration, form and operation. Check every producer and refusal through the live boundary, including loss of authority on composition. | BD-047, BD-059, BD-075.13, BD-450 |
| GOAL-02 | Partial | [K-VER](../../crates/fchem-admit/src/verifier/mod.rs) recomputes enclosures. [K-OBS and K-PROMO](../../crates/fchem-admit/src/verifier/evidence.rs) end in deliberate denial. Require precommitted acquisition, independent raw evidence, time witness and rejection of grant reuse across endpoints. | BD-050, BD-151, BD-455, BD-459 |
| GOAL-03 | Partial | Formula, graph, polymer, recipe, `fchem-registry/src/estimand` and `fchem-specimen/src/{history,checkpoint.rs}` exist. Replay ordered exposure and method changes from the command to the final record. Resolve ambiguous molecular weight distributions. | BD-032–045, BD-551–556, BD-562 |
| GOAL-04 | Partial | Annex network recursion, gel, plateau, conductivity and PCM inventory have consumers. W7 sits in a probe. Show cost and held-out benefit over cheaper nulls for each use of each slot. Keep W4–W6 refused. | BD-114, BD-116–120, BD-174–175 |
| GOAL-05 | Partial | [Tier B](../../probes/r002-tierb) and [thermochemistry](../../probes/r003-thermochem) are probes. No shipping worker, client or bridge. Exercise real batching, cost, cancellation, replay and law parity before promotion. | BD-076–082, BD-144, BD-148, BD-173 |
| GOAL-06 | Partial | DSC heat inputs and [probe-tack trace reduction](../../annex/fchem-durability/src/tack.rs) exist. Need executable protocol cards, all seven kernels, known answers and range refusals. | BD-085–089, BD-135, BD-152, BD-185 |
| GOAL-07 | Partial | `fchem-vv/src/{harness,journey,planted}` and forecast fixtures precede the gym. No joined Study IR, arena or campaign with mandatory nulls, foils, seal, detector and independent confirmation. | BD-090–106, BD-154, BD-156–160 |
| GOAL-08 | Partial | [Routes](../../crates/fchem-formulation/src/route.rs) record commands without setting achieved properties. A catalogue-constrained search must close mass balance, process and state on the same candidate. | BD-099, BD-161, BD-302, FW-21 |
| GOAL-09 | Partial | `fchem-formulation/tests/dsc_trace.rs` and `fchem-claim/src/identified.rs` address parts. Need raw DMA/DSC through fits, rejection of invalid superposition and a card with its usable band. | BD-128, BD-163, BD-165 |
| GOAL-10 | Partial | [Emitter](../../crates/fchem-packs/src/emit/mod.rs), sealed packs and provenance exist. Show a lab return through duplicate detection, uncertainty, rights, identical output at two destinations and an independent read. | BD-121–122, BD-125–127, BD-166–167 |
| GOAL-11 | Partial | `mr47_refusal.rs`, migrant ledgers, tack reductions and `score.rs` support narrow operations. No scored DUR0–DUR4 chain on a registered cohort. Preserve refusal of model-based lifetime. | BD-146–147, BD-172, BD-504, FW-12–14 |
| GOAL-12 | Unproven | `fchem-packs/src/{licence,rights,quarantine.rs}` and `xtask/src/check_corpus_licenses` enforce purpose. A real refusal worked. Still need a current merge with positive and leak controls across all tiers and derivative destinations. | BD-052–054, BD-550, BD-556–557, BD-027 |
| GOAL-13 | Partial | Registry, verification drivers and planted cases exist. Require both directions of liveness and current row-specific batteries at each phase. | BD-058–063, BD-075.13–14, BD-136, BD-178 |
| GOAL-14 | Partial | `fchem-runtime/src/{envelope,lineage.rs,host.rs}` accounts for work. [Staged bounded](../../annex/fchem-cli/src/lib.rs) checks lateness after return. Prove the child watchdog, qualified OS boundary and replay by scope. | BD-029–030, BD-062, BD-183, BD-602–603, BD-606–607 |
| GOAL-15 | Partial | The 30 staged verbs at the reference include passports, schemas, `journey run` and `explain`. One installed CLI, daemon, ledger replay, MCP and snapshot-only visual workbench remain. | FW-76–77, BD-100, BD-107–112, BD-168, FW-25 |
| GOAL-16 | Partial | [Three journeys](../../data/journeys) demonstrate execution and abstention. Need full protocols, later stages and a third family added through data alone or a qualified generic extension. | BD-064–068, BD-096, BD-129–132, BD-169–172, BD-184 |
| GOAL-17 | Unproven | Both Rust locks resolve one asupersync at `9c64d5d8` and FrankenSim at `dca8bbb8`. The Wasm lock resolves no runtime. Constructor uses traced to `fchem-runtime`. Requalify stack, ownership and dependency closure on the candidate and later across the independent workspaces. | BD-027, BD-603, BD-605, BD-078, BD-168 |
| GOAL-40 | Partial | The route ledger and R003 cure probe stop short of an integrated process predictor. Test conversion, energy, gas, cells, solvent and surviving capsules on held-out route clusters and transfer the state to the product model. | BD-302–307, FW-19, G-RUNG-40 and -140 |
| GOAL-41 | ID only | [CandidateDesign](../../crates/fchem-formulation/src/design.rs) builds with `architecture: None`. Compare layered, graded and oriented alternatives at equal inventory and cost with measured interface resistance. | BD-308, FW-20, G-RUNG-42 |
| GOAL-42 | Absent | A source budget graph and coupled heat solver do not implement joint inference over formulation, process, discrepancy and measurement. Compare that graph with per-property models. | BD-309, FW-21, G-GYM-43 |
| GOAL-43 | Partial | Weighing conflicts and `farkas_kver.rs` concern restricted sets. Need sound family-level feasible and impossible cases with scoped restoring changes and a separate proof of any minimum. | FW-21.09–10, G-GYM-41 |
| GOAL-44 | Absent | A balanced reaction supplies no precedent, precursor chain or sourcing decision. Test both a complete exploration route and denial of an incomplete lab sheet. | FW-24.08–09, G-ID-40 |
| GOAL-45 | Partial | `identified.rs`, `evidence_bridge/oed_eig.rs` and `submodular_eig.rs` cover sets, selection and identical mechanisms. Need a sealed recovery challenge against single-model selection and the gap ladder. | BD-163, FW-53, FW-21.11–12, G-GYM-42 |
| GOAL-46 | Absent | Tack force and heat flow cannot predict human perception here. Require a blinded panel and successful transfer within its named population and protocol. | FW-25.04–05, G-CLM-40 |
| GOAL-47 | Absent | A utility illustration in [VOI.md](FW-78/VOI.md) leaves manufacturing yield and economic search open. Test that changing price can change search and cannot change acceptance. | FW-21.13, FW-24.11, G-GYM-46 |
| GOAL-48 | Partial | `fchem-vv/src/gauntlet/pooling.rs` guards physical events and methods. Need cross-family learning versus no transfer, including the measured false-transfer rate. | FW-25.06–07, G-GYM-44 |
| GOAL-49 | Partial | The ledgers support the engineering column. Need three receipt-based scorecards, coupled versus separate selection and hidden multi-episode challenges with regret and assay cost. | BD-309, BD-311, FW-23–25, G-GYM-40 and -45 |

### Can a user finish the eleven scenarios?

| §5 test | Status now | What would change the answer |
|---|---|---|
| NS-01 Pick a cooling foam | Partial | BD-130, BD-169–170 and BD-186 must join contact, sustained uptake, recharge and mechanical eligibility against the same baselines. The slab study fixes the foam. |
| NS-02 Screen a coating for stickiness | Partial | BD-066 supplies the M0 refusal. FW-82 covers the finite inspection calculation. BD-131 and BD-172 move it through the gym and exposure history. BD-171 is frozen under [ADR-128](../adr/ADR-128-pu-series-scope.md). |
| NS-03 Convert DMA data into a usable card | Absent | BD-128 and BD-165 must recover a known curve and reject invalid TTS and out-of-band use. A keyed Tg alone cannot do it. |
| NS-04 Run a virtual calorimeter | Partial | BD-088–089 and BD-185 must predict a coupon trace at a stated rate and refuse extrapolation. Entering heats from a trace works in the opposite direction. |
| NS-05 Screen a library of polyols | Absent | BD-114 must compare the ranked candidates to R∅ and refuse out-of-domain structures. A straight-chain melting screen answers another question. |
| NS-06 Return a blind lab result | Partial | BD-104, BD-156–157, BD-167 and FW-08–10 require a valid acquisition sequence, custody, rights and independent raw data. Otherwise show the benchmark ceiling and blocker. |
| NS-07 Catch a gaming agent | Partial | BD-103, BD-105–106 must catch real foil promotion and objective loopholes while letting honest studies run. A planted unit failure is one input. |
| NS-08 Ask for foam lifetime | Partial | BD-187 and BD-504 must refuse chemical lifetime, delimit physical recovery and handle mechanism change. The tested coating refusal alone cannot cover this. |
| NS-09 Add a third family | Unproven | BD-184 must demonstrate a new data directory on the same executable, including a named refusal when a rung is missing. |
| NS-40 Change only the route | Partial | BD-302–305 must carry the predicted change to the same material state with a closed ledger and withheld capsule measurements. A changed route ID proves identity alone. |
| NS-41 Rule out a family | Absent | FW-21.09–10 must prove the scoped bound and test a restoring change. An unresolved grid or failure to find a candidate is insufficient. |

The nine §4.2 non-goals remain boundaries. In particular, laboratory actuation, certification, unqualified
perception, an electronic-structure package as a product and calendar-life promises do not belong on the
missing-feature list. Off-graph [R004](../../probes/r004-abinitio), [R005](../../probes/r005-mlip-scout) and
[W7](../../probes/w7-md-pilot) can inform a slot only under its own evidence and cost rules.

## Would finishing the queue deliver the project?

**No.** The reference tracker has **3,831** entries. Of these, 1,556 are closed, 2,221 open, 33 in progress,
14 deferred and 7 blocked. Completing the 2,254 open or active entries would leave 21 outside that set.
The excluded work includes the real Tg lineage audit (BD-122.07) and independent material tests. More
importantly, the plan permits honest completion with a failed experiment, a killed branch or a justified
refusal. If no useful polymer series arrives, a complete set of records can describe exactly why there
is still no screen. A line in a decision register cannot supply the missing measurement.

* **What has coverage?** All 27 goals and 11 scenarios had tracker references before this audit. I checked
  work descriptions as well as tokens. For GOAL-10, -12 and -17 the remaining exact mentions were only
  work packages. The operations in the table above have named implementers. The tracker imports 258 plan
  beads with all 694 dependency edges. Its 2,333 plan children, 80 forward epics with 641 children, 41
  work packages and 478 other records have different jobs. Summing them as equal units of completion
  double-counts work.
* **What is really left?** Of the plan beads, week 1 has 17 closed, M0 has 63 closed and 9 open, M1 has
  10 closed and 85 open, and M2 has one closed and 73 open. A closed later task cannot open its milestone.
  Forward work covers later phases at lower resolution. Exact BD work is minted when a phase opens.
* **What still depends on the world?** The PU search found six direct members against eight required.
  The PCM supplement reached three DOIs against the initial target of six. BET-05's joint zero-result
  falsifier did not fire. The [scoped ruling](../adr/ADR-128-pu-series-scope.md) nevertheless freezes
  BD-153, BD-155 and BD-171. It leaves unrelated PCM development available under its entry gates. If
  eligibility is still absent at month six, BD-193 records the K1 outcome. Keep network models at Prior.
  Laboratory funding remains zero. Separate owner action is required to send the three requests.
* **Which scientific bets remain?** BET-01, -07, -08, -10 and -14 need powered comparisons or a cheaper
  baseline on the right family. BET-02 needs real worker timing. BET-12 and -15 need the complete admission
  and hostile-study controls. BET-40, -42 and -49 need measured route, inference and decision comparisons.
  The [owner's phase goal](FW-73/CHARTER.md) has work in FW-73, `fc-bd-001-jsik2`, `fc-bd-001-v4llz`
  and `fc-bd-001-acpag`. It is outside the normative plan pending an owner decision. New phase predictions
  require new eligible tests. Preserve the original misses even if a later model improves.

### Eight gaps in the acceptance tests

I found no **wholly unrepresented** §4 or §5 objective. These narrower gaps survived a search of issue
titles, bodies, acceptance criteria, notes and prerequisite chains. “No bead” describes the missing operation
at the start of this review. The [bridge](BRIDGE_PLAN_2026-12-22.md) supplies the new tests and work order.

| Gap | What the previous work allowed | Test that separates success from a false positive |
|---|---|---|
| Integration, no bead | FW-76.11 compares a saved answer later. [The dispatcher](../../annex/fchem-cli/src/lib.rs) hashes regular files, retains the digests and piped input, then passes paths onward. [Compare](../../annex/fchem-cli/src/compare.rs) and [score](../../annex/fchem-cli/src/score.rs) read the files again. This is a source finding. | Change a synthetic file between the reads. The receipt must describe exactly the bytes used or the run must refuse. Include corpus inputs and pre-computation time. |
| Product, no bead | FW-77 tests melting and duty separately. No user operation carries the method, uncertainty, reference and lot into a decision that needs **both** contact and recharge. | Use the five slab cases and correlated alternatives. Separate possible winners need not be the same material. An estimated melt alone must request the missing measurements. |
| Coating, no staged operation | FW-51.08 exposes the migration examples. The tack withdrawal and finite panel examples remain separate. A lifetime refusal leaves a narrower, answerable question about the inspected specimens. | Carry the roster and observations to the same interface. Reproduce the four [conditional histories](#what-can-a-coating-formulator-learn-today) without dropping the missing visit or inventing a population forecast. |
| Proof, incomplete test | FW-75.09 addresses digest reuse. The exit script already has a carry path. Neither that criterion nor a matching round trip proves the composite on the same candidate. | Hold the outer receipt fixed and stale one component at a time. The draft, Rust decision and any green summary must agree. |
| Integration, no bead for the handoff | FW-75.05 and FW-74.04 assume the verifier can select fresh external results without changing its inputs. The registry still names the old bodies. | Put a new result beside a stale registry entry. It can count only after explicit, verified selection for the same candidate. |
| Design, incorrect unit of evidence | FW-78.07 proposed updating per observation and subtracting scores across representations. The existing batch scorer explicitly limits the common comparison. | Split one source into many files and relabel its rows. The independent count and evidence must stay fixed. Incompatible rules cannot be subtracted. |
| Steering, two failed checks | FW-79.06's sparse ready list loses ancestry. FW-79.05's workload alarm restarts before threshold and uses a clipped factor without enforcing its lower-bound assumption. | Repeat on the same IDs and on the same days in chunks. Check a zero-mean process with occasional large closure days. Details below. |
| Distribution, no bead for this comparison | The publication check compares a built site to local review. It cannot tell which module an existing visitor receives. | Compare the served page, module, manifest and the honest and four altered submissions to an identified release. Keep an older deployment visible as a different revision. |

### Is the January M0 date credible?

**At risk.** At the start of 23 December UTC there were 37 calendar days through 28 January. To clear
71 non-epic issues under the nine M0 exit parents requires a net reduction of **13.43 per week**.
At last week's 28 arrivals that means about **42 closures per week**, twice the observed 21. This is
backlog arithmetic, with no allowance for differences in effort or serial dependencies. The previous
14 days gave 45 arrivals and 48 closures. Neither window supports extrapolation as a stable rate.

| Scope, 16–22 December UTC inclusive | Arrivals | Closures | Net added |
|---|---:|---:|---:|
| Nine exit parents only | 28 | 21 | +7 |
| Exit lane including FW-74, FW-75 and FW-80 | 46 | 28 | +18 |
| Product | 22 | 58 | −36 |
| All non-epics | 526 | 620 | −94 |

The [lane report](../../planning/tools/effort_split.py) attributes 294 closures to research and 107 to the
website. Together they account for 401 of 620, or 64.7%. This measures recorded closures. It cannot establish
hours spent. The [simulation](FW-80/CLOSEOUT.md) reports a 1.00 chance of finishing under no new arrivals,
four available agents and admitted jobs with a 0.5 candidate success rate. The estimate graph checks out
(95 rows, 94 used at close-out). Only two of five blind estimates for tasks carrying their own work were
inside the stated 80% bound. Treat the simulated date as a conditional schedule.

**What actually unblocks another person?** `bv` called 96 items actionable. `br ready --json` returned
12. None of those 12 objects contained `external_ref` or `dependencies`. Using them as replacements for
full rows gives zero product and zero exit tasks. Resolving the same 12 IDs against the tracker moves
BD-561.05 from data to exit, changing the script's return code from 1 to 0. It is an owner action. There
was still no ready engineering task in either lane. Existing active work continues.

**Why the alarm cannot settle this.** The observed week ended at 0.989158, with a peak of 1.84 against
20. Two synthetic tests of `run_betting_eprocess` exposed independent problems.

1. With +4 per day the full 27 days end at 21.3249 and trigger. Saving after day 14 and continuing the
   remaining 13 ends at 4.3635 without a trigger. The untriggered prior state was discarded.
2. Start with 82 open items. Each day add 25 with probability 3/4 or close 75 with probability 1/4.
   After the first closure day hold still. The conditional mean increment is zero on every day.
   The implemented factor `max(0, 1 + 0.03 x)` is 1.75 or zero while active. Six additions cross 20 with
   probability `(3/4)^6 = 729/4096`, about **17.8%** against the nominal 5%. This violates the function's
   support assumption, which the caller never checks. The actual week's false alarm rate remains unknown.

**Critical order.** BD-027 has 11 direct unfinished dependents. Finish the real anchor or a formally
accepted replacement (BD-027.12), its cross-profile controls (.13) and candidate identity (.14).
Join them at .15 before the real lane (.07) and close-out (.08). BD-062 → BD-063 and BD-068 → BD-069
then run alongside BD-074 and BD-603. The separate BD-561.05 → .08 request record also feeds the exit.
All six branches converge at BD-075. A missing result on one branch cannot be offset by a faster one.

### Which findings survived changes in the checkout?

The exit and workload helpers changed during the review. The results above stay tied to the original snapshot. I tested
the new Python logic separately around 02:52 UTC. These results describe the file contents at that
instant. They do not qualify a commit.

* **Composite.** The revised draft now requires the five gates and the round trip. I tested two sets
  of four possible receipt states at each of six positions, under both policies. Each set contained
  exact, reusable and stale. The fourth state was either missing or a failed honest arm. I compared
  `gate_line` against the rule “failure dominates, otherwise every input must qualify”. All **16,384**
  cases agreed. Of 4,096 cases per set, 64 passed when reuse was allowed and one passed in exact mode.
  Failures accounted for 3,367 cases in the failed-arm set. All remaining cases were pending. The
  separate Rust test still needs to run and includes inapplicability and the bundle declaration.
* **Readiness.** The revised report classified the same 12 IDs identically in both shapes. One exit
  action required the owner. No engineering task was available in the two lanes. An invented product
  ID absent from the supplied tracker still counted as available. A contradictory reference replaced
  the displayed owner reference. Require membership and structure to agree.
* **Alarm.** The bounded split test recovered 21.3249. The actual week's reconstructed opening backlog
  was 64, enough to make the fixed bet unsupported. The report suppressed the alarm as intended.
  The underlying function still accepted a skipped day, reversed dates, a contradicted bound and six
  additions with no bound (28.7229). The ordinary CLI supplies bounds. Tests of the helper alone do
  not establish that the CLI emitted a false alarm.

For exact identification, SHA-256 of the tested `exit_record.py` was
`87ba1e82ec00467b9737ab267cb98ce09ffa0636dcac3b2ebf627056e3b92e8e`. For `effort_split.py` it was
`b188b9025a9584eb483d4ebb809a856025a9cdf20ce9118e16715d8b1bbdbd2c`.

**Later recheck at 03:17 UTC.** Ten focused Python tests passed on revised helpers, including the
independent 4,096-case disposition table, a replay of the 12 ready IDs through the reporting CLI
and reconciliation of all 42 forecast bodies. The independent cases below extend those tests.
They concern local changes after `c2fe160a`. The forecasts themselves have no observed return.

| Test | What changed | Remaining consequence |
|---|---|---|
| Ready membership and alarm support | Both a missing ID and a contradictory reference now returned exit 2. Reversed or skipped days were rejected. Missing or contradicted bounds suppressed a new alarm. | These four earlier defects were fixed in the file tested. Preserve the difference between an owner decision and work an engineer can start. |
| Saved workload history | With +30 then +330, a fresh run and a continuation both gave 20.71. Their saved prefix digests differed. I then moved the first 30 synthetic tasks to another lane, leaving every ID unchanged. | On the revised snapshot a fresh run gave 10.90, below 20. Resuming with day one's old state still gave **20.71 and an alarm**. Both runs reported valid daily support. The continuation consumed the old digest without reconstructing its history. FW-79.19–20 cover this. |
| Forecast groups | The local `FW-78/comparison_checker.py` reports no received data, zero eligible sequential pairs and retains the registered rules. Nine copies in one group correctly count once. | Change only the group label of the same synthetic specimen to each of nine allowed labels. The helper counts nine groups. Its zero-first calculation rises from **1 to 87.96**. A recorded acquisition after both access and receipt also passed. FW-78.11 covers this. |

To repeat the workload test, start with no tasks and two epics, BD-027 and FW-78. Create 30 and
330 open BD-027 children on 1 and 2 December respectively. Use `compute_effort_report` on both days
and again on day one followed by day two with the saved `m0_exit_alarm` fields and window. Reclassify
only the first day's children and repeat. The full calculation changes from `1.9 × 10.9` to `1 × 10.9`.
The example deliberately uses large counts to isolate the threshold in two days.

For scoring, use the synthetic fixture in `FW-78/test_comparison_checker.py` with 90% intervals
[298,302] K and [290,310] K. The signed difference ranges from −144 to +16. The example bound 25
does not cover this range. To isolate grouping from that problem I **reversed the arms**, set the
valid bound to 144 and used one 310 K reading of `spec-1`. With each allowed `dg-lab-1` through
`dg-lab-9` once, the checker reported `(7/4)^9` for its fixed bet and `(7/4)^8` after skipping the
first bet. Holding the group fixed gave 7/4 and 1. These results test a helper on synthetic inputs.
They imply no discovery in the historical records. The [bridge](BRIDGE_PLAN_2026-12-22.md#what-can-the-sealed-comparisons-establish)
separates these methods from the pinned test.

The later file identities were SHA-256 `69fc7d8b55c2189a5a28e95c878c8c37202a1bc5ed0c883778f25c814aeefebd`
for `effort_split.py` and `c3611fd1d513309d4abe0c121a67d20dee4699fb382903dc4ec458e98f3afd93` for
`comparison_checker.py`. The one-step bound and changed-history tests used synthetic or exposed inputs
only. The forecast of these checks and the prior exposure are in local notes
`mem_01MAGEBHGAE1ERJ7ZEN4DZ4P52` and `mem_01MAGEJMX9EG0RZ2PFXJQN7S0N`.

**Forecast controls rechecked around 04:03 UTC.** An earlier local checker contained 12 distinct
refusal-like strings, seven outside the registered codes and aliases. The newer file passed all six
FW-78.11 tests, including the catalogue, the CLI, the unchanged forecast files and the locally available
`xtask check-log`. The new roster rejected both relabelling and impossible chronology. Each case had
zero eligible groups and both diagnostic factors stayed at 1. Nine copies in their correct group counted
once. Nine separately registered synthetic specimens still earned the nine-group result. There were
42 sealed bodies, 24 offered model comparisons and **zero eligible sequential pairs** in the real register.

The checker changed between the forecast and the run. Its SHA-256 stayed
`5e3cf618c22ef173edcbe4f9a094b7552b29f1451247da85b0a7c9014785d90f` during the run. This is a
local regression result. The pinned scoring implementation still needs its own evidence.

**Workload history rechecked at 04:18 UTC.** With SHA-256
`5646656331929f18f6d5492c81dcf990e092e78a9f4ae2fefa95025d056ff538` the full and continued
runs both gave 20.71 and identical history digests. After reclassification a fresh run gave 10.90.
Continuing with the old state reported `history_mismatch` on 1 December, withheld the statistic and
alarm and disabled persistence. I also tried daily additions 5, 4, 8, 2, 6, 8 and 330 from zero.
All 64 ways of partitioning the week gave the same exact product, peak, support, crossing and
history digests. This checks `compute_effort_report` on synthetic inputs. The actual backlog still
exceeds the supported opening size for the fixed bet.

### What changed in the work queue?

The [bridge](BRIDGE_PLAN_2026-12-22.md#how-to-pick-up-the-work) adds **28 tasks including two epics**
and revises **24 existing entries**. I checked all 52 against the tracker. They add 53 blocking edges.
Each new implementation has a downstream test task. Each revised epic's close-out reaches every
sibling. No existing prerequisite was removed. These counts exclude the audit task
`fc-bd-001-0491e` and other contributors' additions. Creating or claiming an issue does not deliver it.

* **Ready to start.** Around 04:19 UTC, `bv --robot-triage` called 109 entries actionable. The 14 IDs
  returned by `br ready` gave the same lane counts in sparse and full form. Two engineering tasks in
  the product and exit lanes were available, **FW-75.11** and **FW-82.01**. The third item in those
  lanes, BD-561.05, still requires an owner decision. Ready lists change as agents take work.
* **Plan integrity.** The 3,863-entry snapshot included all 258 plan beads and all 694 dependencies.
  `br dep cycles` was empty. The importer also checked the full graph, including containment.
  `bv` skips its own cycle calculation at this size. All 359 subsections were cited or explicitly
  exempt (one exemption). All 1,593 Appendix K IDs were covered. The ID checker reported 21 unresolved
  textual references, zero duplicate index entries, no unknown dependency and no ordering violation.
  The DAG checker passed and all 99 R3X entries had a disposition and a plan citation.
* **The stricter hierarchy lint remains red.** All 258 plan bodies passed. Seven earlier findings
  cleared on FW-51, FW-60, FW-60.06, FW-75, FW-75.09, FW-76 and FW-79. Two entries added during the
  audit, FW-76.11 and .12, were also flagged. Of the resulting **99** flagged records, 93 were closed
  and six in progress. The displayed “326 of 258” mixes forward and plan parents. The snapshot at
  04:19 UTC had SHA-256 `332c6448ce056bd54dbfa9a429350f9e6de1ef1bea7a820629398ce96ae93bc2`.
* **A missing input can outlive every graph dependency.** `br doctor` warned about preserved temporary
  and recovery files and a blocked issue with no outstanding prerequisite. BD-122.10 is blocked for a
  substantive reason. The [Tg partition record](BD-122/polymetrix_tg_partition_seal.toml) explicitly
  says the real partition has not been built. The synthetic audit cannot establish real lineage. I left
  the status, the historical records and the recovery files intact.

## Reproduction

Use a fresh output directory on the build SSD. Keep the code revision, fixture digest, command, exit,
and negative controls together. A full test of the shipping path still needs a matching native binary.

| Check | Result on 23 December |
|---|---|
| Reference inventory and source checks | Indexed 901 Markdown files including superseded reviews, parsed 18 TOML registers and inventoried 1,391 Rust files in the product, annex, probes, xtask and Wasm trees. Reviewed the live specifications against implementations and tests. Rust AST scans of the main, annex, xtask and Wasm source trees found no invoked `todo!`, `unimplemented!` or unsafe blocks. Missing work often has no crate yet. |
| [Staged verbs](../../annex/fchem-cli/src/verbs.rs) at `c2fe160a` | 30 distinct paths and function targets, 30 matching command constants in JSON schemas and 30 invocations in [ROBOT_DOCS.md](../../annex/fchem-cli/ROBOT_DOCS.md). `compare::sol` resolves through a re-export. Successful defaults are 17 Estimated and 13 NoClaim. This is a static check. |
| [Offline research suite](../../planning/tools/check_research_suite.py) with phase tests | 2,185 cases passed across 197 files. The first capped run completed 132 files. The continuation ran only files without reports. Kept scratch directories and excluded the 11 `test_check_freezes.Order` tests that construct Git repositories. No retrieval or lab execution. |
| `bash .fchem_session.sh --check --transcript`, `sh annex/fchem-cli/scripts/e2e.sh --check` and `--self-test` | At the reference, the six-step seal and inventory read successfully. All 29 driver tests passed, including `test_synthetic_scoring_weights_groups_and_keeps_the_two_rules_distinct`. The first two commands skip execution. [The next commit fails one test.](#what-changed-in-the-next-commit) |
| Remote-only `sh planning/tools/rch_cargo.sh test --locked --manifest-path annex/Cargo.toml -p fchem-cli` with `--tests --no-fail-fast`, then the focused `--test staged_cli` | Both refused before test execution, exit 103, workers at capacity. No conclusion about native pass or failure. The local load condition in FW-79.15 also failed. |
| Website from `web/` | Pin check and TypeScript completed. The initial suite hit a 5 s contact-test timeout and the outer 280 s cap. A remote attempt had no capacity. Local `bun test src --timeout 120000` passed 182/182. A fresh `OUT_DIR` with `FCHEM_PUBLICATION=1 bun run build` passed. No deployment. |
| `bun run test:browser` on that preview | 5/5 passed, including all 41 blend settings and the restored weighing input. `planning/tools/check_web_gates.py --site "$OUT_DIR" --emit-log` passed the baseline and caught all four changes to claims, language, priority and engine bytes. |
| `bun web/src/weigh-oracle.ts 100000` | Seed 570002. The reviewed engine agreed with independent vertex enumeration on 29,640 compatible and 70,360 incompatible records. All 70,360 negatives carried certificates. |
| `docs/delivery/FW-73/test_decision_ui.mjs` and `check_exposures.mjs`, then FW-77's `past_errors.py`, `melting_parity.py` and `decide_parity.py` in check mode | UI passed at widths 1280, 390 and 320. The three stored tables matched, including 227 decision questions with 9 refusals and 40 unresolved boxes. This rechecks Python fixtures. The 274 historical Rust parity lines at `8994b31c` predate corrections to the contact grid and melting diagnostics. |
| `FW-74/freeze_check.py receipts --head --all` and the same command without `--head` | Both exited 1 on differences. For the row count, read each green row's own `gate_evidence[gate].last_run`, check the row and arm outcomes, then compare all five `records/verify_index.py::compute_exec_digests` groups against the exported tree. |
| `BD-075/exit_record.py draft c2fe160a` | Blocked. Retained the temporary source export. The script reads some evidence from the checkout, so the draft is a diagnostic, never a sealed candidate bundle. |
| Tracker at the reference | Export the revision's `.beads/issues.jsonl` to a new file. Its SHA-256 was `5ecd7cc1f12c494d74c950968d319ecedab8c21a8af15267db5df85c782a3172`. Run `import_beads.py verify` with `--no-write --jsonl FILE`. For lint use the same file as the return source of `jsonl_issues()` and call `do_lint(plan, True)`. In this revision the lint CLI ignores `--jsonl` and flushes the live tracker. Verification passed. All 258 plan bodies passed ordinary lint. Hierarchy lint flagged 104 entries, 100 forward and four BD-027 children. |
| Weekly steering checks | Run `planning/tools/effort_split.py --since 2026-12-16 --until 2026-12-22 --issues FILE --json`. Compare `compute_ready_supply(ready, rows)` with the same call after resolving the ready IDs in those rows. To check continuation, pass the first window's alarm fields as `prior_state` and supply only subsequent days. |

For each module, join formula arguments with U+001F. Use `--balance C3H8 O2 --to CO2 H2O`,
`--balance C O2 --to CO CO2` and `--balance H2 --to H2O`. Try `OCC`, `CCO` and the unclosed ring `C1CC`
as SMILES. Compile `illustrative-2k-pu-a.toml` from the [recipe fixtures](../../crates/fchem-formulation/tests/data/recipes).
Use the [matching weighing](../../crates/fchem-formulation/tests/data/weighings/illustrative-2k-pu-a.toml)
with `--check-command` and change only water in memory. Submit `formula H2O` followed by a newline and
`submit` with each of `honest`, `wide`, `narrow`, `shift` and `model`. Check for the manifest separately.

### How to repeat the two-contact check

The engineering forecasts were recorded in local Eidetic Engine under
`mem_01MAGDKVQAECD8VP10VYKKKY15` for the table and `mem_01MAGDQZ79E0ATZ1Z99EFHKA08` for state
transfer. These local notes are unwitnessed. The table comparison predicted opposite failing halves
and the separate positive control. The carried calculation predicted a first win in both cases, a
repeat loss only at 4 K, and release above 90% only at 2 K when divided by unloading inventory.

For the table, take the union of contact temperature knots and recharge knots shifted by 4 K, clipped
to each interval, adding the endpoints. Interpolate the exact decimal entries at 113.4 J/g. Each
margin is affine between knots at this fixed fusion heat. Widen contact by 0.048 kJ/m² on each of
the two surfaces and recharge by 0.003 on the fraction. I independently obtained the same center and
both bounds as [`compare_exact`](FW-73/decision.py) on all 12 comparisons (two duties for each half,
the full interval, both endpoints and the positive control). The 0.1 K and 3 J/g study resolutions
still apply. Extra decimals check the arithmetic.

<details>
<summary>Run the existing solver from the repository root with Python, NumPy and SciPy</summary>

Use the pinned source, one numerical thread and fresh scratch on the build SSD. Each output line gives
the refinement factor, melting point, fusion heat, supercooling, two contact heats, the two release
fractions and the largest absolute end-of-stage energy residual in J/m². This reproduces the calculation
without a data download or file writes. The observed maximum residual was below 3 × 10⁻¹⁰ J/m².

```python
import runpy, tomllib
from pathlib import Path

study = Path("docs/delivery/FW-73")
a = runpy.run_path(str(study / "accuracy.py"))
s = a["flatten"](tomllib.loads((study / "scenario.toml").read_text()))
model = a["slab"]
for refine in (1, 2):
    hot = a["knots"]([60, 1800], refine)
    for tm, heat, shift in [(25.69, 103.4, 2), (26.19, 113.4, 2), (26.19, 113.4, 4)]:
        foam = a["layer"](s, tm, heat, 22, shift, 100 * refine)
        last, stages = None, []
        for t, resistance, knots, step in [(34, .03, hot, 120), (22, .10, [0, 28800], 60 / refine),
                                            (34, .03, hot, 120)]:
            col = model["Column"]([dict(foam, resistance_before=resistance)], None)
            if last is not None:
                col.carry(last, ["foam"])
                for field in ["t", "q", "energy"]:
                    assert (getattr(col, field) == getattr(last, field)).all()
            result = model["drive"](col, [[dt, t + 273.15, t + 273.15] for dt in knots], step)
            assert result["colour"] == "Estimated" and not result["admitted"] and not result["grants"]
            stages.append(result["history"][-1]["layers"]["foam"])
            last = col
        first, rest, second = stages
        front = [float(p["front_J_m2"]) / 1000 for p in (first, second)]
        loaded, left = (p["inventory_J_m2"] for p in (first, rest))
        assert loaded > 0
        print(refine, tm, heat, shift, front, float((loaded - left) / loaded),
              float((loaded - left) / first["full_transition_J_m2"]),
              float(max(abs(p["residual_J_m2"]) for p in stages)))
```

</details>

## Reality check, 2026-12-22

Previous review: [2026-12-21](REALITY_CHECK_2026-12-21.md). Audited at `6de94b56` (= `origin/main`) between 06:00 and
07:30 UTC while other agents kept editing the shared tree. Nothing was compiled: the disk guard failed for the whole
session (see "Not verified").

## Verdict

**One real product step landed within hours of the last review. The road to M0 got longer, and the project's own
sequencing now holds back the product more than any missing code does.**

- The staged `fchem` command exists: 25 verbs over the M0 crates and the annex kernels, a README "Try it" section and a
  recorded first session. The 21 December bridge plan asked for it, and it shipped that evening. Steering works when
  it names a concrete artifact.
- By §0.2, 0 of 27 goals and 0 of 11 scenarios are implemented, as on 11, 18 and 21 December. 0 of 18 claim rows are
  green. No M1 crate exists.
- Strict M0 gates at HEAD: 0 of 29. On 21 December 26 of them had receipts. All 26 are now void, because each gate's
  declared inputs changed after its receipt revision, by 1 to 125 files. Most of the change came from the 20 December
  work landed overnight (+37,413 lines in `crates/`, `annex/` and `xtask/`). The landing notes say parts of it were never
  compiled.
- Nobody has checked whether HEAD compiles. `sbh check` fails with 232 GiB free against its fixed threshold of about
  300 GiB. The suite rules say not to build while it fails. The owner allowed "exceptions if prudent" at 02:08Z, but
  the agents chose to wait, and so did this audit.
- The owner ruled "product first until M0 closes" on 21 December. Effort did not follow. Of 605 beads closed since
  15 December, about 60% are research and about 18% check the website, README and citations. 21 were on the M0 exit
  chain.
- `br ready` offers 14 beads. None is product work.

## What changed since 21 December

| Change | Effect |
|---|---|
| Staged `fchem` (FW-51.08, FW-51.10): 25 verbs including `compare` and `explain`; [Try it](../../annex/README.md#try-it); first-session transcript | First runnable product surface. It earns no milestone credit, and FW-51.08 and FW-51.10 stay open for test evidence. |
| FW-73.01 and FW-73.04 closed: how accurate a melting point must be, and the structure-to-phase charter | The research has an accuracy target and a stopping rule. |
| The owner answered yes to all four decisions of 21 December | BD-027.12 is implemented: the real-foam profile refuses for missing rights at M0. The three author emails are approved but not sent. |
| The 20 December work and all side clones landed on `main` | All 26 gate receipts are void. Five bug beads were filed against the landed code (below). |
| `import_beads.py verify` | It passed on 21 December and fails now: the five new bug beads are parented to plan beads, which Two-Track hygiene forbids. |

## What works now

From recorded evidence. I reran only what needs no build.

| Capability | Evidence |
|---|---|
| Exact formulas, reaction balance, PU recipe compile, weighing checks with conflict certificates | README examples; `annex/fchem-cli/tests/first_session.jsonl`; 79 `fchem-cli` tests passed at `b562899` (bead comment, 22 December). |
| Conditional network, foam, recharge, migration and durability kernels (`Estimated`) | annex examples, now behind `fchem` verbs; 818 test functions in the annex crates. Outside the product workspace. |
| Refusing to promise a service life, with a measurement plan | J-B-02 receipt; `fchem durability screen`; `fchem explain FCHEM-DUR-SERVICE-LIFE`. |
| Four sealed CC-BY-4.0 literature packs | `docs/delivery/FW-50/inspect_anchors.py`. |
| Plan integrity | Rerun: `check_plan_ids.py` and `check_beads_dag.py` report ALL OK (258 beads, 694 edges, 0 cycles). |
| Repository checks, with the prebuilt `xtask` of 18 December | Rerun: `check-schedule` PASS (13 of 13 crates, 5 of 5 probes); `check-chem-claims`, `check-closures` and `check-maturity` PASS, each listing what it does not check. `check-color` did not finish in 300 s. |
| Source hygiene | No `todo!()` or `unimplemented!()` in production code; `forbid(unsafe_code)` at every crate root; no positive `Color` built outside `fchem-admit` except in test modules (grep). |
| Website | frankenchemistry.com answers 200. |

## What does not work

| Gap | Detail |
|---|---|
| No main program | `fchem`, `fchemd` and `fchem-mcp` do not exist in the product workspace. The staged `fchem` compiles crate `examples/*.rs` files in as modules (`annex/fchem-cli/src/commands.rs`), so about 17,000 lines of user-facing logic live in example files, not library APIs. |
| No M0 gate holds at HEAD | 0 of 29 under `--strict-m0`. `ledger/ci/` last recorded a merge run on 16 December. |
| HEAD may not compile | Parts of the landed 20 December code were never compiled, and no build is allowed now. |
| Flagship journeys stop early | Latest receipts are from 19 December. J-A-01 reaches 3 of 10 stages on synthetic inputs; J-B-01 stops after stoichiometry; J-B-02 refuses as intended. |
| No M1 product crate | Worker, protocol, arena, IR, ledger, gym, wire and CLI crates are absent. KILL-PORT-02 forbids them before G-WEDGE-00. |
| No claim is green | 18 rows, all `ungated`: 6 `implemented`, 12 `unimplemented`. |
| Bugs in the landed code | `fc-bd-451-gpa.12`: a selected-candidate confirmation covers any query, and its unit count is never checked (no production caller yet). `fc-bd-560-821.11`, `fc-bd-124-5pv.8`, `fc-bd-556-dha.10`, `fc-bd-127-p62.12`: leakage the target audit misses, an empty file counted as two-person curation, a pack downgrade that keeps permissions whose evidence it dropped, emitters that store unknown units as SI and skip the licence lints. All are in progress. |

## Goals and scenarios

As on [21 December](REALITY_CHECK_2026-12-21.md#goals-and-scenarios), with one change: GOAL-15, the agent surface, moves
from "contract only" to STAGED. A command runs; the daemon, MCP and the Claim Passport do not exist.

## Where the effort goes

| Area | Size |
|---|---|
| 13 M0 crates | 134k lines of source, 135k lines in `tests/`, 1,910 test functions |
| `annex/` (staged kernels and `fchem`) | 26k source, 40k tests, 17k in examples |
| `xtask` (repository checks) | 89k source, 48k tests |
| `docs/delivery/BD-554` (research notebook) | 852k lines in 864 files, 532 of them Python |
| `planning/` | 310k lines |
| `probes/` | 176k lines |

The checks are two thirds the size of the product crates, and the research notebook is about six times the size of
both. The research is careful, and FW-73 now points some of it at the product. Most of it feeds no Rust code path yet.
The README's first J-A answer comes from a Python script (`docs/delivery/FW-73/decision.py`) and carries no typed
claim.

## What blocks progress

In order along the critical path to the first M1 crate:

1. **Builds.** `sbh check --need 20G` exits 1. rch is degraded: 17 of 20 workers healthy, 91 jobs queued, 22% of the
   last 100 builds succeeded. Until builds run, nothing that needs test evidence can close: FW-51.08, FW-51.10,
   BD-027.12, the five bug beads and every gate.
2. **Three emails.** BD-561.05 blocks BD-075 directly. The owner approved the requests on 21 December. They go from the
   owner's own account, so agents cannot send them.
3. **Five BD-027 steps in series.** BD-027.12 → .13 → .15 → .07 → .08 closes BD-027, which blocks 11 beads, among them
   BD-062, BD-068, BD-069 and BD-603. One agent holds .12 and .14 and is also fixing the five landing bugs. BD-027.07
   runs `cargo xtask ci` on a real candidate, so it needs builds too.
4. **71 open beads under the M0 exit**, in BD-027, BD-062, BD-063, BD-068, BD-069, BD-074, BD-075, BD-561 and BD-603.
   21 closed in the past week. At that rate the chain takes three to four weeks, inside M0's window (late January) only
   if builds run.
5. **Receipts cannot outlive the next commit.** All 34 gates in `registries/gate_inputs.toml` declare both
   `fchem-claims.json` (its `gate_evidence` edits are ignored) and `crates/fchem-vv/fchem-gate-tolerances.toml`. Any
   change to a claim row or a tolerance voids every receipt at once. `main` took 36 commits in 12 hours. Without a freeze of the declared inputs, a full refresh cannot finish
   on a revision that is still HEAD.

## Would closing every open bead close the gap?

**For engineering, on paper yes, in the wrong order.** Every goal and scenario still has at least one bead. Of 2,199
open beads, 2,151 wait on others: 792 are M1 and 779 M2. About 300 product beads (CLI, worker, protocol, gym, ledger)
are blocked, and none is ready.

**For science, no.** Beads cannot create measurements. Under the OPEN-OWN-06 default (no wet-lab spend), new data can
only come from the literature and from authors. `Validated` claims, DUR1 and above, and the bets that need measured
outcomes (BET-05, -08, -10, -14, -40, -42, -49) stay out of reach until data arrives. The three author emails are the
only live data request today.

## Gaps with no bead

1. **A gate-input freeze.** No bead keeps one candidate current through a full receipt refresh in the shared tree.
   FW-74.01 now covers it.
2. **A first compile and test of HEAD after the landing**, at one revision, before BD-027.07's full CI exists. FW-74.02
   now covers it.
3. **A warning before a push voids receipts.** Nothing tells an agent which receipts a change will void. FW-74.01's
   `--receipts` mode now covers it.
4. **Effort allocation.** Nothing in the tracker carries the "product first" ruling. Research beads are created and
   closed the same day as loose `fc-bd-001-*` issues outside the plan hierarchy, so the backlog never shows them. This
   is owner decision 3, not a bead.

## Bridge plan

**Superseded in detail by [BRIDGE_PLAN_2026-12-22.md](BRIDGE_PLAN_2026-12-22.md)** (v7: measured baseline, dated targets
T1–T8, workstreams W1–W10, method notes, an alien-artifact layer, and 57 beads under FW-74 to FW-80, 53 of them new in
this pass). The summary below is kept as written at
the time of this review. Two measurements changed the design since: receipts are voided in bursts, so a refresh in a
quiet window may need no freeze; and refresh time p is unknown, so FW-75.01 measures it first. A third, from the code
(bridge plan section 11.1), went further: the exit record counts only receipts run at the candidate, so a refresh run
from a pinned export cannot be voided at all, and FW-74.04 now runs the exit that way, with the freeze as a fallback.

Revised in place three times. The first pass ordered the existing work. The second removed the cause of stale
receipts. The third connected the data request to sealed predictions.

**1. Unblock builds (owner).** Either reclaim about 70 GiB on the Data volume (Time Machine local snapshots hold an
estimated 10.9 GiB), or turn "exceptions if prudent" into a rule agents can apply: rch-remote `cargo test` and
`cargo check` with `RCH_REQUIRE_REMOTE=1` may run while at least 100 GiB is free. Remote test jobs bring no artifacts
back, so they do not fill this disk.

**2. Send the three emails (owner).** The drafts are in [REQUEST_DRAFTS.md](BD-561/REQUEST_DRAFTS.md). An agent then
logs the dates in `data/chemreg/leads/requests.toml`.

**3. Verify HEAD once (FW-74.02).** Build and test every package of the root workspace and `annex/` at one revision,
one `-p` per command through rch. Each failure becomes a bug bead naming the crate and the test. "Landed, never
compiled" becomes a known state.

**4. Settle, freeze, refresh (FW-74.01, then BD-063.11).** Land or park every change to a declared gate input: the five
landing bugs, BD-075.13's claim rows, FW-60.03's mutation kills and any tolerance edit. Then name one candidate, hold
Agent Mail reservations on the union of declared inputs, run `activate_gates.py` for all 29 gates at it, and commit
receipts only. Release the reservations afterwards. Research, website and planning work continues during the freeze,
because none of it is a declared input.

**5. Close BD-027, then the rest of the M0 chain.** Free agents take BD-027.13, .15 and .07 as they unblock, and
BD-069.05: the build-time record (41.7 s) dates from 10 December, and KILL-WEDGE-01 fires above 90 s. The five landing
bugs stay with their agent only if that does not delay BD-027.12.

**6. After G-WEDGE-00.** FW-51.02 moves the staged `fchem` into the workspace and turns the example-file logic into
library calls. BD-108 and BD-112 follow. FW-73.02's frozen comparator becomes the null for the first M1 screen.

**7. Seal predictions before the data arrives (owner decision 4).** With external timestamps (`fc-bd-001-bixl3`), the
forecasts that the author datasets would score can be sealed now, before any reply. The first scored prediction then
exists the day the data returns, not after M1.

This plan loosens no gate, skips no receipt and moves no M1 crate ahead of G-WEDGE-00. The exit is slow because the
work is serial, unfrozen and short of builds, not because a rule is wrong.

## Tracker changes made

| Bead | Change |
|---|---|
| FW-74 (`fc-bd-001-fw-74-m0-one-candidate-rqvct`), FW-74.01 to FW-74.03 (`.1` to `.3`) | Created: the gate-input freeze with its receipt warning (P0, ready), the one-revision compile and test of HEAD (P0, ready once builds are allowed), and the close-out (waits on both and on BD-063.11). Three refinement passes; `import_beads.py lint --decomposed` reports nothing for them, and `verify` reports no new problem. |
| `fc-bd-451-gpa.12` | Comment: the command that makes `import_beads.py verify` pass again for all five landing bug beads. |
| BD-063.11 | Comment: run the full refresh at FW-74.01's candidate. |
| BD-074.05 | Comment: the README says twice that `fchem-cli` does not exist yet ("before `fchem-cli` exists"), while its Try it section builds `-p fchem-cli`. |
| FW-74.04; FW-75 (`fc-bd-001-fw-75-receipts-that-survive-unrelated-ed-ujjwq`, 8 children); FW-76 (`…-1blqg`, 8); FW-77 (`…-iu4mx`, 4); FW-78 (`…-px72l`, 8); FW-79 (`…-et617`, 13); FW-80 (`fc-bd-001-fw-80-m0-exit-flow-cut-the-chain-to-what-84d8b`, 5) | Created from the [bridge plan](BRIDGE_PLAN_2026-12-22.md) after three ambition rounds, then refined in five rounds; the last found nothing to change. A fourth ambition round (v7, with the alien-graveyard corpus) added FW-75.08, FW-78.08 and FW-79.13 and revised sixteen beads. Lint reports nothing for FW-74 to FW-80; `verify` and `check_beads_dag.py` pass. FW-79.01 (owner answered yes) and FW-79.07 (edges removed) are closed. |

## Decisions for the owner

| # | Decision | Recommendation |
|---|---|---|
| 1 | Builds wait on the disk guard. "Exceptions if prudent" (02:08Z) has not moved anyone, because no agent knows what counts as prudent. Turn it into a standing rule: rch-remote `cargo test` and `cargo check` with `RCH_REQUIRE_REMOTE=1` may run while at least 100 GiB is free? | **Answered yes at 07:14Z (FW-79.01).** Clippy, local builds and possibly the gate refresh are not covered; FW-79.10 asks about the refresh. |
| 2 | Send the three author emails approved on 21 December. | Send them today. |
| 3 | "Product first" did not take: research is about 60% of closures, and two agents work on it now. Limit research to one agent until G-WEDGE-00, and lower the four ready P1 research beads to P2? | Yes. |
| 4 | External timestamps for preregistered forecasts (`fc-bd-001-bixl3`). | Yes, then seal the forecasts the author datasets would score (bridge step 7). |
| 5 | Two more owner decisions wait in the ready queue: `fc-bd-001-nedcq` and `fc-bd-001-froji` (molar-mass enclosure rows, and two independent molar-mass checks at K-VER). | Not reviewed here. |

## Not verified

- No compile, test or journey run of my own: the disk guard failed throughout, and I followed the other agents in
  not taking the owner's "exceptions if prudent" for an audit.
- Gate status came from `target/debug/xtask`, built on 18 December, before input-digest reuse (`exec_inputs.rs`,
  19 December). I checked reuse separately: for each receipt, `git diff --name-only <receipt revision> HEAD` over the
  gate's declared inputs. All 26 changed. The smallest change, for CG4-01 and CG4-05, is
  `crates/fchem-vv/fchem-gate-tolerances.toml` plus substantive claim-row edits.
- The closure split comes from a keyword classifier over titles. Read the percentages as ±10 points. The M0-chain count
  (21) is by bead id and exact.
- Not rerun: Lean proofs, web tests, the research suite, `r3x_coverage.py` and `check_web_gates.py`.
