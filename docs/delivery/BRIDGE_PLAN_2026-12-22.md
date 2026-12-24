# Bridge plan for 23 December 2026

**First make a result reproducible. Then make it useful for a choice.** The
[review](REALITY_CHECK_2026-12-22.md) found that today's strongest result is a check on the consistency
of a weighing. The nearest useful addition for a formulator is an answer to a narrower question than
“which foam should I make?” Given a rival's uncertain PCM properties, can the **same material** absorb
more heat than the reference over 30 minutes and recover enough capacity overnight? When the evidence
runs out, show what measurement could change the decision.

The baseline is `c2fe160a`, with a CLI recheck at `216f64a0`. The [22 December plan](#bridge-plan-2026-12-22) below
preserves the original baselines, calculations and targets. Its staffing assumptions, proposed per-observation
test, receipt rule and assertions about what exists are historical. No M1 crate opens here.

**Three tasks can advance the exit now.** Resolve the matrix identity for BD-027.12 while FW-74.02
gets the first complete candidate test. In parallel, give FW-75.11 a read-only path from new receipts
to the verifier. For product work, continue FW-81.01 and .02 with mismatched-file and mismatched-lot
examples. Each action can expose a failure without waiting for a new measurement.

## Where the eight targets stand

All eight tests are due by 28 January.

| Test | 23 December evidence | Next result to insist on |
|---|---|---|
| T1 Single clean candidate | **Open.** The [log](FW-74/candidate_tests.jsonl) has four test attempts at `6ae17c69`. Network passed, claim failed on a stale input, xtask lacked the graph input and verification ran out of compile time. Two fresh native requests here did not start. | FW-74.02 must give all 18 packages a test and lint disposition at one revision. Include the complete graph inputs. Give each failure an owner. |
| T2 M0 exit | **Blocked.** One of nine wedge rows met. Nine of 29 verification receipts still matched their inputs. Zero of six green claim rows had a fully matching battery. | BD-027 through BD-075. Require the certified merge, strict verifier, correct composite, claim-specific checks and the exit record on one source. |
| T3 Shrinking exit queue | **Miss.** Nine parent subtrees grew by seven in the last complete week. | Count gross arrivals and closures on two disjoint weeks with the same parent set. Show extra forward work separately. FW-80's planning tasks can be complete while this outcome remains open. |
| T4 Staged interface ready to move | **Partial.** Three example imports remain. The [route map](../../annex/fchem-cli/routes.toml) gives ten M1 paths and two M2 paths. | FW-76 and FW-51.09 must demonstrate a clean session with working examples, refusals, passports, schemas and replay. At M1 move only the eligible subset. |
| T5 Research result in Rust | **Partial.** Two calculations are wired, including two duty queries. Current grid and history still need fresh parity. | FW-77 must match the corrected Python cases and honor the coverage ceiling. FW-81 carries a result through the user's decision without losing uncertainty. |
| T6 Author forecasts | **Local seal achieved, outcome unknown.** FW-78.03 records 42 bodies at `4bb4c7be`. The three requests were queued. | Keep the 25-quantity denominator. Require evidence of order for each return and preserve the unwitnessed ceiling. No data means no score. |
| T7 Weekly allocation | **Available with limits.** The historical report includes both 15 and 22 December. The new comparison uses seven inclusive UTC dates, 16–22 December. | FW-79 must preserve the counts over one window and in chunks. Show workload, qualifiers and owners. A statistically unsupported alarm stays off. |
| T8 Ready product or exit task | **Initially missed, later met.** Only an owner action qualified among the original 12. At 04:19 UTC the corrected check on 14 ready IDs found two engineering tasks and the owner action. | Show both the literal supply test and whether a contributor can start. Preserve the owner action even if another task becomes available. |

### How to pick up the work

Use `br ready --json` for availability and the external reference to find the full record in
`br list --all --limit 0 --json`. Give the internal ID to `br show`. The [queue recheck](REALITY_CHECK_2026-12-22.md#what-changed-in-the-work-queue)
distinguishes the original staffing problem from the later supply of actionable tasks.

| Start with | First result to show a reviewer | What follows |
|---|---|---|
| FW-75.11 | An identified new result is actually read by the verifier on one unchanged candidate. | FW-75.05, FW-75.10 and FW-74.04 test the complete refresh. |
| FW-82.01 | A withdrawal trace produces the same answer through the existing examples and the shared reader. | FW-82.02–04 add the command, challenge it and preserve the scope of the panel. |
| FW-81.01–02 | A changed input cannot get the wrong receipt. A different lot cannot inherit an earlier result. | FW-81.03–06 check joint feasibility, the two contacts, the command and its refusals. |
| FW-60.07 | The same evidence has full coverage for the old exact register and a specific miss for the newer one. | FW-60.08 supplies the equivalent-recipe and inventory challenges. |
| FW-78.07 and FW-79.20 | Demonstrate which independent results can count, and which earlier days can be reused. | Keep the pre-access and workload controls in the respective suites. No outcome or alarm is required for success. |
| `fc-bd-001-glhim` | Identify the public module, arithmetic and receipts together. | `fc-bd-001-mc011` checks old, mixed and reviewed releases. |
| `fc-bd-001-y1k64` | Lint and verification identify the same frozen tracker without writing to it. | `fc-bd-001-itgnx` reproduces the exact historical findings, then reports the changes by ID. |

The table identifies the work and its first test. Existing dependencies, assignments and phase
conditions still apply. The 29 December checkpoint belongs to FW-79.12.

## Execution order

1. **Now through 29 December.** Finish the assigned BD-027.12 and .14 paths in parallel with FW-74.02.
   The real matrix needs a sealed permitted identity or an explicitly superseding decision. Otherwise
   keep the rights refusal and report the blocker. Reconcile changed definitions and mismatched recipes
   before treating the fixture as evidence. Keep the original FW-79.12 checkpoint on 29 December. If
   T1 is still open then, put capacity and failing controls first and revise the schedule.
2. **When the first candidate can run.** Pin its source and evidence manifest, give the workers the
   necessary tracked inputs, and record queue, compilation, execution, outcome and retry costs separately.
   Carry forward only what the named rule permits. The [simulation](FW-75/SIMULATION_2026-12-22.md)
   assumes 1,200 seconds per gate on four runners. Six measured gates do not establish the distribution
   for a complete refresh. Replace `TIMES.toml` with full measurements for the policy decision. The
   simulator's three-hour median is unsuitable as a promise.
3. **Before declaring a pass.** BD-027.13 and .15 challenge identity and the complete merge lane.
   Require BD-027.07's success and deliberate failure. Clear BD-062/063, BD-068/069, BD-074, BD-603 and
   BD-561 on their own evidence. BD-075.01–14 assemble the rows, kills, ancillary gates, live resource
   and authority tests, phase review and six claim batteries. Only §37.5 rows 4 and 5 can use their
   specified fallbacks. A fallback is reported as a miss. Retain the earlier failed attempts.
4. **Alongside the exit.** Continue staging in `annex/`. Build the input and duty fixtures without
   editing a frozen gate input. Finish the command work as its real providers become ready. FW-79.02
   limits independent research to one agent until G-WEDGE-00. Extra capacity serves product and exit.
   Nothing here authorizes external messages, laboratory work, publication or a change to a scientific gate.

**Build discipline.** Use the repository's one-slot wrapper and existing rch admission rules.
FW-79.01 and .10 cover eligible remote tests, checks and refreshes. Apply the load correction in the last
comment on FW-79.15. A worker refusal is not a failed scientific test. Keep every run, including retries,
within 16 GiB, eight cores and 3,600 seconds. Record cooperative versus qualified enforcement. An incomplete
lane remains incomplete. Avoid claims about elapsed product time based on queue observations.

### Reconcile the exit before scheduling a refresh

* FW-75.09 follows BD-063.11. Use the verified gate decision for the candidate and the selected strictness.
  Record exact revision, reusable digest or rejection for each leaf. Keep historical week-one facts,
  claim-specific receipts and standalone gate receipts distinct. Re-evaluate `G-RUNG-01` from CG0-01,
  CG0-04, CG0-12, CG3-01, CG3-02 and the molecular round trip. A top-level pass cannot override an input.
* FW-75.10 independently compares the Rust decision, draft, record and any derived green summaries on
  one exported source. A raw receipt inventory can still show a successful round trip if it labels it as
  such. Plant a stale component under a fresh parent. Require a reason and the responsible input. An exact
  campaign must also reject an otherwise reusable receipt when its revision does not qualify.
* Start with the discrepancy in the review. Do not treat a diagnostic run as qualification. A full refresh
  still belongs to FW-74.04, using FW-75.05's external store and the approved checks. Never narrow an input
  set because it invalidates often. FW-75.06 and .02 must first prove actual reads and catch planted misses.

### Which results will the verifier read?

**FW-75.11 → FW-75.05 → FW-74.04** covers the route from completed tests to the proposed exit.
FW-75.09 and FW-75.11 also feed the independent FW-75.10 comparison before certification. Passing
a few gate jobs is useful for debugging. It cannot qualify the entire attempt.

| Step | Produce once | What must stop it |
|---|---|---|
| Select | The source revision, comparison base, branch, clean file inventory, toolchain, locks, claims, read declarations and release policy. Record the history needed for ancestry, LOC and non-deletion. | Unknown comparison base, another checkout, missing graph inputs or unverified history. A revision string alone cannot identify the bytes. |
| Execute | On an authorized worker run the [activation driver](records/activate_gates.py) with `run --out DIR --gate ID`. Give each attempt its own path outside the export. Keep actual commands, both arms, traces, environment, failure or refusal and costs. | Unadmitted execution, changed declared input, uncaptured read, mismatched subject, exceeded budget or unknown prior execution. A retry needs authority and remaining budget. |
| Assemble | Use a read-only candidate index of the accepted results. Reconcile the candidate's original claims with separate gate, nested round trip and per-quantity references. Require one unambiguous source per key. Bind the named body, digest, environment, actual tests and observed input set. | Store-only results with no reference, duplicate keys, a missing arm, a body for another scope, a changed claim or mixing two attempts without an eligible carry rule. |
| Verify | Feed the **same** index to gate checks, claim checks and exit drafting. Compare the source projection with the original. Require exact body and scope checks even at the same SHA. Check every result against the selected policy. | A correct count with a wrong leaf, malformed component list, ignored declared failure, wrong ISA branch, missing store contents, structural error or a report reading a moving checkout. |
| Record | Retain a reproducible result for the candidate. Re-read it independently, including all unsupported cases. Any authorized later recording must recheck the destination projection against intervening changes. | A newer checkout passing on the strength of the old candidate, a changed destination or an attempt to publish or commit without owner direction. |

FW-75.11 has to supply the missing interface. The current `--receipt-store` option is a resolver
for existing references. The current strict gate command checks the whole register. It cannot select
one gate with `--gate`. Never equate setting `--target-rev` with checking out a source tree. With an
exact policy, `--require-exact-commit` disables reuse. With a reuse policy, prove ancestry and all
five digests using read-only history as described in [CI.md](CI.md). Preserve the no-worktree rule.
An export without demonstrated history cannot justify reuse. A partial report never counts as strict.

**Select the first useful diagnostic.** For the reference batteries, the largest number of complete
rows obtainable from 0 through 10 distinct IDs is `0, 0, 0, 1, 2, 4, 4, 5, 5, 5, 6`, assuming success
and every required subject test. Each entry is the maximum over all subsets of that size. For example,
`G-DATA-15`, `G-ID-92`, `G-VV-CG0-04`, `G-VV-CG3-11` and `G-VV-CG5-01` cover the four formulation
rows and their 17 receipts. Removing a cited common arm must withhold the affected rows. The present
writer needs complete batteries together. Merge compatible activations before deriving the rows.
Use these five as a diagnostic subset of the full run if available. The count optimum says nothing
about elapsed time. Never shorten the authoritative run to the subset.

The strict attempt still needs 29 verification gates, the separate BD-036 round trip and the two
additional claim-only jobs at this revision. Verify the 24 row bindings for the six quantities across
three subject families. Leave the other twelve rows ungated. Derive the sets from each candidate.
On the four-state **disposition** table (met, pending, missed and inapplicable), exactly one of 4,096
assignments meets the composite, 63 are pending and 4,032 miss. This is a different table from the
[receipt-state tests](REALITY_CHECK_2026-12-22.md#which-findings-survived-changes-in-the-checkout).

### Give the user one accountable answer

1. **Bind the original input.** FW-81.01 makes input hashing and execution read the same bounded bytes.
   Include the files under a corpus root, the ordering and stdin policies and the cost of acquiring inputs.
   Support equivalent paths with identical contents. Deliberate file changes must yield the original answer
   with its original digest or a typed refusal. Never emit a plausible answer bound to the wrong inputs.
2. **Explain what transfers.** FW-81.02 carries the selected molecule, references, lot, phase, pressure,
   endpoint, protocol, scale, evidence class and units. A pure melting point is not a capsule DSC onset.
   Neither reference perturbation nor past error frequencies supply a predictive bound. Require evidence
   or explicit hypothetical ranges for fusion heat, transfer uncertainty and supercooling. Keep every use
   conditional on the named construction.
3. **Evaluate the same state twice.** FW-81.03 computes contact and recharge margins on shared inputs with
   the declared joint support. Use the refined table and its numerical allowance. Make strict verdicts
   distinct from nominal results and return indeterminate at a touch. Retain all assumptions and any
   unsupported case. Do not use the illustrative utility penalty from FW-78.06 as an acceptance rule.
4. **Expose the answer.** FW-81.04 joins the two verbs under the staged dispatcher. Include a compact
   human explanation, JSON, schema, replay, next measurement or irreducible ambiguity, and generated
   examples. Keep all existing verbs, including the new catalogue lookup. Results remain `Estimated`,
   with no admission, grants or measured-corpus writes. An example backed by assumptions must say so even after export.
5. **Try to fool it.** FW-81.05 supplies an independent oracle, paired and perturbed examples and a
   clean-session test. FW-81.06 records actual runs and the first discrepancy, retaining both versions
   when a defect is corrected. Each implementation ships its own unit, property and end-to-end checks.

### Decide when two answers apply to the same foam

FW-81 must name the two protocols in every view. Ask **two separate questions about the same
material**, each with its own initial condition. Keep initial touch, sustained contact and recharge
separate under OPEN-OWN-05. Report the conditional conjunction only for the user's stated comparison.
With OPEN-OWN-11 unset the product task remains bounds-only and `Indeterminate`. A recharge fraction
from a fully molten start cannot be attached to a contact trace as its next state.

**A test that can reject a misleading recommendation.** Use the [two halves of the melting range](REALITY_CHECK_2026-12-22.md#can-the-same-material-do-both-jobs).
The possible winners at 26 °C and 27.50 °C occur at opposite ends. The contact **and** recharge
question is violated throughout the range under the example assumptions. The same interface must
accept a separately specified, clearly conditional 2 K case and return an unresolved case when
uncertainty spans both outcomes. Neither a positive synthetic control nor a better-conditioned table
establishes `FeasibilityWitnessed` under §38.5.

1. Let each admissible state include both lots, shared calibration variables, phase and preparation,
   transition properties and declared error sets. Derive freezing from the same melting point and
   supercooling. Refuse unsupported states or an empty joint domain. Preserve the support of the
   original comparison and state every additional physical assumption.
2. Let `a` be the heat advantage and `b` the recovered fraction minus the target. For the sign test
   only, divide each by its own fixed positive scale in matching units. Use the **minimum at the same
   state**. If its lower bound is positive over the domain, both conditions hold. If its upper bound
   is negative, at least one condition fails everywhere. All other cases remain indeterminate.
   Keep the dimensional margins in the output. There is no weighted performance score.
3. For finite alternatives, enumerate the actual pairs. For ranges, split at all crossed knots,
   including those of the shifted freezing chart. Two separately bounded margins on one piece
   give a conservative upper bound `min(upper_a, upper_b)` there. One strict negative is enough
   to exclude that piece. Split ambiguous pieces if justified. Corner checks on either bilinear
   function alone cannot maximize their minimum. For example, `min(u, 1-u)` peaks at the interior
   point ½. Preserve shared variables through every split. Record unresolved pieces if the bound
   cannot decide and respect the budget refusal when execution itself is exhausted.
4. Challenge every combination of one to three distinct states drawn from the nine pairs of negative,
   zero and positive signs. The 129 sets give one robust success, 25 failures and 103 unresolved.
   In 61 sets each marginal can be strictly positive. Only 37 have a common positive witness.
   Of the other 24, four are failures and 20 include a boundary. This guards against both a false
   possibility and a false impossibility.
5. To recommend a measurement on a **finite** set, pair alternatives that imply different decisions.
   A measurement distinguishes a pair only when the possible readings, including error, are disjoint.
   Find sets covering every conflicting pair. Check each omission before claiming minimality.
   If joint readings depend on one another, use the full joint reading regions when certifying
   separation. Never assume unknown costs or calibrated probabilities. If even all readings overlap,
   show a surviving pair, the missing precision or an ambiguity under the available observations.
   On continuous ranges, offer useful discriminators without claiming minimality absent a proof.

**Three controls for FW-81.03–05.** I checked the first two with exposed inputs and exact arithmetic.

* At 113.4 J/g, pair 24 °C with 1 K supercooling and 30 °C with 7 K. Both freeze at 23 °C
  and give the same [recharge result](FW-73/decision.py). Crossing the pairs creates 17 °C and
  29 °C, both outside the chart. Preserve both real alternatives. Reject a request that actually
  includes either unsupported combination.
* Suppose the possible readings in two normalized coordinates are (0,0) or (1,1) for one decision
  and (0,1) or (1,0) for the other. Neither reading alone separates them. With closed errors of
  ±0.49 on each coordinate, the pair does. At ±0.50 both allow (½,½). The claimed minimum set
  must change when that precision changes.
* If an illustrative limit is entered as a product requirement, keep `ThresholdUnset` with its
  slot. Refuse binary use with `FCHEM-GYM-THRESHOLD-UNSET`. A conditional example can still run.

**Repeat use has its own test.** FW-81.05 must catch a false connection between the two initial states.
Use the [carried example](REALITY_CHECK_2026-12-22.md#does-a-first-use-win-survive-a-second-use) for
the failure and a second use with 2 K supercooling for the control. A staged request for an actual
repeat must explain the missing history. BD-130.05 covers equilibrium refreeze only. BD-130.07 preserves
`FCHEM-PROT-SUPERCOOL-UNMODELLED`. BD-169.03–09 require the rate-dependent evidence and M2 route.
Test the carried inventory, rest protocol and denominator there or preserve the specific refusal. Do
not port a second thermal solver into the staged CLI. Keep compression, process, retention, foils and
the comparison against unloaded foam on the full J-A path.

### Give the coating user the answer the traces support

FW-82 is lower-priority annex work. It has no edge into M0 exit. A standing service-life refusal
should not hide a question the available traces can answer. For the named coupons alone, show which
instrumental endpoint exceeded the specified threshold at the inspected times. The answer carries
the [actual denominator and missing visits](REALITY_CHECK_2026-12-22.md#what-can-a-coating-formulator-learn-today).

1. **FW-82.01** shares the two example readers with the library. Keep the existing withdrawal and
   panel front ends and limits. Validate the acquisition's own site and exposure information. A plan
   cannot supply that information for a declared measurement. Keep the endpoint, units, threshold
   source, calibration, method axes, fresh-site premise and explicit reason for each absent reading.
2. **FW-82.02** uses that library and the same bounded bytes for calculation and receipt. Keep the
   single withdrawal, finite roster and hypothetical population law separate. Explain first, terminal
   and persistent outcomes with the horizon and inspection schedule. Retain no-authority labels in
   every view. Never infer tack from modulus or friction or fit a lifetime to the inspected count.
3. **FW-82.03** independently integrates positive force and compares cases at every calibration corner.
   Replay the four histories for the exposed two-coupon control. Show why the dry result is decisive
   only for the terminal query across all wet classifications. Test a repeated probe site, a discarded
   coupon, an omitted missing visit, a unit substitution, a hidden file change and a population claim.
4. **FW-82.04** repeats the examples, staged commands, service-life refusal, schema, generated help
   and replay at one revision. Keep the M2 durability route in the annex. The separate paired transfer
   study, adhesion model, service-life restrictions and ADR-128 freezes remain in force.

**How to exercise all four histories.** Keep the incomplete roster as the baseline. For separate
synthetic controls multiply all three authored force profiles in the example by one or two and set
the gain support to [1,1]. Supply a fourth triangle at a fresh B dry site with a 1 or 3 N peak,
the same 2 mm base and 100 mm² area. I reproduced the four count triples by integrating these
triangles. This is an arithmetic control. The native replay remains open. A gain support of [2,2]
would exclude the nominal scale and must be rejected.

### What can the sealed comparisons establish?

The current files can support **descriptive scoring** if the requested records arrive and match. Under
FW-78.09, register eligibility, masks, grouping, target, common loss, weight and order before looking at
any new outcomes. Keep earlier commitments intact. FW-78.07 can show the evidence accumulated under a
qualifying design. FW-78.10 must independently test batch splitting, order, duplicate events and missing
outcomes. An after-the-fact comparison never gains a prospective label.

The 25 quantities include only 12 three-arm comparisons. Ten address direct endpoints and two are
reductions conditional on a model. The 24 pairs include 12 where the registered rules differ. Show
Winkler and weighted interval scores under their own rules. Never subtract them. Evaluating all arms
on a common central interval is descriptive for these bodies. Use one update per eligible dependence
group for each registered comparison. The same author supplying another column cannot, by itself,
provide another independent experiment.

**Set an upper limit before trying to win.** For a new design, use the pinned `fs-eproc` source
at `dca8bbb841e4f1303660983800cd6b8f6343fa16` in FrankenSim. In `crates/fs-eproc/src/lib.rs` see
`BettingEProcess::next_lambda`, `PairwiseRace::observe` and `e_benjamini_hochberg`. The following
calculation concerns evidence **for the model**. Reverse the order to test the opposite direction,
with its own registration.

* Set A to the model and B to the null arm. Let `d = loss_null − loss_model` and fix a positive
  `LossSpan` S with `|d| ≤ S` before observing a group. The directional null requires the conditional
  mean of d given the joint past to be nonpositive. Grouping, release, nonresponse, revisions and
  selection can all break that condition. A common file label cannot establish it.
* The outcome is `x = (1 + d/S)/2`. Evidence starts at 1 and multiplies by `1 + λ(x − ½)` with
  predictable λ in [0,1]. The initial pseudo-observation is ½, hence the first λ is zero. Even a
  perfect first score leaves evidence at 1. With n ≥ 1 groups the maximum is `(3/2)^(n−1)`.
  For one prespecified test at 5%, eight perfect groups give 17.09 and nine give 25.63 against 20.
* At a valid common stopping time use the **current** e-values. For exploratory e-BH, take the largest
  rank k with the k-th largest value at least `m/(0.05 k)`. Holding all 24 hypotheses in an example
  family would require 480 for a lone discovery. Even the upper bound first reaches that at group 17.
  Keep the registered family intact, including missing and losing arms. Never combine peak values,
  take the union over looks, or use this list for promotion. Promotion requires its own anchored
  holdout and familywise error control under §10.5 and G-CLM-80.

**The registered shapes constrain the best possible score.** This diagnostic uses no observations.
For all 24 pairs, extract the common central 90% interval [l,h] or the 0.05 and 0.95 grid points.
For this comparison alone, set `L(y) = h − l + 20 max(l − y, 0, y − h)`. The two losses are affine
between sorted endpoints, with equal slopes outside. Thus the maximum absolute difference S occurs
at one of four endpoints. All 24 spans were positive. With exact decimals, checking each endpoint,
each intervening midpoint and two exterior points gave 216 checks. This bounds **differences** even
when the separate losses have no finite global upper bound.

For a hypothetical later step let `r = max(0, max_y d(y)/S)`. Its factor is at most `1 + r/2`.
Only 13 of 24 pairs permit 1.5. For Vevere melting onset against NULL-1, `r = 15469/212551`.
Even if every new group had this same geometry and the most favourable outcome, reaching 20 would
take at least 85 distinct eligible groups including the first. That is a necessary count in a
hypothetical design. It gives neither power nor a recruitment target.

Both nulls also face the **same observation**. Maximize `min(d₀/S₀, d₁/S₁)` at the union of endpoints
and interior line crossings. All 12 have some favourable value over the real line. Only Palle's DMA
glass transition and Serrano's DSC enthalpy reach 1 against both. For Palle sol fraction the separate
maxima are each 1, yet the common maximum is `150383/1672243 ≈ 0.08993`. An exact check included 19
interior crossings and 12,012 rational probes using a second loss expression. Restricting the possible
observation range can only reduce these maxima for fixed S. Use the result to decide whether to pursue
a **future** comparison. Never change a sealed arm, choose a span after observation or count the
diagnostic as a registered test.

**Could a different bet salvage one observation?** FW-78.07 comment 2502 suggested a stronger
one-step bound. I checked it independently. Write G for the greatest gain and L for the magnitude
of the greatest loss. Each is strictly positive in all 24 diagnostic comparisons. If the null admits
**every** distribution with nonpositive mean gain, the distribution putting probability L/(G+L) on G
and G/(G+L) on −L has mean zero. Any nonnegative e-value with null expectation at most one must
therefore be at most `1 + G/L` at G. Replacing G in the construction by any smaller positive gain
only lowers the bound. At a nonpositive gain the point mass itself is a null distribution.

The highest bound was `53681645/2695438 ≈ 19.916` for Palle's glass transition against NULL-1.
The lowest was `228020/212551 ≈ 1.073` for Vevere's melting onset against NULL-1. The extrema
survived restricting the inputs to nonnegative values and sol fraction to [0,1]. Under identical
geometry and the conditional mean null at each step, multiplying these generous one-step maxima
gives lower limits of two through 43 groups to reach 20. The particular pinned procedure needs
more. Do not assume a smaller error model to obtain a favourable threshold. These limits apply to
the stated loss, supports and null class, without a claim of power.

**What to build first.** Keep FW-78.04's descriptive score. FW-78.11 must verify the roster, time
order and score bounds **before** an update. A joint roster connects each event and specimen to
its source group. Separate lists of allowed specimens and groups permit the same specimen to earn
credit in nine places. FW-78.07 and .10 can use synthetic controls now. Keep the two fixed ¾ bets in
the development checker separate from the adaptive pinned test. A prospective real comparison requires
a new eligible design and sufficient distinct groups. All 42 historical bodies stay unchanged.

**A reproducible test of the stopping rule.** I independently evaluated the pinned equations with
fair signs of `d/S` under the null. This is a synthetic check of the proposed acceptance test.

| Paths | Ever at least 20 | At least 20 at the end |
|---|---:|---:|
| All 65,536 ordered sign sequences of length 16 | 487 | 156 |
| 10,000 seeded sequences of length 256 | 260 | 12 |

For j past signs of which w were positive, use mean (w + ½)/(j + 1) and variance
`max(0.0001, (4w(j−w) + j) / (4(j+1)²))`. Divide the mean excess over ½ by that variance and limit
the bet to [0,1]. The exact rational product and a separate log implementation agreed on **every
first crossing** in the shorter test. The first possible crossing was group nine.

For the longer test use NumPy `PCG64(7807).random_raw(40000)`, four words per stream, low bit first,
1 for a positive sign. The one-sided check specified before running rejects at 570 crossings, the
first count with upper binomial tail at most 0.001 for 10,000 independent streams at 5%. It passed.
That cutoff tests the simulation. FW-78.07 and .10 must also reproduce the actual stream results
and distinguish current evidence from a previous crossing. The first-crossing indices, one-based
or zero for no crossing, as little-endian unsigned 16-bit integers have SHA-256
`b8068041e4bce9577a59bbc6110c0441e703a13aad75b91dc8f3d5bd628c8e5f`.
The local advance record is `mem_01MAGFY4BZE5AVEZT9FVTM7YXT`. No native parity, validity for a
new population or empirical win follows from these controls.

### Keep the calibration current

FW-60.07 compares the chosen [registry](../../crates/fchem-vv/fchem-gate-tolerances.toml) with
the actual gate and arm identifiers. Require a reason for missing, renamed, superseded and out-of-phase
cases. FW-60.08 checks the historical [46 of 47 result](REALITY_CHECK_2026-12-22.md#do-the-tests-still-cover-todays-gates)
and the refreshed inventory. Vary each of the two G-DATA-15 recipes at least 1,000 ways without
changing the chemistry. Check the exact outputs and nominal brackets, retain changing file digests
and catch planted order dependence and numerical drift. Check the numerical G-DATA-04 floor and
honest-residual evidence for the closed forms and the separate propriety arm at their applicable phase.

FW-60.06 retains the six historical null-test records through FW-60.02. It requires the new cases,
FW-60.03's remaining scopes and a reconciliation of timeouts, overlaps, unviable changes and written
equivalence proofs. Keep the published convention and show the conservative sensitivity alongside
it. This is calibration work. It adds no new §37.5 exit condition and cannot substitute for BD-137.

### Can the released commands answer the published questions?

**First prove the staged version.** FW-51.09 and FW-76.06 now require the complete inventory, the
six-step first session and the [catalogue controls](REALITY_CHECK_2026-12-22.md#what-changed-in-the-next-commit)
on a verified read-only export, with an empty home and separate output. For FW-76.07, reconcile the
[reviewed examples](../../annex/README.md) with both driver modes. Check each removal, repetition
and within-group reordering independently of the count. Keep all 16 annex examples at `216f64a0`.
A check of an older inventory does not establish coverage for a changed release.

* Cross-check each lookup against the sealed source and FW-50. Preserve the distinction between
  measurements and author inferences, including the pure PCM exception. Keep unstated spreads absent.
  Test denied publication, edits to the pack, altered output, summaries and saved answers. Give the
  operator enough information to trace which model underlies each of the 28 indirect quantities.
* For `compare index`, pin whether the lots are shared and whether the dose stays fixed after an
  assay. Changing the assay in a `from_index` recipe changes the commanded dose. Compare the
  range, the proposed measurements and a witness to any claimed ambiguity. For `compare sol`
  challenge the cure and functionality inputs. Run the [independent checks](FW-51/compare_oracle.py)
  and the executable at the same revision. Include a changed endpoint and a false authority claim.

**Move each command when its dependencies open.** FW-51.02 now depends on the route decision in
FW-51.12 as well as the session proof. FW-51.03 requires the BD-080 client, with BD-081 still owning
the later lifecycle work. FW-51.04 must retain the annex [plateau controls](../../annex/fchem-rung-network/src/plateau.rs)
that already reject a command as a measured reference. Exercise the scheduled network and meso routes
at their respective milestones. FW-51.06 executes both journeys with the worker. FW-51.07 requires
evidence for all eleven siblings. A clean staged transcript cannot establish the worker round trip.

### M0 intake and release checks

* FW-79.16 joins sparse ready records by ID before assigning a lane. FW-79.17 preserves the workload
  alarm across dates and handles its support restriction. FW-79.18 checks both through the real reporting
  interface, with a separate operational count of ready engineering work. Keep the nine-parent series
  comparable with its own baseline when new forward children enter the wider lane. For the fixed 0.03
  bet, the next increment has to be bounded below by −100/3 **before** the day begins. If that cannot
  be proved, suppress the alarm and report the counts. A clipped negative factor cannot repair the bet.
  Changing the bet requires a separately identified rule. Never select the rule on the test window.
  The [later tests](REALITY_CHECK_2026-12-22.md#which-findings-survived-changes-in-the-checkout) show
  the earlier ready-list and daily support failures corrected in the working tree. FW-79.19 and .20
  check a separate fault when earlier membership changes. The 04:18 UTC recheck passed. Reconstruct
  the saved days on the supplied snapshot before continuing, including the policy and population.
  One calculation or any partition of those days must yield the same digest. If history cannot be
  verified, keep the raw report available
  and explain how to replay. Never attach a prior alarm to a different population.
* For the public site, `fc-bd-001-glhim` binds the delivered page to its actual binary, full digest,
  [build manifest](../../web/src/wasm-manifest.json) and checker details under an identified release.
  `fc-bd-001-mc011` challenges that decision through the browser and raw ABI on old, current and mixed
  page and module pairs in both cache states. Run the [14 probes](REALITY_CHECK_2026-12-22.md#reproduction).
  Distinguish a coherent other release from an unknown release, a changed receipt and changed arithmetic.
  Both filenames matched their modules in the sample. Only the preview matched the reviewed digest.
  Preserve the prepublication checks. A preview cannot certify a deployment. Never publish as a test.
* FW-76.12 adds a host-specific check to the staged command matrix. A Linux worker's successful build
  alone cannot establish that an Apple silicon user can run the binary. Record the actual architecture,
  toolchain, linked dependencies and matching source. Run the documented first session and all golden
  questions on that host. Track any differing digit or refusal and challenge parity by changing a known
  answer. Keep this distinct from the scheduled aarch64 CI lane and the M1 release.

* FW-76.06 must reconcile the executed error paths with the [staged proposals](../../annex/fchem-cli/CONTRACT.md#codes-that-are-not-in-the-catalogue-yet).
  Check malformed input, internal failure, an uncatalogued pack rule and a red journey with no stage
  code. Retain the BD-141.02 catalogue decision before any move to the main workspace. For all verbs
  require a real failing control alongside the successful example. A schema match alone is insufficient.

## From an engineering exit to a scientific result

Use the [goal and scenario checklist](REALITY_CHECK_2026-12-22.md#vision-checklist) for the individual
owners. The work below connects their outputs. Each row inherits the phase entry gates and §51 consequences.
The [phase register](../../plan/spec/phase_tables.toml) controls if a date or a fallback differs.

| When eligible | Assemble and test | If the decisive evidence is absent |
|---|---|---|
| M0 identity, claims and evidence | Replay ordered histories, method re-keying, exact formula and mass arithmetic, second checker, restrictions on grants, curation and licence failures. Bind all named tests to the candidate. | Leave unsupported rows ungated. Preserve the no-authority result and all rejected rows in the denominator. |
| M1 product and runtime | Join worker schema, admitted law set, streaming, cancel and drain, deterministic replay, budget enforcement and ledger. Run protocol cards on known answers, out-of-range requests, nulls and foils through the gym, CLI and daemon. Time cold and warm use, verify the eligible package routes, re-run the three journeys. | Refuse unavailable worker stages. Keep probe timings and cooperative runs separate from qualification. Refuse optimisation if the hostile set can fool the judge. |
| M1–M2 flagships | Separate early heat flow from sustained uptake. Verify recharge on the matched history, compress only in the admitted strain range, and test DMA fit validity, trace provenance, tack and aging for the coating. Compare group contribution, simpler nulls and network predictions on the same eligible data. Add a third journey without a new branch in core code. | Rank only where allowed. Show an explicit measurement plan for missing calibration, missing protocol or service life. Keep the three ADR-128 freezes unless the scope is formally revised. |
| M2 measurements and process | Require independent, purpose-cleared returns, duplicate detection, group-level scoring, the shadow lab round trip and the replayable ledger. Bind process changes to balances, actual state and uncertainty. Compare each predicted state to a formulation-only baseline on at least five withheld route clusters. | A route without evidence remains a command. An unsupported process slot stays a seed prior. Keep model output outside the measured corpus. |
| M2–M4 coupled choice | BD-306, BD-309 and BD-311 freeze the family, split, budget, endpoints, utility and scoring. Require G-RUNG-140 and G-GYM-40 with the same components run separately. Measure held-out decision quality first, then prospective improvement or fewer assays for an equally correct decision. | File the data shortfall or failed comparison. The engineering scorecard can stand alone. No transfer of a useful endpoint to its mechanism. |
| M3–M4 extensions | At equal inventory compare architectures. Check scoped feasibility and restoration, disagreement-based experiment choice, inference against simpler models, precursor sourcing, costs versus acceptance, qualified sensory transfer and no-transfer controls. Link each visual view to a sealed snapshot. Challenge the combined system on withheld episodes. | Apply each of G-RUNG-42, G-ID-40, G-CLM-40 and G-GYM-41–46 independently. Preserve narrow successes without promoting unsupported uses. |
| M5–M6 checkpoint forecasts | Score independent exposure histories by the registered horizon, censoring and dependence policy. Retain all missing and failed cases and the no-transfer result. | [ADR-126](../adr/ADR-126-month6-open-own-defaults.md) supplies no funded DUR4 design. Refuse extrapolated lifetime. A technical success cannot backdate an enrollment. |

Keep the owner's [structure-to-phase work](FW-73/CHARTER.md) separate. The next useful physical discriminator
for J-A is melting and freezing on the intended capsule lot, with transition width, fusion heat and supercooling,
then heat flow through the actual layer. This identifies material inputs. It cannot test a structure-only
forecast if those same inputs were given to the solver. For that question, use an unexposed and eligible
system, a logged Hamiltonian, solid forms and liquid sampling, independent numerical convergence checks
and a frozen joint score before acquiring any target value. Retain failed and incomplete forecasts. No
laboratory action follows from this plan.

## Bridge plan, 2026-12-22

Companion to [the reality check of 22 December](REALITY_CHECK_2026-12-22.md). That review found that the staged `fchem`
command works and nothing else in the product does; that 0 of 29 M0 gates hold at `6de94b56`; that no one has compiled
HEAD since the 20 December work landed; and that effort goes mostly to research and to checking the website. This plan
closes those gaps in order. It is revised in place; the last section records what each revision changed.

The plan's own rules stay as they are. Nothing here loosens a gate, skips a receipt, mints authority or moves an M1
crate ahead of G-WEDGE-00 (KILL-PORT-02). Where a step needs the owner, it says so and gives a fail-closed default.

## 1. Goal and dates

M0 runs for months 0–2 from the first commit on 2026-11-28 (§54.2), so its window ends on **2027-01-28**. By then:

| # | Target | Measured by | Baseline (22 Dec) |
|---|---|---|---|
| T1 | HEAD compiles and every suite passes at one named revision | FW-74.02's `candidate_tests.jsonl` | not run since 20 Dec |
| T2 | G-WEDGE-00 holds with every M0 gate receipt valid at one candidate | `xtask check-gates --strict-m0 --target-rev <sha>` | 0 of 29 met; 0 of 26 receipts valid |
| T3 | The M0 exit chain shrinks every week | weekly arrivals and closures (FW-79.05) | +28 arrived, 21 closed in 7 days; 71 open |
| T4 | The staged `fchem` moves into the workspace by a mechanical step | FW-76 close-out | 13 `#[path]` includes; no passport, schema or robot-docs |
| T5 | One research result runs as a Rust verb with a typed claim | FW-77 close-out | 0 |
| T6 | Forecasts for the three requested datasets are sealed before any reply | FW-78.03 commit time vs BD-561 log | none written; emails unsent |
| T7 | The owner sees each week where effort went, by plan lane | FW-79.05 report | estimated by title keywords, ±10 points |
| T8 | `br ready` always holds a product or M0-exit bead | FW-79.06 | 0 of 14 |

## 2. Baseline, measured on 22 December

These numbers set the design. Each comes from a command recorded in the reality check or below.

**Receipts go void within hours.** Between 15 and 22 December `origin/main` took 299 commits. 103 of them changed a file
that at least one gate declares in `registries/gate_inputs.toml`. Counted per gate, the median gate saw 59 voiding commits
in the week, so its receipt lived about 2.8 hours on average. The two broadest gates (G-VV-CGR-01 and -02, which declare
all of `crates/` and `registries/`) saw 103; the narrowest (G-VV-CG4-01 and -05) saw 9.

**What voids them.** By top-level path, the voiding commits touched `xtask/tests` (30), `xtask/src` (27),
`crates/fchem-vv` (21), `crates/fchem-formulation` (14), `crates/fchem-claim` (11), `crates/fchem-packs` (11),
`crates/fchem-formula` (10), `crates/fchem-elements` (10) and `crates/fchem-molgraph` (9). Only 5 touched
`fchem-claims.json` or `crates/fchem-vv/fchem-gate-tolerances.toml`, although all 34 gates declare both. So the shared
policy files are not the main cause; package-wide `source:` declarations are.

**The registry is coarser than the plan.** §49.3 rule 2 says a reusable receipt's digest covers "sources (from cargo
dep-info)". The registry instead declares whole package directories (`source:crates/fchem-formula/`), so a change to any
test, example or document in that package voids every gate that compiles it. Excluding `tests/`, `examples/`, `benches/`
and Markdown from the package declarations would have cut the week's gate-void count from 2,023 to 1,401 (−31%) and
raised the median receipt life from 2.8 to 4.5 hours. That is an upper bound on the gain from dep-info precision,
because each gate does compile its own test file.

**Quiet windows exist.** The 103 voiding commits are bursty. Their longest gaps last week were 20.3, 14.0, 13.5, 12.1, 11.4
and 8.9 hours. If refreshing all receipts takes p hours, the share of the week in which an immediate refresh would have left
every receipt valid was 0.84 for p = 0.5, 0.73 for p = 1, 0.59 for p = 2, 0.40 for p = 4 and 0.21 for p = 8. So the size of
p decides whether the refresh needs a freeze at all. Nobody knows p: receipts record no run time. (Section 11.1 later
found that this holds only for a refresh run from the shared tree; one run from a pinned export cannot be voided.)

**p matters more than precision.** What counts for an exit is every gate valid at once, so the union of all declared
inputs decides the windows. Narrowing sources alone (dep-info) cut the week's union-voiding commits from 103 to 98; dropping
the two whole-tree declarations of G-VV-CGR-01 and -02 alone cut them to 95; both together cut them to 68 and raised the
all-green share from 0.40 to 0.51 at p = 4 and from 0.21 to 0.30 at p = 8. A voiding commit voids about 20 gates on average
(2,023 gate-voids over 103 commits), so rerunning only the voided gates saves little. Running gates in parallel saves
most: p falls from the sum of gate times towards the longest one.

**Measured, so dropped.** Digesting only the rows of `fchem-claims.json` and the tolerance tables each gate reads would
have saved at most 5 of 103 voiding commits. It is not in this plan.

**The M0 chain grows.** The nine M0-exit epics (BD-027, 062, 063, 068, 069, 074, 075, 561, 603) hold 71 open non-epic
beads. 28 arrived and 21 closed between 15 and 22 December. While arrivals exceed closures the chain has no finish date.
None of the 71 carries an estimate, so no critical-path schedule can be computed from the tracker. `xtask plan schedule`
computes one (optimistic makespan 138 hours) from the plan's typed spec, starting at BD-001, and ignores what is closed.

**Capacity.** `sbh check --need 20G` fails (232 GiB free, fixed floor about 300 GiB), so no agent builds. rch had 17 of
20 workers healthy, 91 jobs queued and a 22% success rate over its last 100 builds across all projects. The last
incremental build-time record is 41.7 s at `6d029021` on 10 December; KILL-WEDGE-01 fires above 90 s.

**The ready queue.** `br ready` held 14 beads: 8 research, 3 owner decisions, 1 owner action, 1 data curation and 1
admission bug. None was product work.

## 3. Goal coverage

Rule: every plan goal is either in this bridge, covered by an existing bead before M1, or planned for a later milestone.

| Goals | Status (21–22 Dec) | Where it is handled |
|---|---|---|
| GOAL-01 claims, -02 authority, -03 identity, -10 database, -12 licence firewall, -13 gauntlet, -14 resource limits, -16 flagships as data, -17 suite use, -43 infeasibility | PARTIAL | M0 chain (W3, W5) and its existing beads |
| GOAL-15 agent surface | STAGED (command runs; no daemon, MCP or passport) | W6 (FW-76) here; daemon and MCP at M1 (BD-108, BD-112) |
| GOAL-04 ladder, -05 continuum, -06 instruments, -08 design, -09 curve analysis, -11 durability, -40 process | STAGED | W6 and W7 make the staged verbs library-first; promotion at M1 |
| GOAL-07 gym, -41, -42, -44 to -49 | none found | later milestones; W8 writes forecasts in the gym's §10.1 shape so M1 imports them |
| The research aim in AGENTS.md (structure to phase behaviour) | no plan goal | FW-73.04 charter; W7 turns its first result into a verb |

## 4. Workstreams

### W1. Build capacity (FW-79)

**Gap.** No build can run, so FW-74.02, the receipt refresh, BD-027.07, BD-069.05 and every product test wait.

**Status, 22 December 07:14Z.** The owner answered FW-79.01: "Yes, allow those remote-only tests and checks". Plain
`cargo test` and `cargo check` through the rch shim with `RCH_REQUIRE_REMOTE=1` may run while at least 100 GiB is free.
Not covered: Clippy, local builds, cleanup, and possibly the gate refresh, which runs `activate_gates.py` on a worker
rather than through the shim. FW-79.10 asks about the refresh (default: it waits for `sbh check`). Beads whose Done-when
includes Clippy record it as pending until it is allowed. The ruling also excludes building a binary and bringing it
back, so anything that runs `fchem` (golden capture, the end-to-end steps, Rust model runs for forecasts) runs inside
`cargo test` through `CARGO_BIN_EXE_fchem`, as the staged CLI's tests already do, and returns its results as log lines.
FW-79.11 moves idle folders, verified and without deletions, until `sbh check` passes.

**Steps.**
1. Owner ruling FW-79.01: rch-remote `cargo test` and `cargo check` with `RCH_REQUIRE_REMOTE=1` may run while at least
   100 GiB is free. Default if unanswered by 2026-12-29: agents keep waiting.
2. Owner action: thin Time Machine local snapshots and move idle folders under the 2026-12-21 approval.
3. FW-79.04: one day of this project's rch job outcomes, without worker names; fix the top cause on our side.

**Exit.** A build is running, or the owner has ruled no.

### W2. HEAD integrity after the landing (FW-74.02, FW-79.07, FW-79.03)

**Gap.** The 20 December work was never compiled. Five bug beads exist against it, and `verify` fails on their parent
edges. Two empty root files and 212 untracked images sit in the shared tree.

**Steps.** FW-74.02 compiles and tests all 18 packages at one revision; the five bug beads land; FW-79.07 removes the
parent edges; FW-79.03 asks the owner about the stray files (default: leave them).

**Exit.** `candidate_tests.jsonl` shows every package passing at one revision, and `verify` passes. The `verify` half
was met on 22 December: the parent edges were removed at `cfffb254` (FW-79.07, closed).

### W3. M0 exit at one candidate (FW-74)

**Gap.** Every M0 gate must hold at one revision, receipts last hours, and the refresh time p is unknown.

**Design: a snapshot refresh. Pin one revision, run everything there from an export, and after fixes repeat at a new
pinned revision; freeze only what cannot run from an export** (section 11, A2).
1. **Measure p first.** BD-063.11's next refresh records each gate's wall time, queue wait and outcome. FW-75.01 makes
   that permanent.
2. **Cut p.** Run gates as separate rch jobs (each within RULE 1.1), not one after another (FW-75.05). p then tends to the
   longest gate plus queue wait.
3. **Pin the revision.** `git archive` the candidate r into `$BUILD_SSD` (an export has no `.git` and cannot commit, so
   it is neither a worktree nor a clone) and run every gate there with `FCHEM_GIT_REV` set, together with the other
   inputs `exit_record.py` names (merge-lane log, `tests.json`, `loc.json`, journey receipts). Commits landing meanwhile
   change nothing: every receipt names r, and the exit record (BD-075) counts a gate only when its receipt names the
   candidate.
4. **Check at the candidate, not at HEAD.** `check-gates` computes digests from the tree it runs in, so it runs in the
   export with `--target-rev r --receipt-store DIR`. `activate_gates.py record --apply` and `exit_record.py draft r` run
   in the shared checkout: both need `.git`, and both read r's own files through Git, so later edits there do not
   matter.
5. **On failure, fix and repeat.** Each failing gate gets a bug bead, staffed first. When the fixes land, the next attempt
   pins the newest revision containing them and reruns everything, because the record takes no receipt from another
   revision. FW-79.13 asks the owner whether the record should accept a receipt whose digest matches the candidate, as
   INV-WEDGE-04 allows (default no). If yes, the keeper's green frontier (FW-75.04) can pick a candidate without a
   rerun.
6. **Freeze only what cannot run from an export.** FW-74.01's freeze, the quiet-start table (section 11, A3) and the
   gate order of section 10.2 apply only to a gate that must run from the shared tree.
7. **Commit once.** Receipts stay in the out-of-tree store (`docs/delivery/FW-75/store/` is not a declared input) until an
   attempt passes; then the receipts and the record go into one commit at whatever HEAD is then. INV-WEDGE-04: committing
   a receipt does not stale it, and the record names r.

**Other steps.** Staff BD-027.13, .15, .07 and .08 as they unblock; BD-069.05 re-measures the incremental build;
BD-561.05 (the owner sends three emails); BD-062, BD-068, BD-603, BD-074 and BD-075 in their order.

**Exit.** `check-gates --strict-m0 --target-rev <candidate>` passes in the candidate's export, and `exit_record.py draft`
for it has no stale line.

### W4. Receipts that survive unrelated edits (FW-75, new)

**Gap.** Nobody knows p. Gates run one after another. Package-wide declarations are coarser than the plan's dep-info
rule, and two gates declare the whole tree. No tool tells an agent which receipts a change voids, or which revision is
currently all green.

**Steps, in order of expected effect on the all-green share.**
1. FW-75.01: record each gate's wall time, queue wait and outcome in `activate_gates.py`'s activation record
   (`docs/delivery/records/` is not a declared input, so this can land at any time), and summarise p per refresh.
2. FW-75.05: run the refresh as one rch job per gate, at most k at once (k from FW-79.04's fleet record), writing
   receipts to the out-of-tree store; p becomes the longest gate plus queue wait.
3. FW-75.04: the keeper and green frontier: after each push, compute each receipt's freshness at the new revision by
   digest, rerun voided gates when capacity allows, and publish the newest all-fresh revision.
4. FW-75.06: audit what G-VV-CGR-01 and -02 actually read. If they read less than all of `crates/` and `registries/`,
   propose the narrower declaration as a plan-conformant change (§49.3 rule 2: a gate that reads outside its declared set
   is ineligible for reuse, so a narrower set must be proven by a read trace, never assumed). The traces exist:
   `activate_gates.py run` captures each gate's test reads under strace, and dep-info gives its compile-time reads.
5. FW-75.02: derive each gate's `source:` file set from cargo dep-info, as §49.3 rule 2 says; keep the declared set as
   the outer bound and refuse reuse when dep-info names a file outside it.
6. FW-75.03: a pre-push check that lists the receipts a change will void (FW-74.01's `receipts` mode, made a command).
7. FW-75.08 (closed on 22 December by a peer): a deterministic simulator of refresh policies on the recorded commit
   stream, with invariants checked on every step, and the quiet-start table (section 11, A3 and A4). Since section 11.1
   it serves only a gate that cannot run from an export.

Steps 2 to 6 edit `xtask/` (a declared input of 11 gates) or the registry, so they land between refreshes, never during
one. Step 2 is on the exit path. Steps 3, 4 and 5 make digest reuse cheaper and safer for `check-gates` and for agents'
pre-push checks, but the exit record counts only receipts run at the candidate (section 11.1), so they shorten the exit
only if FW-79.13 rules that digest matches count. Steps 4 and 5 complement each other (section 11.7), so their effect is measured together.
Steps 4 and 5 change what a digest covers. They need an independent review (the §54.16 resource table lists "Code and gate changes that require independent review") and planted tests showing
that every read input still voids its receipt.

**Exit.** p measured; the all-green share over a week, computed by the keeper, at least 0.6 (baseline estimate 0.40 at
p = 4 hours); no gate loses a read input from its digest (planted-input tests).

### W5. M0 exit flow (FW-80, new)

**Gap.** The chain grows by 7 a week and has no estimates.

**What the numbers require.** 37 days remain from 22 December to 28 January. With 71 open beads, arrivals of 4 a day
and closures of 3 a day, the chain empties by 28 January only if closures reach about 6 a day (71 = (μ − 4) × 37 gives
μ ≈ 5.9), or arrivals fall to about 1 a day at today's closure rate (λ = 3 − 71/37 ≈ 1.1). Cutting the chain to the
beads the exit needs lowers both numbers. Counts are not the whole story: BD-027.12 → .13 → .15 → .07 → .08 is strictly
serial, so its own durations set a floor.

**Steps.**
1. FW-80.01: classify each of the 71 open beads as exit-required (cites a §54.2 acceptance row or a G-WEDGE-00 row) or
   not, from its body. Propose moving the others out of the exit path; the owner approves in one batch.
2. FW-80.02: give every exit-required bead a three-point estimate (least, likely, most, in hours) with its basis, and put
   the likely value in `estimated_minutes`. Calibrate estimates against closed beads (section 11, B1): once ready, the
   median bead took 0.9 times its estimate and the 80th percentile 4.0 times.
3. FW-80.03: let `xtask plan schedule` read closed state from the tracker, so it schedules remaining work only, and
   report the probability of finishing by 28 January from calibrated durations (sections 10.4 and 11), with a staffing
   order: ready beads by criticality index divided by calibrated duration.
4. FW-80.04: an intake rule: a new bead under an M0-exit epic states which exit row it serves, or goes elsewhere.

**Exit.** Closures exceed arrivals for two consecutive weeks, and a remaining-work schedule with a finish probability
exists.

### W6. Staged `fchem` ready to move (FW-76)

**Gap.** About 17,000 lines of user-facing logic sit in `examples/`. Output has no Claim Passport, no per-verb schema and
no robot-docs; there is no `fchem journey run`.

**Steps.**
1. FW-76.01 moves annex example logic into libraries. Golden payloads are recorded first and compared byte for byte
   after, so the move cannot change a result.
2. FW-76.02 moves the M0-crate examples after the refresh (they are declared gate inputs).
3. FW-76.03 adds the passport. `authority.admitted` is a type that can only be empty in `annex/`, so a staged verb cannot
   print admitted authority even by mistake.
4. FW-76.04 adds per-verb schemas and an executed robot-docs page generated from the verb registry and §29.6.
5. FW-76.05 adds `fchem journey run`, giving receipts with the same digest as `cargo xtask journey run`.
6. FW-76.07 adds `annex/fchem-cli/scripts/e2e.sh`: every verb's documented invocation, every refusal path a test reaches,
   and the README Try it commands, in a clean `HOME`, with one §56.0 JSON line per step and a summary table. It is the
   test FW-51.09's clean-session check runs.
7. FW-76.08 maps every staged `fchem_*` import to its M1 route. §44.2 row 27 gives `fchem-cli` two fchem dependencies,
   `gym` and `runtime`, but the staged command imports nine M0 crates and three annex crates directly, and FW-76.05
   and FW-78.04 would add `fchem-vv`. Without the map, T4's "mechanical move" is not true.

**Exit.** No `#[path]` include into `examples/`; every verb has a passport, schema and executed example; `e2e.sh` passes.

### W7. Research into the product (FW-77)

**Steps.**
1. FW-77.01 `fchem screen melting`: the frozen neighbour rule, `Estimated`, refusing outside its families. Each answer
   carries an interval whose coverage is stated by family from the rule's own held-out errors (FW-77.04, method notes),
   labelled HYPOTHESIS until scored on structures the rule has not seen.
2. FW-77.02 `fchem decide touch`: the J-A comparisons with tri-state verdicts (`Satisfied`, `Violated`,
   `Indeterminate`) and the inputs that flip them.
3. FW-77.04: the coverage statement for FW-77.01, computed per family, with its assumptions written out, plus an
   interval weighted by chain-length distance whose coverage degrades by a named term rather than failing silently at
   the chain ends (section 11, D1).
4. FW-79.02 asks the owner to cap research at one agent until G-WEDGE-00 (default: no change).

**Exit.** Both verbs match the Python oracles on every recorded case; every melting answer states its interval and the
coverage claim behind it, or refuses.

### W8. Data path and sealed forecasts (FW-78)

**Steps.**
1. BD-561.05: the owner sends the three approved emails.
2. FW-78.01 inventories what each dataset would contain, the model that could forecast each quantity, prior exposure,
   and the decision each quantity informs (if any).
3. FW-78.02 writes forecasts in the §10.1 shape with NULL-0 and NULL-1 companions.
4. FW-78.03 seals them on `main` before any reply; the label is "Estimated, sealed-scored (unwitnessed)" (§27.3).
5. FW-78.04 adds `fchem score` over `fchem_vv::gauntlet::scores`, refusing a rule that is not proper for the
   representation.
6. FW-78.06 ranks the leads by the expected value of their data for the decision it informs (method notes), so
   follow-ups go first where the answer could change a choice. A lead that informs no decision scores zero and says so.
7. FW-78.07: score sequentially as batches arrive, with an anytime-valid comparison against the null arms, so an early
   look at partial data cannot inflate the result (method notes). Across all comparisons, claim a success only through
   e-BH, which controls the false discovery rate under any dependence (section 11, C2).
8. FW-79.09 asks the owner whether follow-ups may ask authors to send file digests before files (§27.3's BlindedArchive
   mode). That strengthens the record's ordering, though it still mints no authority before UA-16. Default: no.
9. FW-78.08: an append-only Merkle log over the sealed forecasts, with tree heads committed to `main` and consistency
   proofs between heads, so a later reader can check that no sealed forecast was changed or dropped (section 11, C1). It
   mints no authority and leaves the label unchanged; ordering against data arrival still waits for UA-16.

**Exit.** The seal predates every logged reply; the scorer refuses improper rules and reports anytime-valid results.

### W9. Steering (FW-79)

**Steps.** FW-79.05 weekly closures, arrivals and ready counts by lane from the bead hierarchy; FW-79.06 a ready-queue
supply check; the reality check repeats weekly until G-WEDGE-00, using FW-79.05's numbers.

### W10. Documentation (BD-074.05, FW-51.09)

README says `fchem-cli` does not exist while Try it builds it, and links the 21 December review. BD-074.05 has the
comment. FW-51.09 runs the first-session commands in a clean shell.

## 5. Order and dates

| Week | Must happen | Depends on |
|---|---|---|
| 22–28 Dec | FW-79.01 and FW-79.09 rulings; FW-74.02 compile and test; five bug beads land; FW-79.07; FW-80.01 classification; FW-78.01–03 sealed (needs no build); FW-75.01 in the runner; FW-76.01, .03, .05, .07 and FW-77.02 start in `annex/` | W1 for anything compiled |
| 29 Dec–4 Jan | BD-027.13 and .15; first refresh with p measured; FW-80.02 estimates and FW-80.03 finish probability; FW-76.04; FW-78.06 lead ranking; FW-78.08 forecast log; FW-79.13 ruling | FW-74.02 green (the log and the ruling need no build) |
| 5–11 Jan | BD-027.07 CI; FW-75.05 parallel refresh into the store; FW-74.04's first snapshot attempt (a dry run); FW-75.04 keeper in shadow; FW-77.04 and FW-77.01 | p known |
| 12–18 Jan | BD-027.08; remaining M0 chain; FW-75.06 and FW-75.02 between refreshes; FW-76.02 after a committed exit bundle or a green frontier | first refresh done |
| 19–28 Jan | G-WEDGE-00 at one candidate; KILL-PORT-02 lifts; FW-51.02 moves `fchem` | T2 |

If T1 has not happened by 2026-12-29, the M0 date is at risk; the reality check of that day says so first.

## 6. What may change during a refresh

With the snapshot refresh (W3, section 11) nothing needs to wait: the run reads a pinned export, and any commit may land
meanwhile. The rest of this section applies only to a gate that must run from the shared tree.

From `registries/gate_inputs.toml`: no gate declares `annex/`. Under `docs/` only five files are declared
(`docs/delivery/BD-555/gate_evidence.json`, `docs/delivery/BD-555/log.jsonl`, `docs/delivery/SINGLE_ISA_BRANCH.md`,
`docs/examples/recipe_foam_balance.toml`, `docs/templates/CONTRACT.md`). Two gates declare all of `crates/` and
`registries/`; 11 declare `xtask/`; 244 declarations point into `data/journeys/`. So W6 and W7 work in `annex/` and new
`docs/delivery/FW-7x/` folders continues during a refresh. FW-76.02, all of W4, and any edit to `crates/`, `xtask/`,
`registries/` or `data/journeys/` waits.

## 7. Risks to this bridge

| Risk | Sign | Response |
|---|---|---|
| No build capacity before January | FW-79.01 unanswered on 29 Dec | The reality check that day reports the M0 date at risk |
| Attempts keep failing | two snapshot attempts in a row with failed gates | a bug bead per failure, staffed first; FW-80.03 forecasts the attempts left |
| A gate cannot run from an export | `record` refuses it, or it reads `.git` | that gate alone runs from the shared tree under FW-74.01's freeze |
| The chain keeps growing | arrivals exceed closures two weeks running | FW-80.04 intake rule; owner moves non-exit beads |
| The bridge adds process instead of product | more W9 beads closed than W6 and W7 beads | stop adding steering beads |
| Sealed forecasts leak | a reply logged before the seal commit | those forecasts are marked `post-access` and excluded |

## 8. What this bridge does not do

It creates no crate, mints no authority, changes no gate's meaning, buys no laboratory time (OPEN-OWN-06), and edits
nothing under `data/journeys/` or `ledger/`.

## 9. Tracker map

| Workstream | Epic | Children |
|---|---|---|
| W2, W3 | FW-74 `fc-bd-001-fw-74-m0-one-candidate-rqvct` | .1 freeze (fallback), .2 compile and test, .3 close-out, .4 snapshot refresh |
| W4 | FW-75 | .1 timing, .2 dep-info, .3 pre-push list, .4 keeper (P2, shadow), .5 parallel refresh, .6 broad-gate audit, .8 simulator (closed), .7 close-out |
| W5 | FW-80 | .1 classify, .2 estimates, .3 remaining-work schedule, .4 intake rule, .5 close-out |
| W6 | FW-76 `fc-bd-001-fw-76-staged-fchem-ready-to-move-library-1blqg` | .1–.5, .7 end-to-end script, .8 dependency routes, .6 close-out |
| W7 | FW-77 `fc-bd-001-fw-77-research-into-the-product-the-neig-iu4mx` | .1, .2, .4 coverage, .3 close-out |
| W8 | FW-78 `fc-bd-001-fw-78-seal-forecasts-for-the-three-reque-px72l` | .1–.4, .6 lead ranking, .7 sequential scoring, .8 forecast log, .5 close-out |
| W1, W2, W3, W9 | FW-79 `fc-bd-001-fw-79-steering-and-capacity-owner-ruling-et617` | .1–.7 (.1 and .7 closed), .9 digest-first ruling, .10 refresh ruling, .11 disk, .12 check on 29 Dec, .13 digest matches in the exit record, .8 close-out |

## 10. Method notes

The math each step relies on, with what it assumes. Each is used only where its assumptions can be checked.

### 10.1 Why the empirical gap distribution, not a Poisson model

Sections 10.1 and 10.2 apply only to a refresh run from the shared tree (section 11.1).


The week's 103 voiding commits over 155.4 hours give a rate of 0.663 an hour. If they arrived as a Poisson process, the
share of time with no voiding commit in the last p hours would be e^(−0.663p): 0.52, 0.27, 0.07 and 0.005 for p = 1, 2,
4 and 8. The measured shares were 0.73, 0.59, 0.40 and 0.21. Commits come in bursts, so quiet windows are nearly six times more
common at p = 4 than a Poisson model says, and 40 times more common at p = 8. The keeper and the window rule therefore use
the measured gap distribution of the last two weeks (a renewal view), recomputed daily, never a fitted rate. Section 11.1
shows the distribution also says when to start: a stretch that has been quiet longer is likelier to stay quiet.

### 10.2 Ordering gates during a freeze

While frozen, an input f costs peers its edit rate r_f (voiding commits a week that touch f) for every hour it stays
reserved. It is released when the last gate declaring it finishes. Treat each input as a zero-length job with weight
r_f that must follow every gate declaring it, and each gate as a job of length p_g and weight 0. Minimising the total
reserved cost is then 1|prec|Σ w_j C_j: weighted completion time under precedence, on one runner. It is NP-hard in
general. Sidney decomposition with Smith's ratio rule gives a 2-approximation (Chekuri and Motwani 1999; Margot,
Queyranne and Wang 2003). With 34 gates the greedy form is enough: repeatedly run the set of remaining gates whose
completion releases the most edit rate per hour of run time. With k parallel runners, list-schedule the same order.
r_f comes from `git log` over the last two weeks; p_g from FW-75.01. `xtask plan schedule --exact` handles up to 10
operations and can check the greedy order on the smallest freezes.

### 10.3 Dep-info as a verifying trace

In the terms of *Build Systems à la Carte* (Mokhov, Mitchell and Peyton Jones, 2018), a reusable receipt is a verifying
trace: it records the hashes of the inputs a gate read, and reuse is sound when every read input is recorded and
unchanged. Cargo's dep-info lists the files `rustc` read at compile time, including `include_str!` targets. It does not
list files a test opens at run time. So FW-75.02 narrows only `source:` entries; `fixture:`, `obligation:`, `policy:` and
data entries stay as declared; and a gate whose dep-info names a file outside its declared set is refused reuse, as
§49.3 rule 2 requires. Early cutoff on compiled artefact hashes is not used: builds are not bit-reproducible across
workers, so it would rarely fire. Run-time reads are already captured: `activate_gates.py run` traces each gate's tests
under strace, and `record` refuses a gate that read outside its declared entry. Dep-info plus that trace is the full
read set, and only the full read set may narrow a declaration.

### 10.4 Finish probability for the M0 chain

Each exit-required bead gets a three-point estimate (a, m, b). Sample durations from the PERT distribution
(mean (a + 4m + b)/6), and, as the primary result since v7, from m times a ratio resampled from closed beads'
ready-to-close times (section 11, B1); list-schedule the dependency graph on the observed number of agents, and repeat 10,000 times with a
fixed seed. Report the probability of finishing by 2027-01-28, the median finish, and each bead's criticality index (the
share of samples in which it lies on the longest path). The beads with the highest index get staffed first. Little's law
(open count = arrival rate × time in system) checks the result against the observed flow: if the simulated finish
needs a closure rate far above the measured 3 a day, the estimates are wrong, not the law.

**Result, 22 December** (`docs/delivery/FW-80/FORECAST_2026-12-22.md`, `planning/tools/m0_finish.py`, seed 8003). The
calibration has 49 closed beads: median ratio 0.75, conformal factor 2.83 at α = 0.2, Kaplan–Meier 80th percentile
4.15 with open beads censored. Owner rulings are left out, because their time is the owner's reply. The blind check put
7 of 10 inside the 80% bound, but only two of the five beads that carried their own work. The graph of 95 rows (the
outstanding code, a retry row for failed candidate attempts at pass probability 0.5, the pin, seven shared runs, the
beads) finishes by 2027-01-28 in every run, with a median of 27 December, and an owner action (BD-561.05, FW-79.10) on
the critical sequence in about six runs in ten. Little's law disagrees: 45 arrivals and 48 closures in 14 days drain
the 71 open beads in 331 days at the net rate. Here the estimates are not what is wrong; the graph leaves out arrivals,
failures beyond the retry row, and runs that cannot start. On 22 December the rch queue put a new test job about 14
hours from its start, and `sbh check` still failed at 5.98% free against 8.06%. So the date depends on one candidate
passing, on arrivals stopping (FW-80.04) and on the two owner actions, more than on agent hours.

### 10.5 Coverage for the neighbour melting screen

The rule's `compare` mode withholds the target before choosing references, so its recorded errors are held-out
errors. Two results give a radius from such errors:

- **Split conformal.** For n absolute errors on a calibration set the model never saw, the ⌈(n + 1)(1 − α)⌉-th smallest
  error is a radius with marginal coverage of at least 1 − α, if the errors are exchangeable.
- **Jackknife+** (Barber, Candès, Ramdas and Tibshirani, 2021). With leave-one-out predictions, where every fitted part
  of the model is refitted without the target, coverage is at least 1 − 2α under exchangeability.

The neighbour rule's two polar constants were fitted on the same panel it is scored on (`NEIGHBOUR.md`: "the two
constants are empirical for the polar series"). So split conformal does not apply directly. FW-77.04 recomputes each
held-out prediction with the constants refitted without the target and states the 1 − 2α jackknife+ bound. It also
reports the split-conformal radius for comparison, labelled as lacking its guarantee.

Calibrate each family separately (Mondrian conformal), because acids and alcohols (MAE 1.45 K, 18 of 20 within 3 K)
and alkanes (MAE 0.78 K and 0.63 K, 11 of 11) have different error scales. With n = 20 and α = 0.1 the quantile is the
19th smallest of 20 errors. With the 11 alkanes, α = 0.1 uses the largest error and α = 0.05 is impossible
(⌈12 × 0.95⌉ = 12 > 11), so the verb refuses that alkane interval.

Exchangeability is doubtful. The two largest acid misses sit at the ends of the chain-length range (C6, 5.03 K; C22,
4.88 K; `docs/lab-notebook/NEGATIVE_RESULTS.toml`), and every panel is already exposed. The statement is therefore
labelled HYPOTHESIS until the rule is scored on structures it has not seen. The rule's existing stress interval covers only input perturbation and omits model error;
the conformal radius is what adds model error. The pinned `fs-eproc` (FD-08 in `franken-stack.lock`) has a
`MondrianConformal` type in its `hardening` module; FW-77.04 uses it if the pin admits use from `annex/`, and otherwise
implements the quantile rule in `annex/` and checks it against `fs-eproc` on the same errors.

### 10.6 Which author to chase first

For a decision d with utility U(d, θ), a prior π(θ) from today's `Estimated` inputs, and a dataset y with likelihood
p(y | θ), the expected value of sample information is EVSI = E_y[max_d E(U(d, θ) | y)] − max_d E(U(d, θ)). It is bounded
above by the expected value of perfect information, EVPI = E_θ[max_d U(d, θ)] − max_d E(U(d, θ)), which is cheap to
compute first: a lead with EVPI near zero cannot change the decision and drops out. Compute both by Monte Carlo, with
FW-77.02's verb as U for J-A. Serrano 2021 and Vevere 2025 would send DSC curves and conductivity data, which bear on
J-A's flipping inputs (melting point and fusion heat). Palle 2023 would send DMA sweeps and sol-fraction replicates, which
bear on J-B's network predictions, a different decision. So leads are ranked within the decision they inform, never
across decisions with different utilities.

### 10.7 Scoring as data trickles in

Replies may arrive in batches over weeks. Looking at partial data and stopping when the score looks good inflates a
fixed-sample test. For each observation, let d_i be the null arm's score minus the model's (positive when the model does
better). A test supermartingale built on the d_i, such as `fs_eproc::PairwiseRace` over its `BettingEProcess` (FD-08), has, by Ville's inequality, P(sup_t E_t ≥ 1/α) ≤ α under the hypothesis that the model is no better than the null.
`fchem score` reports E_t after every batch, and a result only once E_t passes 1/α. It never reports a p-value from a
test that assumed a fixed sample size. The label stays "Estimated, sealed-scored (unwitnessed)".

## 11. Alien-artifact layer

Ambition round 4. It applies the `alien-graveyard` corpus (`/Users/jemanuel/projects/alien_cs_graveyard/alien_cs_graveyard.md`,
231 sections) and the `alien-artifact-coding` method router to the bridge's measured failure signatures. Every
candidate had to match a measured symptom, compile to a concrete artifact (a table, ledger, automaton, monitor or
certificate) and name its fallback. Candidates that did not are listed under 11.7 with the reason. The round followed
the router's loop to the end: after the first draft, re-diagnosis against the code (11.1, first finding) overturned
two of its own proposals, and they are recorded under 11.7.

None of this is on the product path. It adds three beads and revises sixteen, all in W3, W4, W5, W7, W8 and W9, so it
competes with W6 and W7 for agents, and the risk "the bridge adds process instead of product" (section 7) applies to
it. The S-tier items earn their place because each removes a measured cause of delay to G-WEDGE-00; the B-tier items
wait until the beads they extend are already being worked.

### 11.1 New measurements behind this round

**A refresh run at a pinned revision cannot go stale, and the exit record counts nothing else.** Three pieces of code,
read on 22 December, settle what "fresh at one candidate" means in practice:
- `docs/delivery/records/activate_gates.py` runs the gates with `FCHEM_GIT_REV` set, and its `record` step checks every
  declared file against an export of that revision, byte for byte. A receipt therefore names one revision.
- `docs/delivery/BD-075/exit_record.py` (landed at `6e6a1f25`) counts a gate only when its record's revision equals the
  candidate; anything else is printed as "stale" and leaves the line Pending. A receipt whose digest still matches,
  which INV-WEDGE-04 would count as fresh, does not count in the record.
- `xtask/src/check_gates/exec_inputs.rs` (`verify_reusable_receipt`) computes the live digests from the tree it runs
  in, not from `--target-rev`. Checking an older candidate means running `check-gates` in that candidate's tree.

So commits that land while a refresh runs cannot void it, provided it runs from a `git archive` export of a pinned
revision (FW-75.05's driver already does) and is checked there. Quiet windows and a freeze are not needed for validity.
FW-75.08's simulator, built and closed the same day by a peer, points the same way with synthetic 20-minute gates:
waiting for quiet was the worst of its five policies (89.8% all-green within 24 hours, median 5.76 hours), and starting
at once won. What can still delay the exit is a gate that fails at the pinned revision: it needs a fix, and then every gate reruns at
the new revision, because the record takes no receipt from another revision. The cost of the exit is therefore the
number of failed attempts times (p plus the fix time), and the levers are p, early detection of failures, and the fix
loop. The quiet-window measurements below stay true; they matter only for a refresh that must run from the shared tree,
and for the keeper if FW-79.13 lets the exit record accept digest matches.

**A quiet period predicts its own length.** Over 8–22 December, 533 commits reached `origin/main`, and 204 of them voided
some receipt under today's `registries/gate_inputs.toml`. The chance that a quiet stretch already e hours old lasts p
hours more rises with e. For p = 2 hours: 0.17 when started right after a voiding commit (n = 203 gaps), 0.40 after 30
minutes of quiet (n = 77), 0.53 after 1 hour (n = 51) and 0.68 after 2 hours (n = 34). For p = 4 hours: 0.11, 0.25,
0.29 and 0.41. The hazard falls with age, as bursty arrivals produce.

**Estimates are right at the median and wrong in the tail.** 41 closed beads carry an estimate. Measured from when a
bead became ready (the later of its creation and the close of its last `blocks` dependency) to its close, the ratio of
actual to estimated time had a median of 0.9, and 54% finished within their estimate; but the 80th percentile was 4.0.
Measured from creation instead, the median was 7 and the 80th percentile 16, because that span includes waiting on
dependencies, which the schedule of section 10.4 models separately. So the simulation must use ready-to-close ratios,
or it counts waiting twice; and a forecast from point estimates alone misses the tail that sets the date.

### 11.2 Scored candidates

EV is (impact × confidence × reuse) / (effort × adoption friction), each scored 1–5 by judgement; the graveyard gate is
EV ≥ 2.0. Relevance weighs symptom fit 0.35, architecture fit 0.25, proof readiness 0.20 and operability 0.20, each 0–5.
Tiers: S ship-blocking, A next, B backlog.

| # | Candidate | Graveyard source | Symptom | I·C·R / E·F | EV | Rel. | Tier | Lands in |
|---|---|---|---|---|---:|---:|---|---|
| A2 | Snapshot refresh: pin one revision, run every gate and exit input there from an export, check there; after fixes, repeat at a new pinned revision | §8.16 (snapshot isolation: readers never block writers) | a freeze blocks peers; carried receipts count as stale | 5·5·3 / 1·1 | 75 | 5.0 | S | FW-74.04, FW-75.05 |
| B1 | Conformal calibration of bead durations (estimate → bound) | §12.1 conformal prediction | no credible M0 date | 4·4·4 / 1·1 | 64 | 5.0 | S | FW-80.02, FW-80.03 |
| C2 | e-BH across all forecast-versus-null comparisons | §0.18 anytime-valid recipes | many comparisons, one false success | 4·3·3 / 1·1 | 36 | 4.65 | A | FW-78.07 |
| B2 | Staffing order by criticality ÷ calibrated duration | Smith's ratio rule (1956); weighted shortest job first (Reinertsen 2009) | agents take beads by priority only | 4·3·3 / 2·1 | 18 | 4.25 | A | FW-80.03 |
| D1 | Conformal prediction beyond exchangeability, weighted by chain-length distance | §12.1 | coverage claim breaks at chain ends | 4·3·2 / 2·1 | 12 | 4.0 | A | FW-77.04 |
| C1 | Append-only Merkle log of sealed forecasts with consistency proofs (RFC 6962/9162 tree) | §11.17 CT-style private logs; §11.13 authenticated data structures | a seal proves content, not that nothing was later rewritten | 4·4·2 / 2·2 | 8 | 3.65 | A | FW-78.08 (new) |
| A3 | Quiet-start rule from the conditional survival of quiet periods | §0.14; renewal theory | a shared-tree refresh voided mid-run | 2·4·2 / 1·1 | 16 | 3.95 | B | FW-75.08 |
| A1 | Bitemporal receipt-validity ledger; green frontier maintained per commit | §8.11 bitemporal facts; §8.15 incremental view maintenance; §6.1 self-adjusting computation | no one knows which revision is all-green by digest | 2·4·4 / 3·1 | 10.7 | 3.3 | B | FW-75.04 |
| A4 | Deterministic trace-driven simulator of shared-tree refresh policies, invariants checked every step | §6.20 deterministic simulation testing; §3.10 hindsight logging | choosing a shared-tree policy costs rch time | 2·4·2 / 2·1 | 8 | 3.75 | B | FW-75.08 (new) |
| B3 | Anytime-valid alarm on the chain's net flow | §0.14, §0.18 | allocation drift seen only at reality checks | 3·3·3 / 4·1 | 6.8 | 3.65 | B | FW-79.05 |
| A5 | One Merkle root over the receipt store, with an inclusion proof per gate | §11.13 | the exit bundle is 34 loose files | 3·4·1 / 2·1 | 6 | 3.65 | B | FW-75.05 |

Ecosystem scan: every artifact is a Python script under `docs/delivery/` or `planning/tools/`, beside
`activate_gates.py`, or a call into the pinned `fs-eproc` (C2, D1). `hashlib` covers the Merkle trees. No new crate or
dependency is proposed.

### 11.3 Compiled artifacts

**A2, the snapshot refresh** (FW-75.05's `refresh.py` and FW-74.04). One attempt:
1. Pick a revision r on `origin/main` (by default the newest).
2. `git archive r` into `$BUILD_SSD/fchem-candidate-<r>/`. An export has no `.git` and cannot commit, so it is neither a
   worktree nor a clone.
3. From the export, run every gate as its own rch job with `FCHEM_GIT_REV=r` (FW-75.05), and produce the other inputs
   `exit_record.py` names at r (the merge-lane log, `tests.json`, `loc.json`, journey receipts).
4. Run `check-gates --strict-m0 --target-rev r --receipt-store DIR` in the export (it digests the tree it runs in). If
   it passes, run `activate_gates.py record --apply` and `exit_record.py draft r` in the shared checkout; both need
   `.git` and read r's own files through Git.
5. If anything fails, file one bug bead per failure. When the fixes land, the next attempt pins the newest revision
   containing them and reruns everything.
6. When an attempt passes, commit the receipts and the record once, at whatever HEAD then is. INV-WEDGE-04 says
   committing a receipt does not stale it, and the record names r.

Nobody waits and nothing is reserved. Each attempt also records every gate's outcome, so the per-gate failure rate f_g
at a fresh revision is measured from the second attempt on. The freeze (FW-74.01) stays only for a gate that cannot run
from an export.

**B1, calibrated durations** (`docs/delivery/FW-80/calibration.toml`). For each closed bead with an estimate, the ratio of
its ready-to-close time to its estimate. A bound at level 1 − α for a new bead is its estimate times the
⌈(n + 1)(1 − α)⌉-th smallest ratio. With the 41 beads available today and α = 0.2, that is the 34th smallest ratio, 4.2.
Ratios are computed per kind of bead (Mondrian) once each kind has at least 20. The simulation of section 10.4 draws
each bead's duration as its likely estimate times a ratio resampled from the calibration set, not from a PERT curve
around the three-point estimate alone. The ready time comes from the tracker export (creation time and the close times
of `blocks` dependencies); the export records no claim time, so time between ready and claimed stays inside the ratio.
Closed beads are biased towards quick ones, because the slow ones are still open. So FW-80.02 also fits a Kaplan–Meier
curve to the ratios with every open, ready, estimated bead entered as censored at its current age, and reports both. The
closed-only bound is labelled a lower estimate of the tail.

**B2, the staffing order** (FW-80.03 output). Ready exit-required beads sorted by criticality index ÷ calibrated median
duration. The criticality index is the share of simulated runs in which the bead lies on the longest path. The
snapshot loop's failed gates enter it as beads like any other.

**C2, the discovery rule.** With m comparisons (each forecast against NULL-0 and NULL-1) and e-values E_1…E_m, e-BH rejects
the k largest, where k is the largest index such that E_(k) ≥ m/(αk). It controls the false discovery rate at α under any
dependence between comparisons (Wang and Ramdas, 2022). `fs_eproc::e_benjamini_hochberg` implements it. Discoveries are
claimed at a stopping time fixed in the scoring state; an e-process stopped there is still an e-value (optional
stopping), so e-BH applies.

**D1, the weighted interval.** For a target of chain length n*, weight each calibration error by
w_i = exp(−|n_i − n*|/τ), with τ fixed before seeing any target. Coverage is then at least
1 − α − Σ_i w̃_i · d_TV(Z, Z^(i)) (Barber, Candès, Ramdas and Tibshirani, 2023). The theorem needs weights fixed in
advance; chain lengths are a chosen design, not a sample, so weights that depend only on n_i and n* qualify. Under
exchangeability the second term is zero and the usual guarantee returns; when errors drift with chain length, as the C6
and C22 misses suggest, coverage degrades by that term instead of failing silently. The term cannot be measured, so the
verb names it rather than printing a number for it. When the normalised weight on the target itself exceeds α, the
weighted quantile is infinite and the verb refuses. The verb reports both intervals, the weight profile and the
effective sample size (Σw)²/Σw².

**C1, the forecast log** (`docs/delivery/FW-78/log/`). Each sealed forecast body is a leaf. The tree hash follows RFC 6962
(SHA-256, with distinct leaf and node prefixes). A tree head (size, root) is committed to `main` after each append.
`log.py prove-inclusion` and `log.py prove-consistency m n` produce the two proofs, and `log.py verify` checks them. A
consistency proof between two committed heads shows that the later tree extends the earlier one, so no sealed forecast
was changed or removed. The log proves internal ordering and integrity only. Ordering against data arrival still needs
an external witness, which is UA-16's open question. The log is designed so that a witness can cosign tree heads later
without changing past entries. It mints no authority and does not change the label "Estimated, sealed-scored
(unwitnessed)".

**A3, the quiet-start table** (`docs/delivery/FW-75/start_rule.toml`, written by FW-75.08). For each p in a grid, the
smallest quiet age e such that Ŝ(e + p)/Ŝ(e) ≥ θ, where Ŝ is the empirical survival of voiding-commit gaps over the last
14 days and θ = 0.6. Each row stores n and the Wilson 90% lower bound; a row with n < 20 is marked `insufficient`, and
the rule falls back to "start after 2 hours of quiet". Used only for a refresh that runs from the shared tree.

**A1, the validity ledger** (`docs/delivery/FW-75/validity.jsonl`). One append-only row per receipt: gate, digest,
`valid_from` (the run revision), `valid_to` (the first later revision that changed a declared input, or open), and
`recorded_at`. A new commit closes only the intervals of gates whose declared paths it touched, so the cost per commit
is proportional to changed paths times gates declaring them. The green frontier is the newest revision inside every
gate's open interval. It serves `check-gates` reuse and the pre-push list (FW-75.03); the exit record ignores it unless
FW-79.13 rules otherwise.

**A4, the simulator** (`docs/delivery/FW-75/simulate.py`, FW-75.08). Replays the recorded commit stream against the
registry under the shared-tree policies (start at once, quiet-start, freeze), checks four invariants on every step (no
candidate declared all-green with a voided receipt; no validity interval extending past a commit on a declared input; no
freeze holding an input no unrefreshed gate declares; at most k jobs at once), and writes the quiet-start table.

**A5 and B3** are small additions to existing beads: a Merkle root over the store with per-gate inclusion proofs; and
an e-detector over daily net flow, alarming when the evidence that arrivals exceed closures passes 1/α.

### 11.4 Galaxy-brain cards

**Card A2: a photograph, not a lock.**
Equation: gate g counts for candidate r iff its record names r, the honest arm passes and the planted arm is caught. If
gate g fails at a fresh revision with probability f_g, an attempt passes with probability Π_g (1 − f_g), and the
expected number of attempts is its reciprocal.
Values: f_g is not yet measured (0 of 26 receipts were valid at `6de94b56`). With 34 gates failing 2% of the time each,
0.98^34 ≈ 0.50, so about 2 attempts; at 5% each, 0.95^34 ≈ 0.17, about 6 attempts. One broken crate tends to fail many
gates together, and correlated failures make a clean attempt likelier than the product says, so these are pessimistic.
Intuition: a photograph cannot be spoiled by what happens after it is taken; the only question is whether everything
in it was ready.
Assumptions: every gate can run from an export; the record's exact-revision rule stands.
What changes the decision: FW-79.13 accepting digest matches (then carrying receipts forward and the keeper matter); a
gate that reads something an export lacks.

**Card B1: what an estimate is worth.**
Equation: bound(b) = est(b) × q̂, q̂ = the ⌈(n + 1)(1 − α)⌉-th smallest ratio.
Values: n = 41, α = 0.2: q̂ = 4.2 (the 34th smallest ratio); median ratio 0.9.
Intuition: once ready, half the beads finish within their estimate, and one in five takes more than four times as long.
On a serial chain such as BD-027.12 → .13 → .15 → .07 → .08 the slow ones decide the date.
Assumptions: closed beads stand for open ones. They do not quite, since the slow ones are still open, so the
Kaplan–Meier curve with open beads censored is reported beside the closed-only bound. Ready time is computed correctly
from `blocks` edges.
What changes the decision: FW-80.02's blind check on ten recent beads; per-kind ratios once a kind has 20.

**Card C2: many comparisons.**
Equation: reject the top k with E_(k) ≥ m/(αk).
Values: m = 12 comparisons at α = 0.1: the strongest alone needs E ≥ 120; the top two need E ≥ 60 each.
Intuition: scoring many forecasts makes one lucky success likely; e-BH charges for every comparison made.
Assumptions: none on dependence; discoveries claimed at a stopping time fixed in advance.
What changes the decision: the number of comparisons fixed in FW-78.02, which sets m before any data.

**Card D1: chain ends.**
Equation: coverage ≥ 1 − α − Σ_i w̃_i d_TV(Z, Z^(i)), w_i = exp(−|n_i − n*|/τ).
Values: the two largest acid misses are at C6 (5.03 K) and C22 (4.88 K), the ends of the range.
Intuition: judge a prediction mostly by how the rule did on nearby chain lengths.
Assumptions: τ is fixed before any target is seen; the bound's second term is named, not assumed zero.
What changes the decision: new unexposed structures at the chain ends.

**Card A3: when to start a shared-tree refresh.**
Equation: start at quiet age e* = min{e : Ŝ(e + p)/Ŝ(e) ≥ θ}.
Values (if p = 2 h, θ = 0.6): Ŝ ratio 0.17 at e = 0, 0.53 at 1 h, 0.68 at 2 h, so e* = 2 h. Expected attempts to an
undisturbed refresh fall from about 1/0.17 ≈ 5.9 to 1/0.68 ≈ 1.5, at the price of first waiting for two quiet hours,
which the trace offered 34 times in 14 days.
Intuition: right after a commit, more commits usually follow; a tree quiet for two hours tends to stay quiet.
Assumptions: the last 14 days' gaps hold for the next refresh; n = 34 at e = 2 h.
What changes the decision: a snapshot refresh makes it unnecessary (card A2).

### 11.5 Proof obligations and fallbacks

| Artifact | Obligation | Fallback trigger | Conservative mode |
|---|---|---|---|
| A2 | Every gate record and every exit input names r; `exit_record.py draft r` shows no "stale" line; the export has no `.git` | a gate cannot run from an export | FW-74.01's freeze for that gate only, run from the shared tree |
| B1 | The quantile index follows the stated formula; per-kind split only with at least 20 beads | fewer than 20 calibration beads | the pooled ratio, labelled as such |
| C1 | Inclusion and consistency proofs verify for every committed head; leaves never change | a proof fails | stop appending; report; the plain `SEAL.toml` digest list stands |
| C2 | m and the stopping rule are fixed before any data; e-values are valid under the null | m changes after data | report per-comparison E only, no discoveries |
| D1 | τ and the weight form are fixed and recorded before any target | — | the unweighted Mondrian interval |
| A3 | Table recomputation is deterministic from the git trace; every row stores n and its lower bound | n < 20 for a row | start after 2 hours of quiet |
| A1 | A digest change on a declared path always closes the interval (planted-input tests) | the ledger and `check-gates --dump-exec-inputs` disagree | trust `check-gates`; rebuild the ledger |
| A4 | Same seed and trace give byte-identical output; the four invariants hold on every step | an invariant fails | the policy under test is not used |

Budgets: an attempt runs at most k gate jobs at once, each within RULE 1.1, and at most one attempt a day until
FW-75.01's p shows more fit; on exhaustion it stops and reports the failures. The simulator caps its own run at 10
minutes and 4 GiB.

Composition. Under the snapshot refresh one driver launches gates. The keeper (A1) records and launches nothing while an
attempt runs; A3 and A4 apply only to the shared-tree fallback, so no two controllers act on the same run.

Rollout: the first snapshot attempt is a dry run on the HEAD of the day: everything at one pinned revision, the record
drafted, nothing committed. The keeper runs in shadow (compute and report, launch nothing) until FW-79.13 is answered.

### 11.6 Recommendation contracts for the two S-tier items

| Field | A2 snapshot refresh | B1 calibrated durations |
|---|---|---|
| Change | Pin r; export it; run every gate and exit input at r; check and draft the record there; after fixes, repeat at a new pinned revision | Duration = likely estimate × a resampled ready-to-close ratio; 80% bound = estimate × 4.2 today |
| Evidence | `exit_record.py` counts a gate only when its record names the candidate; `activate_gates.py` binds receipts to `FCHEM_GIT_REV`; `check-gates` digests the tree it runs in (11.1) | Section 11.1: median ratio 0.9, 80th percentile 4.0, n = 41 |
| Graveyard sections | §8.16; snapshot isolation (Berenson et al., 1995) | §12.1 |
| EV, tier | 75, S | 64, S |
| Adoption wedge | A dry-run attempt on the HEAD of the day, nothing committed | Printed beside the PERT result for one week, then replaces it |
| Budget, on exhaustion | k jobs at once, each within RULE 1.1; one attempt a day; then stop and report the failures | 10,000 runs, fixed seed, under 5 minutes; else stop and report |
| Expected-loss model | States: every gate passes at r, or some fail. An attempt costs p rch hours; a failure adds its fix time and another attempt. A freeze costs peer hours and prevents no failure, so it is never cheaper when an export works | States: finish by 28 January or not. Actions: staff the chain as is; move agents from research (FW-79.02); ask the owner to cut exit scope (FW-80.01). The forecast exists to make that choice early |
| Fallback trigger | A gate that cannot run from an export | A kind with fewer than 20 calibration beads: pooled ratio, labelled |
| Behaviour preserved | No gate, receipt format or record rule changes; the record's own checks decide | New report; the PERT result is kept for comparison |
| Before → after target | One attempt whose `exit_record.py draft r` has no "stale" line | The 80% bound covers at least 7 of 10 blind beads (FW-80.02) |
| Primary risk, countermeasure | A gate reads outside the export (such as `.git`): `record` refuses reads outside the declared entry, and that gate alone takes the freeze fallback | Closed beads are the quick ones (long ones are still open): Kaplan–Meier over ratios with open ready beads censored at their age |
| Repro pack | The pinned revision, the store, `refresh.json`, the record draft | Tracker export revision, seed, script |
| Paper status | Textbook (snapshot isolation); the code facts are read, not assumed | Standard split conformal |
| Interference test | None needed: one driver launches gates; the keeper only records | None; offline |
| Demo link | None; not user-facing | None |
| Rollback | FW-74.01's freeze from the shared tree | PERT-only forecast, labelled optimistic |
| Baseline comparator | A shared-tree refresh with a quiet window or a freeze | Section 10.4's PERT on raw estimates |

### 11.7 Rejected, with reasons

- **Optimistic certification with carried receipts (A2 as first drafted).** Run, then at the end rerun only gates whose
  digest moved and carry the rest forward. A carried receipt keeps its old revision, and `exit_record.py` prints it as
  "stale"; the snapshot refresh needs no carrying at all. If FW-79.13 rules that digest matches count, revisit it.
- **A quiet-start rule and a policy simulator on the exit path (A3 and A4 as first drafted, S and A tier).** Both
  assumed commits during a run could void it. Run from a pinned export, they cannot. Both are kept at tier B for a
  refresh that must run from the shared tree.
- **Greedy maximum-coverage order for narrowing declarations.** The greedy rule's (1 − 1/e) guarantee needs a
  submodular gain. The measured gain is the opposite: narrowing sources alone removed 5 union-voiding commits, dropping the
  CGR whole-tree declarations alone removed 8, and both together removed 35 (section 2). The two levers complement each
  other, so W4 evaluates FW-75.02 and FW-75.06 together rather than ranking them separately.
- **Dominator trees for the M0 chain.** In a dependency graph every transitive dependency must close (AND semantics), so
  dominators add nothing beyond the critical path and criticality indices.
- **Sheaf or topos framing of receipt consistency.** The global section is exactly the intersection of validity intervals
  that A1 computes; the framing adds no artifact.
- **Contextual bandits for choosing k or the start time.** Too few refreshes to learn from.
- **Adaptive submodular sequencing of author follow-ups.** Three leads; the EVPI and EVSI ranking (FW-78.06) already
  decides.
- **Sliced digests of `fchem-claims.json`.** Measured in section 2: at most 5 of 103 voiding commits.

## Revisions

- **v1:** workstreams W1–W8 from the reality check; first 26 beads (FW-76 to FW-79).
- **v2 (ambition round 1):** measured baseline (receipt life, what voids receipts, quiet windows, chain flow); dated
  targets T1–T8; goal coverage table; W3 rewritten to refresh in a quiet window with the freeze as fallback; new W4
  (receipt durability, FW-75) and W5 (M0 exit flow, FW-80); week-by-week order; risks; non-goals.
- **v3 (ambition round 2):** union-of-inputs analysis (precision alone moves windows little; p is the lever); claim-row
  slicing measured and dropped; W3 restructured around parallel refresh, an out-of-tree receipt store (INV-WEDGE-04,
  `--receipt-store`) and a green frontier; W4 reordered by expected effect, with the broad-gate audit; W5 given the flow
  rates the date requires; W6 gains an end-to-end script; W7 gains a coverage statement; W8 gains lead ranking,
  sequential scoring and a digest-first ruling.
- **v4 (ambition round 3):** section 10 method notes: empirical gaps against a Poisson model (windows 5.7 times more
  common at p = 4); freeze order as 1|prec|Σ w_j C_j with Sidney decomposition; dep-info plus strace as a verifying
  trace; PERT Monte Carlo finish probability with criticality indices; Mondrian jackknife+ coverage with refitted
  constants; EVPI then EVSI to rank leads within a decision; anytime-valid scoring with Ville's inequality. Two
  citations corrected against source (`fs-eproc` API; the chain-end misses).
- **v5 (bead refinement round 1):** W1 status after the FW-79.01 ruling (Clippy and possibly the refresh not covered;
  FW-79.10); W2's `verify` half met; W6 gains FW-76.08 after finding that §44.2 row 27 allows `fchem-cli` only `gym`
  and `runtime`; FW-75 and FW-76 bodies carry the ruling scope.
- **v6 (bead refinement rounds 2 and 3):** coverage from plan items back to beads found three without one: FW-79.11
  (disk, so Clippy and the refresh can run), FW-79.12 (the 29 December check, deferred to that date) and the freeze
  order (now in FW-74.04, which became P0); estimates set on 38 open beads; the binary constraint written into FW-76.01,
  FW-76.02 and FW-78.02; FW-76.02 lands between refreshes rather than waiting for a freeze that may never happen.
- **v7 (ambition round 4, with the `alien-graveyard` corpus and the `alien-artifact-coding` router):** section 11.
  Three new measurements. The exit record counts a gate only when its receipt names the candidate, and receipts name the
  revision they ran at, so a refresh run from a pinned export cannot be voided by later commits: W3 becomes a snapshot
  refresh, and the quiet window and the freeze become fallbacks for gates that cannot run from an export. A quiet
  stretch's chance of lasting rises with its age (0.17 to 0.68 for a 2-hour refresh), which now matters only for that
  fallback. Bead estimates are right at the median but 4 times too low at the 80th percentile once a bead is ready.
  Eleven candidates kept after scoring by EV and relevance: the snapshot refresh (FW-74.04, FW-75.05) and calibrated
  durations with a staffing order (FW-80.02, .03) at tier S; e-BH across forecast comparisons (FW-78.07), a
  chain-length-weighted interval (FW-77.04) and a Merkle forecast log (FW-78.08, new) at tier A; a quiet-start table and
  shared-tree simulator (FW-75.08, new, built and closed the same day by a peer), a validity ledger (FW-75.04, now P2), a store root (FW-75.05) and a net-flow
  alarm (FW-79.05) at tier B. FW-79.13 (new) asks whether the record should accept digest matches. Rejected, with
  reasons: optimistic certification with carried receipts, and the quiet-start rule and simulator on the exit path
  (both first drafts of this round, overturned by reading the exit record's code); greedy narrowing order (the measured
  gain is supermodular, 5 + 8 apart, 35 together); dominators, sheaves, bandits and adaptive sequencing. Wrong property
  tests caught in FW-80.03: list schedules are not monotone in the agent count (Graham's anomalies), so the test now
  checks Graham's bound instead. The v5 and v6 entries now appear in order.
- **v8 (first results, 22 December):** FW-80.02 and FW-80.03 done; section 10.4 records the calibration, the blind check
  and the forecast, and why the graph and Little's law disagree.
- **v9 (23 December)** adds the current decision and tests [at the top](#bridge-plan-for-23-december-2026).
  It links the verifier to the actual candidate, separates the thermal histories, calculates the maximum
  evidence obtainable from the forecasts and distinguishes contributor readiness from owner requests.
  The dated sections above this entry retain the reasoning behind the previous choices.
