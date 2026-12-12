# FrankenChemistry reality check · 11 December 2026

**Decision — keep M0 open.** The exact formulation and refusal paths are useful. A formulator still cannot
use this tree to select a cooler foam or predict which coating will stay non-sticky. At the reviewed revision
**0/27 goals** meet the plan's full end-to-end standard. Nineteen are partial, six unstarted, one regressed
and one unproven. Six of eleven North-Star scenarios are partial and five unstarted.

The [implementation follow-up](#implementation-follow-up) recovers the coating calculation and the synthetic
foam prior, prevents incorrect disclosures and repairs the dependency checks. The next experiment is to connect a
permitted, sealed matrix to the foam journey and observe the decision when the required uncertainty is
unstated. Demand a specific measurement request. Do not infer zero uncertainty from a missing value.

The full workspace run timed out during compilation, the full merge lane failed to qualify, and **29/29**
single-ISA gates are pending at the reviewed revision. The targeted repairs have no release authority.

Reviewed local `main` at `d4f350037badfd2f99322448e34662f5ba44f0a1` before the changes below.
At inspection local `master` and both advertised origin heads were six commits behind at
`13af0b183ce6f239555acde1667d3bf471dd4428`. No advertised release tags were found. These are observations
about this source tree. There is no verified installed release, live service or protected integration in this review.

**How to use this review**

1. Start with the [four executions](#what-happened-to-an-actual-request-at-d4f35003) and
   [post-repair results](#what-changed-after-the-review). These separate working calculations from approvals.
2. Follow the [M0 dependency sequence](#m0-exit-and-the-shortest-sequence-to-useful-evidence) to dispatch work.
   The [27 goals](#all-27-specification-goals) and [11 scenarios](#eleven-north-star-scenarios) lead to
   [specific tests and owners](#where-each-goal-must-become-observable).
3. Use the [backlog comparison](#what-the-backlog-did-and-did-not-cover) and [verification](#tracker-verification)
   to distinguish missing work from missing data and authority. The original software assignments were sufficient
   for seven goals. Five needed new handoffs and fifteen remain conditional on additional evidence or decisions.

## Implementation follow-up

**Three of four executions now pass.** The tables below preserve the review at `d4f35003` (one pass) and
the first repair (two passes). On code candidate `d41810e5dc1269204dff760ea3644aced5a06478`, the merge
lane restricted to journeys ran all four with two honest and two planted controls passing. It exited 1.

| Execution | What the user can obtain | Limit |
|---|---|---|
| J-A-01 known-answer | Capsule mass fraction 3/10 and an estimated 60,000 J/kg of composite for a full transition | The second number is an unscored prior on synthetic inputs. It cannot establish cooling. |
| J-A-01 real-anchor | Identity failure naming the missing FSRI matrix | The pinned source has unknown rights and no seal entry. No downstream number is released. |
| J-B-01 | Commanded index and active-hydrogen balance at the stated nominals | Withdrawing any of four required permissions suppresses the joint result. No network or tack prediction. |
| J-B-02 | Typed refusal with the measurements needed for the service-life question | No lifetime estimate. |

The two new foam rows bind different quantities. All 18 registry rows remain ungated. The [usage
notes](../implementation/SR0.md) describe the inputs and assumptions. The public JSON command returns
the result and both digests. Replaying a revision now preserves earlier evidence, including the original
receipt when a subsequent run withdraws permission.

The two targeted test commands passed 76/76 journey tests and 97/97 checker tests across 27 binaries,
with zero ignored or filtered. A fresh subset passed 23/23. The 13 public coating cases matched their
receipt and log digests, and the strict log checker accepted 257/257 lines. These are self-checks.
BD-027.09, .10 and .11 closed on their respective evidence. BD-027.12 remains blocked on rights and
sealing. BD-027.18 still needs probe evidence.
The review's M0 decision stands.

**Git comparison follow-up.** On `3df0e75ea7a190b9450cc2505b05961e22507cfd` the comparison against
`d4f350037badfd2f99322448e34662f5ba44f0a1` covered the eleven formerly unkeyed operating-characteristic
records. It checked 107 registry paths and 17 contracts, with 12 added identities and zero removed.
The selected merge check and both controls passed twice. BD-027.16 is closed. Full merge CI remains open.

At `8dc590a69c3de510e4855f68f0815f7a2ac9153e` the same comparison found 13 additions and no removals.
All eleven OC paths retained their gate IDs. The command rejected each omission, substitution and swap,
including swaps that leave the combined set of IDs intact. The selected merge check passed on the clean
export and failed at `registries/oc/g_clm_07.toml` on the single malformed copy. BD-027.17 is closed.
These checks cover registry integrity. They do not assess the statistical quality of the gates.

**Tg lineage follow-up.** The [lineage command](../implementation/SR0.md#running-a-lineage-audit)
registers a blind sample, counts dependent measurements together and records licence holds. On
`54b2d70b9ce3ba31642ec4e15fc60fa2be8f17b3` the fixture runs exercise both sides of the 14-cluster
threshold, including a rejection after the report was edited and hashed again. BD-122.01–.06 are closed.
The offline PolyMetriX file matched record 15210035 and all 7,367 rows were present. The chemistry seal
covered only four PCM and PU packs. BD-122.07 still needs sealed Tg membership, acquisition histories
and rights reviews. Neither real run has taken place. G-DATA-03 remains open.

**Candidate comparison.** The merge runner now gives the gate checker the selected workspace and revision.
An absent revision fails. On `3e3b4c0d10cf9265367db0994c5b87db9a50d5ec` the two selected checks below
both exited 1. Journeys gave the same three passes and the same missing matrix. The gate checker reported
29 historical successes, zero matches and 29 pending. It rejected the historical G-RUNG-01 PASS because the
components are pending for this revision. The gate controls passed 3/3 planted and 4/4 honest, and the journey
controls passed 2/2 in each direction. A separate strict diagnostic found 31 findings. Its 48 log lines passed
schema validation. BD-027.14 remains open for full source, baseline and lane verification.

```sh
cargo run -j 1 --locked -p xtask -- ci --lane merge --jobs 1 --lane-timeout 480 \
  --out-root target/ci-candidate --only check-gates,journeys
```

The worker received `FCHEM_GIT_REV` for that code revision. All 1,180 selected export inputs matched their Git
blobs before execution. The worker reported 23 log lines with BLAKE3
`b66fab9bd255afbb471fa124a1a5c63a440eca4d7904e8be9fd98bccc45d4f0e`. The lane used a fresh ledger.
The [frozen manifest](wedge-1-manifest.json) still has seven keys. The live selector finds nine. Its test now
reproduces the original manifest from the digest-matched registry at `0e423b44`, then proves that marking both
new rows green leaves the original score at 0/7.

The combined test run at that same revision passed **220/220 tests across 34 binaries**, with zero ignored
or filtered. This count includes reruns of the earlier suites. The console BLAKE3 was
`b2721fabf9d6b91f8e99867650d14e4601e950576ea588ce605ca37227022ead`.
For 18 public CLI cases, I rechecked receipt and log digests and validated 393/393 log lines.
Both standalone probes reached compilation. Both workers omitted the pinned FrankenSim
`constellation.lock` required by `fs-la`. The local file matches the SHA-256 in the
[Tier B probe receipt](BD-008/G-WK-00_PROBE_RECEIPT.md). Neither suite ran.

After the three closures, the 3,130-item tracker contained 820 closed, 2,309 open and one blocked.
Plan verification, hierarchy lint and the closure checker passed. Coverage included all 1,592 Appendix K
IDs and 358 of 359 subsections, with one documented exemption. These counts describe assignment and
traceability. The next integration check needs authenticated Git inputs for the worker and the prior ledger.

### Measurement identity follow-up

The GOAL-03 case below now has a [working MVC example](../../crates/fchem-packs/tests/measurement_events.rs).
Two compilations and a reprint of one scan count once. A second rate and a physical repeat bring the total to
three events in one dependence group. The five extractions retain two conflicting pairs. Holding all other
fields fixed and changing the registered measurement operator changes the property key.

The [G-DATA-91 record](BD-555/gate_evidence.json) covers candidate `0a3387f4153c7adf01a372911e5df5d0427b70d5`.
It links all four checks to the [execution log](BD-555/log.jsonl). The checker returned pending for a different
revision. The PolyMetriX parse supplied the repeat identifier. All readings were synthetic. BD-125 must repeat
the census on a sealed MVC-0 slice. The lineage and measurement-model audits remain separate.

## Three independent scorecards

| §1.7 measure | Evidence available | Decision still out of reach |
|---|---|---|
| Engineering integrity | Twelve M0 crates, a real checker and journey harness, reversible negative controls, four sealed literature packs and historical single-ISA gate evidence. Current checkout checks also expose concrete regressions. | Fresh honest and planted runs on an identified candidate, verified replay scope, installed qualification and an authorized integration. No hard host claim. |
| Scientific capability | Exact algebra and identity, model-free enclosures, conditional stoichiometry, a prior on synthetic data, and an actionable refusal. The annex has substantial numerical models. | No green registry row, admitted thermal handoff, calibrated selection policy or independently anchored physical endpoint. |
| Research and product value | Testable hypotheses and disambiguating experiments. No demonstrated reduction in regret, experimental cost or time to a valid product decision. | Compare a sealed joint recipe and route decision with the same components run separately and with cheap nulls, then measure transfer. |

The [specification](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md) §0.2 requires all seven conditions.
They are scheduled code, a contract, pinned tests, current two-way gates, a green row, a recent public
journey producing a new quantity, and executed interface documentation. M0 has a substitute for the last item.
At the review baseline, `check-chem-claims` accepted **16/16 structurally**, all 16 derived `ungated`, and
**0/7** wedge-1 keys were green.
The green-row condition alone rules out any fully implemented claim-bearing capability by that definition.
This count measures admission to a project standard. It says little about how much arithmetic works.

## What happened to an actual request at d4f35003

[The index](../../data/journeys/INDEX.toml) selects three journeys and four executions per merge.
I ran all four on an isolated export of the reviewed source. The runner wrote four receipts.
The first red stage in each failure and the one passing refusal agreed with the then-current transcripts.
An absent later stage is neutral at M0 (`crates/fchem-vv/src/journey/mod.rs`, around line 297).

| Execution | Observed behavior | Shortest decisive test |
|---|---|---|
| J-B-01, default coating | Red at stoichiometry. The input is illustrative. The commanded dose and water are explicit. Both quantities are withheld. | Bind the two existing keys, independently recover nominal values and intervals, scale all masses, then swap the keys and confirm withholding or rejection. |
| J-B-02, coating lifetime | Green refusal `FCHEM-DUR-SERVICE-LIFE` with a measurement plan. | Preserve the refusal and next experiment when J-B-01 turns green. Require separate positive endpoint evidence for any screen. |
| J-A-01, known-answer | The recipe yields the exact PCM fraction 3/10. A synthetic upper budget of 60 kJ/kg of composite is withheld. Its stage is red. | Check the fraction's scope and a distinct budget proposition. The product of 0.3 and 200 kJ/kg is an unscored Estimated Prior. Test a real but unrelated key. |
| J-A-01, real-anchor | Red at identity. The required matrix is missing. Dependent stages cannot run. | Resolve the exact specimen and permitted uses. The eight unstated uncertainties should then lead to a specific `NoClaim` and a measurement request. Never replace missing evidence by zero. |

The starting result was **one green refusal in four runs, zero green positive flagship journeys**.
The original J-A and network fixtures recorded `e13d2721`. The refusal recorded `873b852a`, whereas
SR0 cited `eb8c665`. A test expecting a red transcript can pass.

* **The original default coating omitted both bindings.** [The recipe](../../data/journeys/j-b-01-network/recipe.toml)
  said the two registry rows were absent. Both are in [fchem-claims.json](../../fchem-claims.json) under
  `formulation/sr0-pu-conv-1/`. The suffixes are `commanded-isocyanate-index` and
  `active-hydrogen-equivalents`. [The adapter](../../crates/fchem-vv/src/journey/stoichiometry.rs#L255)
  checks the exact keys. [SR0](../implementation/SR0.md#journeys) now documents both bindings. The passing
  [binding test](../../crates/fchem-vv/tests/journey_pu_stoichiometry.rs#L922) demonstrates both values,
  each key alone, and a refusal for transposed keys. To make this gap concrete,
  I independently evaluated the [illustrative inputs](../../data/journeys/j-b-01-network/recipes/network.toml)
  with rational arithmetic. Under PU-CONV-1 the nominal active-hydrogen balance is
  `(70 × 112 + 10 × 330) / 56105 + 0.06 / 9.0075 ≈ 0.20521739` equivalents. The commanded index is
  `100 × 41.53 × 21.8 / (4201.7 × balance) ≈ 104.99756`. Echoing the target 105 would conceal a
  detectable difference. These conditional cross-checks agree with the updated default. Neither is a batch measurement.
* **The foam has two different problems.** The synthetic quantity lacks its own row. The two PCM keys are
  parsed as strings in [cards.rs](../../crates/fchem-vv/src/journey/cards.rs#L519), then the
  [runner](../../crates/fchem-vv/src/journey/runner.rs#L579) checks membership. A wrong existing key is a
  defect I reproduced on the review source. In a separate export I supplied the existing coating index
  key first as `w_pcm_claims_row`, then as `budget_claims_row`. Both affected stages returned green,
  disclosing `3/10` and `60000` respectively. The unmodified transcript control passed in the same run
  (`pcm-before.log`, exit 101). This demonstrates a wrong proposition on a custom input. It establishes
  no new physical permission and does not change the default four outcomes.
  For the real profile, [ingredients.toml](../../data/journeys/j-a-01-touch/ingredients.toml#L35)
  names `fchem-matrix-fsri-memory-foam-pad-2022`. The corpus has no such pack. The licensed PCM and its
  declared synthetic fallback are separate from this matrix. Authorization to use that matrix remains open.
  The M0 corpus reader also limits stated-value consumption. Trace the actual observation into the calculation
  before crediting the additive `anchors_ccby.toml` files. A bundle hash alone proves no numerical use.
* **The boundary is meaningful.** [The nine stage adapters](../../crates/fchem-vv/src/journey/stages.rs#L26)
  do not implement a full instrument library. [The verifier](../../crates/fchem-admit/src/verifier/mod.rs#L212)
  recomputes specific model-free definitions. Observation and promotion paths in
  [evidence.rs](../../crates/fchem-admit/src/verifier/evidence.rs#L312) deny at this phase.
  A model output stays Estimated. Validation requires independent anchored observations, a prior acquisition
  commitment and time witness, all restricted to the granted operation, population and selection policy.
  No endpoint result authorizes its components or establishes a mechanism.

## Why the current green count is misleading

The diagnostic below used the pre-existing local `target/debug/xtask`. Its exact build provenance is unknown.
The source of the behavior is independently visible in the [CI invocation](../../xtask/src/ci/registry.rs#L880)
and the [optional revision check](../../xtask/src/check_gates/mod.rs#L547). The historical revision is
`6d029021c4901d9a26ac8a67d93860405972db92`. There are 354 changed paths between that tree and the review target.

| Single-ISA check | Exit | Met / pending / not met | Interpretation |
|---|---:|---|---|
| Default `check-gates` without target | 0 | 29 / 0 / 0 | Registered historical results can satisfy this query. |
| `--strict-m0 --target-rev` at the historical revision | 0 | 29 / 0 / 0 | Reproduces the recorded control. |
| Same flags at the review target | 1 | 0 / 29 / 0 | All 29 pending. The separate G-RUNG-01 bundle is pending too. No 29-test failure occurred. |

[The delivery verifier](records/verify_index.py) independently accepts 25/25 records at the old revision and
exits 1 at the target. It reports 23 stale record revisions and 20 embedded references within that set.
Do not add those counts. Do not restamp old evidence. Re-execute changed inputs, or prove full input
identity where §49.3 rule 2 allows it and the verifier supports it. Bind the result externally to the immutable
candidate so committing a receipt does not require a self-referential hash. Keep cross-ISA coverage deferred.

**Four reproducible findings deserve priority.**

1. `check-non-deletion` with a real Git base found **11 uncovered paths**, 107 tracked registries, 17 contracts,
   and zero removed IDs. All eleven are `registries/oc/*.toml` with a top-level `gate`. A coverage rule must
   extract and compare actual identities. Prove it catches a same-count substitution and a missing record.
2. `check-stack-lock` reported **22 findings across nine workspaces**. A separate offline
   `cargo metadata --locked --format-version 1` run from each workspace directory passed six of nine
   and exited 101 in `annex`, `probes/r003-thermochem` and `probes/r004-abinitio`. In independent scratch
   exports, offline resolution added the same three dependency references to each lock. They are
   `fs-math` under `fchem-claim` and `fs-evidence` plus `fs-qty` under `fchem-registry`.
   No upstream version changed in those diffs. The local asupersync and FrankenSim heads matched their pins.
   [The checker](../../xtask/src/check_stack_lock/eval.rs#L167) also requires usable package metadata.
   Both probes report one metadata failure and ten consequent path checks apiece. None of the
   22 findings involves the annex. With the two corrected probe locks and their real locked metadata
   supplied through `--lock` and `--metadata`, the same checker returned **zero findings** on all 20
   pin rows. The separate working-tree checks after applying the changes are recorded below.
3. `check-oracles` found two stale test-only annotations in [oracles.toml](../../registries/oracles.toml#L69).
   Both `fs-qty` and `fs-evidence` are now [normal dependencies](../../crates/fchem-registry/Cargo.toml#L20).
   The fresh remote metadata check and local `--manifests` control agree. Preserve the test rationale and
   independence requirement when reconciling the roles. Adding artificial dev-dependencies would hide the drift.
4. The [registered LOC command](../../xtask/src/ci/registry.rs#L204) supplies no merge deltas. The
   [classifier](../../xtask/src/loc/thresholds.rs#L439) then treats non-reserved crates as untouched.
   I measured the two trees with the same counter and used the changed path list from Git.
   `loc --no-git-churn` returned 0. Adding `--merge-deltas` returned 1 for both growing crates.
   Supplying BUDGET-AMEND-003 for the claim crate did not change that result. This compares the six-commit
   interval against the remote base. It does not decide the authorization of each individual merge.

| Non-test lines | Remote base | Local target | Growth | Base ceiling printed by the checker |
|---|---:|---:|---:|---:|
| fchem-claim | 9,863 | 13,139 | +3,276 | 9,200 |
| xtask | 60,992 | 61,570 | +578 | 6,900 |

The inventory also marks fchem-registry and fchem-vv over their base ceilings. Those two did not grow
across this interval. Account for the M1 amendments separately from the printed M0 ceilings.
The aggregate kill did not fire. Preserve the individual growth rules and prove a real clean control.

Local diagnostics passed for the three schemas, claims structure, live corpus checks, journey coverage
(11 of 12 crates exercised, zero frozen), tolerance comparison against HEAD (59 entries), closure structure
(817 closed), ratchet, leads and the one-entry horizon control. The ratchet counted three absent surfaces as
zero. `bundle-check` passed with 18 of 47 entries resolved and 29 explicitly unavailable. These narrow
successes establish neither independent review of every closure nor a candidate-wide merge verdict.
The [older merge log](BD-027/ci_merge_log.txt) lists eight failures on `e13d2721`. Its failure count
must not be carried forward.

**Integration is blocked independently.** [ADR-124](../adr/ADR-124-bd-003-01-canonical-branch.md)
and [CI policy](CI.md#L123) select direct
main, mirrors and a clean export. [integrate.rs](../../xtask/src/dsr/integrate.rs#L69) requires a bare
target and refuses a checked-out destination. BD-603.09 still refers to a real bare main. The
[13 scratch controls](BD-603/gate_evidence.json) cannot reconcile that. In addition, the
[default qualification runner](../../xtask/src/dsr/qualify.rs#L466) supplies a constant false for
undeclared reads. Require actual containment or observation, a protected writer, an installed verifier,
a stale-base rejection and an independently bound receipt before the operational test. No branch update,
worktree, message, publication or authorization is implied by this assessment.

## Execution evidence

I used plain Cargo through rch, one build job and bounded timeouts. These are cooperative build runs.
The worker logs do not establish hard OS enforcement. Initial worker admission failures, including
disk and namespace checks, yielded no product results. The raw logs and diagnostic patch are under
`$BUILD_SSD/scratch/fchem-reality-d4f3500-2233/` on the review machine.

| Run | Terminal result | Scope |
|---|---|---|
| Root workspace, locked, all targets | Exit 124, `root2.log` | The 1,020 s limit expired compiling dependencies. No test denominator. The gauntlet feature needs separate selection. |
| Merge lane, one job, 715 s lane deadline | Exit 1, `merge.log` | 31/31 registrations failed to qualify. Zero of 77 planted and zero of 70 honest arm registrations completed. Some tests serve both roles. |
| Four focused fchem-vv gauntlet binaries | Exit 0, `gauntlet.log` | 23/23 passed, zero ignored in an isolated source export. Includes transcript comparisons, independent stage tests, custom coating bindings, withholding and the typed refusal. |
| Separate merge run restricted to journeys | Exit 1, `profiles-isolated.log` | 4/4 executed, 1/4 green. All 2/2 planted and 2/2 honest controls passed. This result covers only the selected check. |
| Annex, tracked lock | Exit 101, `annex.log` | Locked resolution stopped before tests. |
| Annex, corrected lock in scratch | Exit 101, `annex-repaired.log` | 1,041/1,042 passed. One diagnostic assertion failed. |
| Annex, same lock and one test correction in scratch | Exit 0, `annex-assertion.log` | 1,042/1,042 passed, zero ignored. No parser change. |

**Why the merge lane failed.** Eleven primary checks returned without a primary error. Five returned
nonzero. The remote export lacked Git context for corpus, non-deletion and tolerance checks, and lacked
`.beads/issues.jsonl` for closures. The oracle check reproduced the two stale annotations above.
`check-color` consumed 642.0 s. The deadline arrived 55.8 s into `check-substrate`. Thirteen further
primary checks and all four journey workloads never started. The harness correctly withheld the entire
lane. Run it again with a verified base and export, enough time for both controls and the actual inputs.

**Scope of the four fresh receipts.** The separate run used an empty ledger, the exported source and
data, and an explicitly supplied `FCHEM_GIT_REV`. The worker reported four receipt digests and a
14-line merge log with BLAKE3 `7564a3c09df73dfcb05918209b95a230671d56093515faa25e9a9adb43ab263f`.
The captured console log records these digests and stage diagnostics. It does not establish an authenticated
prior baseline or independently verify the worker's receipt files.

**Why the annex assertion failed.** The [test](../../annex/fchem-rung-network/tests/ambiguity_gel_input_cli.rs#L167)
uses `prefix.contains("a |")`. That also matches `schema |`, so it expected a family diagnostic when the
schema was removed. The CLI correctly refused with `FCHEM-RUNG-SOURCE-UNRESOLVED` and
`missing schema declaration`. I matched the exact family prefixes and required the specific schema
diagnostic. The four-file `lock-and-assertion.patch` contains this test and the three lock changes above.
`git apply --check` passed before application. Its BLAKE3 digest is
`3d167fd77d76259497ef5935004d3f956658043f562589bfe5db9255eba6ecb8`.
The source exports needed the original phase vocabulary and film-history example as test inputs.
Early runs missing those files are excluded from the comparison.

## What changed after the review

**First pass only.** I used the task graph for the comprehensive work and implemented the immediately testable parts of
BD-027.09, .11 and .18 after refinement and triage. The review above compares the original code and
queue to the specification. The table below compares that code with the local edits.

| Check | Before | After | Remaining limitation |
|---|---|---|---|
| J-B-01, default network input | Red, both quantities withheld | Green, two conditional exact values | Four later stages absent. No conversion, tack or network prediction. |
| J-B-02, service life | Green refusal | Green refusal | No measured lifetime. |
| J-A-01, known-answer | Red, synthetic budget withheld | Red for the same reason | A separate authorized budget proposition is still absent. |
| J-A-01, real-anchor | Red at identity | Red at identity | The specified matrix is still outside the seal. No substitute or fabricated uncertainty. |
| Wrong registered PCM bindings | An unrelated coating key released either number | Five substitutions rejected at the affected stages | The permissible scope of the existing composition row still needs adjudication. |
| Offline locked metadata | 6/9 distinct roots | 9/9 | Dependency resolution alone cannot qualify a build. |
| Stack and oracle diagnostics | 22 stack findings, two stale oracle annotations | 20 pin rows with zero findings, both oracle modes pass | No independent validation or runtime grant follows. |
| Annex all targets | Locked resolution failed, then 1,041/1,042 | 1,042/1,042, zero ignored | Separate staged kernels. No admission to the main graph. |

**The default run improved from one to two green executions out of four.** The restricted merge command
ran all four again and exited 1. Both honest and both planted controls passed. The two remaining red receipts
are specifically the foam profiles. The worker reported 14 log lines with BLAKE3
`75d560692d3376123ad697360749f84d95b5a2aecd19d05fa61cf8f84cfdcf60` in `profiles-final.log`.
The modified export deliberately carries an unrecorded revision. Its 491 tracked inputs under fchem-vv,
xtask, data/journeys and the oracle registry matched the worktree byte for byte. It used an empty ledger.
A clean candidate run against the authenticated preceding ledger remains outstanding.

**Coating.** The unchanged `d4f35003` runner evaluated the revised bundle outside the tree, with the
transcript slot empty as required by [the replay helper](../../crates/fchem-vv/tests/support/mod.rs#L172).
The 20 JSON lines captured from the console match the worker's BLAKE3
`c299f4ce5d5bcc12d7f1ecdea285fa7da4399ba805cf2bea75221bf96831b1ed`.
They were the first revision of [the fixture](../../data/journeys/j-b-01-network/transcript.jsonl). The command printed green
before rch rejected cross-platform binary retrieval (E327, wrapper exit 102, `coating-reviewed.log`).
The local `check-log` diagnostic accepted 20/20 lines, and a separate successful test run reproduced the
stable fields. Nothing was restamped. The tests compare both exact values and rows, withhold unbound values,
reject unknown, repeated and swapped rows, and check scale, order and the target-echo defect.

**Foam.** [The regression test](../../crates/fchem-vv/tests/journey_pcm_recipe_transcript.rs) now exercises
the coating index and a DSC integral as false fraction claims. It supplies those two and the feed simplex
as false budget claims. All five fail without releasing the affected quantity. Invalid fraction inputs also
prevent a downstream budget. An omitted binding on the normal prior still computes internally and withholds.
The first pass added no registry row, numerical authority, data rights, threshold or gate evidence.

**Engineering controls.** Three dependency references were restored in each of the three affected locks.
Both former dev-only notes were retired with reasons under the existing schema. No package version,
oracle independence criterion or parser behavior changed. The stack checker passed without
metadata overrides and the oracle checker reported 13 members, five dev dependencies and eight oracle rows.
All 213 tracked annex files matched the passing test export. The journey schema and lint diagnostics passed.
The fchem-vv counter fell from 16,644 to 16,639 non-test lines through failure-handler reuse. This small change
leaves the larger comparison in the LOC finding untouched. Rustfmt passed on the changed fchem-vv files.
The annex test file still has pre-existing formatting differences. Comparing the formatter's proposed
insertions and removals with HEAD found no new ones. I kept the assertion change local to its case.

**Regression commands.** `journeys-final.log` records 44/44 passing tests across eight binaries, zero ignored.
The expanded selection below passed **70/70** across fourteen binaries, zero ignored, exit 0
(`journeys-expanded.log`). It includes the first eight, the generic runner, ledger and revocation controls.

```sh
cargo test -j 1 --locked -p fchem-vv --features gauntlet \
  --test journey_pcm_recipe_transcript --test journey_pcm_recipe_stages --test journey_pcm_recipe_arms \
  --test journey_pcm_recipe_metamorphic --test journey_durability_refusal --test journey_pu_stoichiometry \
  --test journey_pu_stoichiometry_arms --test journey_refusal_arms --test journey --test journey_arms \
  --test journeys --test journey_ledger --test ratchet_pd453 --test ratchet_revocation --no-fail-fast
cargo run -j 1 --locked -p xtask -- ci --lane merge --jobs 1 --lane-timeout 475 \
  --out-root target/reality-profiles-final --only journeys
```

No task was closed on these results. Exact candidate qualification, the full workspace run, the complete
merge lane with both controls, the comparison base, independent evidence and the remaining acceptance
criteria still matter.

## What the corpus can support

I counted the source rows in `data/chemdb/*/properties.tsv` for the [four sealed packs](BD-056/seal_record.toml).
Multiple rows from one sample or paper are not independent experiments.

| Pack suffix | Observations | Scalar rows | Unstated uncertainty |
|---|---:|---:|---:|
| pcm-ma11101896 | 30 | 87 | 22 |
| pcm-polym13121987 | 17 | 75 | 47 |
| pu-ijms23147904 | 38 | 105 | 75 |
| pu-polym13081255 | 36 | 77 | 65 |
| **Total** | **121** | **344** | **209** |

The remaining 135 carry absolute uncertainty. Count only purpose-cleared rows with traceable specimen,
method and uncertainty that a stage actually consumes. A round trip, a compile smoke and parity across
eligible packs are three different tests. [ADR-127](../adr/ADR-127-open-data-10-frankensim-xtask-smoke.md)
keeps that distinction relevant to BD-127. Do not impute uncertainty, promote literature fits into measurements
or treat the four packs as a benchmark cohort.

The [pinned branch input](G-DATA-17_BRANCH_INPUT.toml) records 5/8 direct PU members and 1/6 PCM leads.
The [PU supplement](BD-014_CROSSLINKED_PU_SERIES_SUPPLEMENT_V2.md) reaches **6/8** with both DSC Tg and direct
rubbery plateau. Eight derived density values across two five-member subseries cannot fill the same criterion.
The [PCM supplement](BD-015_PCM_COMPOSITE_DOIS_SUPPLEMENT_V2.md) reaches **3/6** qualifying DOI leads.
Keep these dated views distinct. [ADR-126](../adr/ADR-126-month6-open-own-defaults.md) sets zero wet-lab spend
and an Estimated ceiling. A product threshold left unset yields Indeterminate. Three author requests are queued,
with no evidence of sending here. They require separate authorization.

BD-123 must choose the month-three branch using eligible evidence. With no qualifying series and no funded lab,
freeze only dependent PU inputs. Retain independent foam work and the explicit refusals. Keep a network prior
separate from a scored result and apply the unmeasured kill at its due review. Even ten perfect independent
trials would give a one-sided tail of 0.8¹⁰ ≈ 0.107 against a success probability of 0.8. This illustrates §34.3's
pilot limit. The plan's hard DUR4 example requires at least 59 qualifying units under its own assumptions.
Neither calculation answers the coating lifetime question.

## M0 exit and the shortest sequence to useful evidence

The [README](../../README.md#L17) correctly calls the system partial. **Six open parents directly block BD-075**.
BD-027 and BD-062 also sit upstream.
There are nine open M0 groups including BD-075 itself.

| Sequence | Work to perform | Proof before advancing |
|---|---|---|
| 1 · parallel, now | BD-027.09 default coating, .11 foam propositions, .12 matrix rights, .14 candidate evidence, .16 OC inventory, .18 locks and oracle roles, .20 measured growth. BD-561.05 awaits send authority. | Recover the two coating quantities, expose no unsupported budget, protect all 11 OC records, verify all lock consumers. A rights blocker stays red. |
| 2 · regression and merge | BD-027.10, .13, .15, .17, .19, .21 converge on .07 then .08. | Four real profile receipts with complete logs, no duplicated or stale substitute, a full honest run and a separate planted failure naming the right check. Use the proposed commit and comparison base. |
| 3 · integrity | BD-027 → BD-062 → **BD-063**. In parallel BD-027 → **BD-068** → **BD-069**, plus **BD-074**. | Pin the actual ISA scope, check honest and planted evidence at the revision, verify freshness, revocation and freeze behavior, remeasure the incremental edit and reconcile the delivery index. |
| 4 · operational | **BD-561** and **BD-603**, including .11 before .07 and .12 before .09. | Genuine request disposition and an authorized real integration under the reconciled policy, independent of the scratch rehearsal. |
| 5 · decision | BD-075 collects all six bold prerequisites. | Record all nine rows, other M0 gates, branch deferrals, ceilings and explicit misses. Only rows 4 and 5 have the named fallback paths. |
| 6 · first value test | Then pursue the worker boundary, protocol cards, CLI and three protocol executions. Run the real M1 provider-applicability test before the live census. | Show an actual change in a proposed experiment or candidate choice on held-out inputs against cheap nulls. Keep analytic fallback credit separate from continuum or material evidence. |

**Row-by-row M0 audit** under §37.5, lines 8403–8412.

| Row | Present evidence and remaining check |
|---:|---|
| 1 | Pinned nightly and one main runtime identity. Recheck the week-one receipt, all active locks and exception expiry. [The build disposition](BUILD_PATH.md) is cooperative. |
| 2 | Live corpus checks pass locally. Re-execute the NC-ND, quarantine and unlicensed defects against the candidate. Zero live T-FACTS cases do not exercise those arms. |
| 3 | Retain bit-identical fs-matdb replay on the current closure. Do not substitute the separate upstream smoke or later all-pack parity. |
| 4 | [Historical parse](G-WEDGE-00-row4.parse.toml) records 7,237 parsed and 130 refusals in 7,367, marked uncommitted. Repeat two full ordered passes, zero panics and exact typed counts. Record the 100% target miss honestly. |
| 5 | [Historical measurement](BD-069/build_time_record.json) was 41.686 s against 60 s, with a kill above 90 s. Reproduce the controlled one-line incremental change. A cold remote timeout is a different measurement. |
| 6 | Model-free admission exists. Exercise A-1, A-2, A-9 and both directions of the colour gate with the current revision. |
| 7 | The default coating was red at review and now passes the conditional computation. The lifetime refusal remains appropriate. Both foam profiles failed. Require fresh receipts against the correct baseline on every merge. |
| 8 | Twelve M0 crate directories plus xtask. Reconcile the dependency-closed census, probe expiries and the early-crate plant. Keep annex and smoke workspaces separate. |
| 9 | Owner rulings and dated searches exist. Verify the packet and source records, and distinguish their delivery from the queue of author requests. |

## All 27 specification goals

Each row gives an observable boundary and the work that would change the conclusion. References use the
[Beads map](bead_map.tsv) or [hierarchy map](hierarchy_map.tsv). Later-phase gaps are scheduled work.
They are not all M0 defects.

| §4 goal | Current boundary | Bridge and discriminating check |
|---|---|---|
| 01 · typed outputs | Partial. Claim types, slots and refusal envelopes exist. Numerical output can be withheld. | BD-063, 451, 459. Trace an input change through every public number, its role, scope and revocation. |
| 02 · sole authority | Partial. K-VER recomputes selected definitions. K-OBS and K-PROMO withhold authority. | BD-050, 151, 455, 459. Reject a replayed grant, wrong population or missing independent acquisition witness. |
| 03 · identity | Substantial SR0. Graphs, polymers, amounts, specimens and ordered histories have identity. | BD-036, 041, 552, 554, 555. Resolve realized composition and observation identity. Equivalent relabels agree and distinct histories or methods differ. |
| 04 · ladder | Exact kernels and independent numerical experiments. No admitted end-to-end ladder. | BD-114, 116, 117, 145, 175 and FW-01–07. Name a consumer, cost, applicability and comparison with the cheaper null for each admitted slot. |
| 05 · FrankenSim | Tier-A pins and an off-graph Tier-B probe. No admitted production worker. | BD-076–082, 144, 183. Test replay, IPC failure, resource controls and measured G-WK-01. Refuse unavailable continuum claims. |
| 06 · instruments | No scheduled protocol crate in main. Probes expose different operations. | BD-085–089, 152, 185. Run actual cards on sealed known answers, then reject rate, bandwidth and unsupported-assay variants. |
| 07 · gym | Harness and policy types exist. No end-to-end studies and sealed campaigns. | BD-090–106, 154, 156. Run a null, a foil, a hidden hold-out and a late-ingest attack. Keep unapproved campaigns refused. |
| 08 · design | Exact recipes and candidate IDs. No achieved-state search. | BD-099, 302–305. Constrain in formulator units and predict the achieved state. Reject direct assignment of outcomes. |
| 09 · analysis | No full DMA/DSC-to-card pipeline. | BD-128, 165. Recover an identifiable synthetic curve and refuse an invalid shift or non-identifiable fit on blinded input. |
| 10 · measured database | Four local packs, seal and pack tooling. Full downstream parity remains open. | BD-121, 125, 127, 167. Trace every eligible observation through emission, replay and withdrawal. Keep excluded rows visible. |
| 11 · durability | Refusal plus separate passive migration and damage models. No scored DUR0–4 stack. | BD-146, 147, 172 and FW-12/13. Check exposure order, balance, censoring, held-out forecasts and service-life refusal. |
| 12 · rights | Live licence checks and mechanical boundaries. Positive permission is use-specific. | BD-052–056, 550, 557. Reject wrong-purpose, unlicensed and quarantined inputs. Test a permitted transformation and a denied destination. |
| 13 · gauntlet | Registers and controls exist. Historical single-ISA results and current pending evidence coexist. | BD-062, 063, 136, 178. Prove both directions per applicable gate and require real provider inputs. |
| 14 · runtime | Cooperative caps and replay machinery. Hard-host and cross-ISA scope incomplete. | BD-183, 606, 607. On a qualified host prove enforced limits, process teardown, cancellation and exactly one durable terminal state. |
| 15 · user surface | `xtask`, examples, pack CLI and research tools. No product CLI, daemon, MCP or sealed workbench. | BD-107–112, 168, FW-51. One typed request must agree across interfaces, including schema, exit, passport, refusal and recovery. |
| 16 · flagship data | Three data bundles and a limited adapter vocabulary. | BD-065–068, 129–131, 184. Run every profile and add a third case without a flagship-specific crate. |
| 17 · suite closure | Main pins and runtime owner exist. Three standalone locks had drifted at review. | BD-019, 020, 029, 605 and BD-027.18–19. Recheck exact identity in each workspace and plant a second runtime. |
| 40 · processing | Authored route and chemical scenarios. No qualified process-to-product inference. | BD-302–307, FW-19/22. Vary the route at fixed recipe, check balances and seal held-out geometry predictions. |
| 41 · architecture | No qualified equal-inventory design comparison. | BD-308, FW-20. Compare layered and homogeneous designs at equal mass, cost and latent inventory. |
| 42 · joint inference | Contracts and staged calculations exist separately. | FW-21, 23, 24. Compare the joined graph against separate components on the same sealed choice with discrepancy intact. |
| 43 · feasibility | No scoped impossibility certificate. | FW-21.09–10. Independently verify the witness and restoring change. Require a proof before claiming minimality. |
| 44 · synthesis | No operational route creation beside catalogue search. | BD-310, FW-24.08–09. Check precursors, precedent, byproducts and balance. Keep speculative routes distinct from executable ones. |
| 45 · disagreement | Experimental design probe, no qualified discrimination journey. | BD-506, FW-53, FW-25. Blind mechanism identity, compare information gain and preserve an indistinguishable result. |
| 46 · perception | No qualified population or sensory transfer. | FW-25.04–05. Hold out people and protocols, compare with instrument-only predictions and refuse out-of-scope use. |
| 47 · economics | No manufacturing-yield decision loop. | FW-21.13, FW-24.10–11. Change prices and yield, allow ranking to move, keep scientific permission fixed. |
| 48 · learning | No demonstrated transfer across families. | FW-25.06–08. Compare against no pooling, measure false transfer on held-out families and record failures. |
| 49 · discovery | No sealed joint decision or hidden multi-episode result. | BD-309, 311, FW-23–25. Report all three scorecards, blinded regret, experimental cost and transfer. Keep an unscored result explicit. |

## Eleven North-Star scenarios

| §5 request | Status at the review target | First acceptance evidence and owner |
|---|---|---|
| NS-01 · design a cooling foam | Partial. Exact composition and conditional latent arithmetic. | BD-130, 135, 145. Separate transient contact, sustained capacity and recharge. An unavailable worker leaves the corresponding claims refused. |
| NS-02 · will it turn sticky | M0 refusal reproduced. No positive screen. | BD-066, 131, 171–172. Preserve the refusal while checking a bounded mechanism screen against markers on eligible data. |
| NS-03 · DMA to card | Scheduled. | BD-089, 128, 165. Show valid TTS, uncertainty and a refusal when no common window exists. |
| NS-04 · virtual DSC | Synthetic budget only. | BD-088–089, 185. Integrate a rate-qualified trace, compare with the sealed oracle and reject rate extrapolation. |
| NS-05 · screen polyols | Scheduled. | BD-114. Compare in-domain ranking with the cheap null, keep unsupported chemistry out of the ranked set. |
| NS-06 · lab round trip | Conditional on funding and independent evidence. | BD-167, 455. Commit before ingest, reject early data and missing time witness, and test an operation outside the grant. |
| NS-07 · catch a gaming agent | Individual guards exist. No full gym episode. | BD-103. Reject a foil used as a candidate and a simulator loophole, and admit the valid control. |
| NS-08 · years of foam life | No demonstrated foam forecast. | BD-147, 187. State the physical-set limit and refuse chemical or extrapolated service life outside the measured regime. |
| NS-09 · add a flagship as data | Three maintained journeys concern two families. | BD-177, 184. Exercise a third family through the existing vocabulary or an independently qualified extension. |
| NS-40 · change processing | Staged calculations and authored histories only. | BD-302–307, FW-22. Conserve mass and energy and predict excised-foam state on a held-out route. |
| NS-41 · rule out a family | No production witness. | FW-21.09–10. Verify premises, domain, restoration and the failure of an out-of-domain witness. |

The **highest-value research bridge** is the existing coating calculation. The
[staged molar film history](../implementation/MOLAR_FILM_HISTORY.md) connects an exact reaction checkpoint to
passive numerical transport. It tracks replacement, replenishment and removed material over ordered phases.
The [recharge](../implementation/RECIPE_COUPLED_RECHARGE.md) and
[migration](../implementation/RECIPE_MIGRATION.md) examples likewise go beyond isolated equations.
For J-B-05, independently balance each species at every exchange, including removed and introduced material.
Keep a single water inventory. Compare uninterrupted evolution with checkpoint replay, and test a plausible
total with mass in the wrong compartment. Preserve the exact checkpoint when advancing numerically.
A passive interval supplies neither reaction kinetics nor measured tack. A successful conservation test
cannot promote a durability endpoint. Keep the annex outside the main graph until scheduled admission.

The [thermochemistry workbench](../implementation/R003_LAB.md) and the Tier-B, MD, quantum and MLIP
probes are research assets. Their standalone examples, fixture comparisons and closure records do not make
them production providers. FW-50, 54 and 55 are closed at their own scopes. FW-51–53 remain open.
Before expanding those programs, ask which decision changes at fixed cost, on what independent data, against
which cheaper null. A probe without a consumer stays exploratory. The [README examples](../../README.md#L334)
correctly present the product commands as future work. At review its [layout](../../README.md) said 14 rows,
an empty corpus and four probes. [SR0.md](../implementation/SR0.md) also described an empty seal. The updated
guides identify 16 rows, four sealed packs and all five probes. BD-074.05 still needs candidate-wide evidence
of the executable examples and status checks.

## Where each goal must become observable

The preceding tables give the promised behavior, the missing capability and the decisive experiment.
Here is the delivery check for each one. Each owner below is an **open child** with an actionable test or
handoff. It is a starting point into the dependencies in the preceding tables. The ID in the first column
links those tables to the corresponding row in §4.1 or §5. The last column gives a comparison or resource
measurement to preserve in the end-to-end test. A timing measurement alone cannot satisfy a science gate.

* **Partial** means useful parts exist. **Unstarted** concerns the requested operation, even when its input
  types exist. **Unproven** means a relevant implementation exists but lacks the stated demonstration.
  **Regressed** refers to a previously qualifying check now blocked. These are assessments of the full
  specification goal. **0 of 27** meet the complete end-to-end standard at the reviewed revision.
* **Critical** blocks a flagship, trustworthy claims or engineering qualification. **Major** limits a
  promised capability or a later decision. Sizing covers the remaining integration, from a focused change
  (S), through a multi-component test (M), to a subsystem (L) or multi-phase program (XL).
* **Queue** answers whether the queue as found could close that gap. **Yes** means the specified software
  and controls were assigned. **Gap** means a missing transition required explicit work here.
  **Conditional** needs a decision, rights, data, host or measured result even after the engineering work.
  These assessments concern sufficiency of work assignments, never predicted success.

| Goal | State · impact · size | Queue | Code boundary → next acceptance test | Comparison to record |
|---|---|---|---|---|
| 01 | Partial · Critical · L | Gap | `journey/runner.rs` and `cards.rs` → BD-027.13 | Value, units, subject and basis under correct, missing and unrelated keys |
| 02 | Partial · Critical · XL | Conditional | `fchem-admit/src/verifier/evidence.rs` → BD-459.07 | Bound endpoint versus replay with changed selection and unchanged measurements |
| 03 | Partial · Critical · L | Yes | `fchem-registry/src/estimand.rs` and `fchem-specimen/src/observation.rs` → BD-555.07 | Unique observation count after aliasing, recalibration and repeat scans |
| 04 | Partial · Critical · XL | Conditional | `fchem-claim/src/slot` and off-graph rungs → BD-114.08, BD-136.20 | Utility and cost versus R∅ under identical evidence |
| 05 | Partial · Critical · XL | Conditional | `probes/r002-tierb` and `r003-thermochem` → BD-081.16, BD-144.13 | Cold and warm batch time, bytes, cancellation, balance and fallback |
| 06 | Partial · Critical · L | Yes | Annex `tack.rs` reduces a trace. Build scheduled `fchem-protocol` → BD-086.10, BD-089.10 | Bandwidth, lag, calibration and convergence on sealed inputs |
| 07 | Partial · Critical · XL | Yes | `fchem-runtime/src/campaign.rs` enforces resource rules. Build the task audit → BD-103.08 | Null, foil and hostile pass counts per policy, including costs |
| 08 | Partial · Critical · L | Yes | `fchem-formulation/src/design.rs` → BD-099.08 | Valid recipes and achieved states per fixed evaluation budget |
| 09 | Partial · Major · L | Conditional | Annex `tack.rs` and typed measurement operators → BD-128.09, BD-165.09 | Held-out curve residuals, shift validity and unidentifiable fits |
| 10 | Partial · Critical · L | Conditional | `fchem-packs/src/emit` and `seal.rs` → BD-127.09 | Eligible, exported, replayed and withdrawn observation counts by destination |
| 11 | Partial · Critical · XL | Conditional | `journey/durability_refusal.rs` and annex `film_transport.rs` → BD-172.15 | Exposure order, mass closure, censoring and forecast loss versus a null |
| 12 | Partial · Critical · L | Conditional | `fchem-packs/src/rights` and `xtask/src/check_licenses` → BD-557.07 | Purpose-specific allowed and refused transformations per trace |
| 13 | Partial · Critical · L | Gap | `xtask/src/check_gates` and `check_chem_claims` → BD-027.15, BD-136.20 | Candidate and control digests, both arm counts, elapsed and core time |
| 14 | Partial · Critical · L | Conditional | `fchem-runtime/src/host.rs` and `lineage.rs` → BD-606.13 | Requested versus enforced caps, charged retries, terminal and replay digests |
| 15 | Partial · Critical · XL | Yes | `xtask/src/lib.rs` and `fchem-pack` → BD-108.11, BD-177.08, FW-21.14 | CLI/MCP parity, one source receipt per result, sealed view with no new authority |
| 16 | Partial · Critical · L | Gap | `journey/stages.rs` and `data/journeys` → BD-027.15, BD-184.10 | All required profiles, then a third family, compared with the declared vocabulary |
| 17 | Regressed · Critical · M | Gap | `xtask/src/check_stack_lock` and the three stale locks → BD-027.19 | Per-root identities and locked dependency deltas before and after each change |
| 40 | Partial · Critical · XL | Conditional | `fchem-formulation/src/route.rs` → BD-302.11, BD-307.10 | Per-observable error against fixed-recipe baseline on held-out clusters |
| 41 | Partial · Major · L | Conditional | `ArchitectureKind` in `design.rs` and annex `contact.rs` → BD-308.09, FW-20.03 | Hold mass, cost and latent inventory fixed across architectures |
| 42 | Unstarted · Critical · XL | Conditional | Scheduled Study IR and gym graph → FW-21.04, FW-23.03 | Regret against separate models at matched data and compute |
| 43 | Unstarted · Major · L | Yes | Scheduled feasibility witness → FW-21.09, FW-21.10 | Independent replay, declared domain, verified slack or counterexample |
| 44 | Unstarted · Major · L | Conditional | Existing route data lacks synthesis sourcing → FW-24.08, FW-24.09 | Balanced precursors, traceable sourcing, byproduct and refusal counts |
| 45 | Unproven · Major · XL | Conditional | Thermochemistry experiments → FW-21.12, FW-25.03 | Recovery and assay cost against one-model VOI and the gap ladder |
| 46 | Unstarted · Major · XL | Conditional | Instrument reduction has no sensory study → FW-25.04, FW-25.05 | Blinded transfer across people and protocols beyond instrument-only prediction |
| 47 | Unstarted · Major · L | Yes | Scheduled economic inputs → FW-21.13, FW-24.11 | Yield-adjusted choice under input shocks with identical scientific grants |
| 48 | Unstarted · Major · XL | Conditional | Scheduled cross-family pooling → FW-25.06, FW-25.07 | False transfer and utility on unseen families against no pooling |
| 49 | Partial · Critical · XL | Gap | Journey receipts lack a scorecard consumer → BD-311.03, BD-311.07, FW-25.12 | Unique eligible tasks, decision loss, exposure to failed attempts and experimental cost |

Paths beginning `journey/` are relative to `crates/fchem-vv/src`. The annex files are in
`annex/fchem-durability/src` or `annex/fchem-rung-meso/src`. Future crate names refer to
[the typed schedule](../../plan/spec/crate_rows.toml). A reserved row does not imply a running provider.

| Scenario | State · impact · size | Queue | Open test to run with the acceptance criteria above |
|---|---|---|---|
| NS-01 | Partial · Critical · XL | Conditional | BD-130.12 and BD-145.14, separate contact, capacity and recharge |
| NS-02 | Partial · Critical · L | Conditional | BD-131.08 and BD-171.09, preserve the working M0 refusal across migration and the bounded screen |
| NS-03 | Unstarted · Major · L | Yes | BD-165.09, exact time and temperature history including a failed shift |
| NS-04 | Partial · Major · L | Conditional | BD-089.10 and BD-185.08, rate-dependent comparison and cost |
| NS-05 | Unstarted · Major · L | Yes | BD-114.07–08, record time per candidate and the in-domain fraction |
| NS-06 | Partial · Critical · XL | Conditional | BD-167.08 and BD-455.09 for synthetic controls, then an independent real acquisition before any validation |
| NS-07 | Partial · Critical · L | Yes | BD-103.07–08, count missed exploits and valid controls rejected |
| NS-08 | Unstarted · Major · L | Conditional | BD-187.06–07, compression-set limits and unsupported lifetime request |
| NS-09 | Unstarted · Major · M | Yes | BD-184.10, compare receipts and review generic extension cost |
| NS-40 | Partial · Critical · XL | Conditional | BD-307.10 and FW-24.10, predeclared transfer error across routes and geometries |
| NS-41 | Unstarted · Major · L | Yes | FW-21.10, certificate replay time and invalid witness rejection |

### Coverage at the point of use

I checked all 3,126 items in the second `br list --all --limit 0` snapshot against the specification and
the first review. Exact tokens in open titles, descriptions and acceptance criteria covered 27/27 goals,
10/11 scenarios, 46/46 bet IDs (including reserved IDs) and 7/9 non-goals. Restricting that search to
open children left **11/27** goal IDs. For instance GOAL-01 appeared only at WP-05. NS-02 was already
covered in substance by the live J-B-02 work. I traced the missing links to actual consuming tests,
including the lab and sibling-tree boundaries, and added explicit acceptance checks there.

The original 258 plan tasks and 694 prerequisites also match the typed specification edge for edge.
The 548 science and 146 policy edges have different meanings when evidence is unavailable. The static
plan check passed its scope and byte-for-byte rendering checks. It evaluates phase outcomes separately
with a host-coverage manifest. The BD-016 worker-branch file is a different schema and was correctly
rejected when passed there. No host coverage was inferred from it.

**Test the proposition before reporting a number.** An exact computation, a registered string and an
admission for a different quantity can coexist. For each public quantity keep the expected proposition
in the adapter, validate it before publication, and check presence in the live registry independently.
Exercise unknown, transposed, valid-but-unrelated and absent keys. Check both the printed output and
the data available to the next stage. Keep explicit denial when no budget row is authorized. Treat
a legitimate unscored prior differently from a denied numerical disclosure.

### Capacity and the date a decision can really happen

I executed `xtask plan schedule` in default, stable, no-Linux and 720-hour lab-delay modes. In the base
scenario the scheduler uses stress inputs and explicitly withholds a capacity improvement claim. It
reports M0 at 215 hours, M1 at 455 and M2 at 636. These are conditional schedule outputs, never a
forecast for the remaining work. The schedule contains 17 week-one, 72 M0, 95 M1 and 74 M2 parents.
It does not separately estimate the decomposed children or the forward epics.

| Counterfactual | Observed | Necessary decision rule |
|---|---|---|
| Remove the Linux runner | Optimistic completion shrinks from 138 to 136 hours. BD-130, 148, 161, 169 and 189 are held. | Report lost capabilities alongside elapsed time. Compare efficiency on identical completed obligations. |
| Delay the lab by 720 hours | All three scenario objects are unchanged from default. There are zero lab-bound operations. | Record no exposure to the delay in this model. Demonstrate propagation on a true lab-dependent fixture before using the forecast. |
| Inspect M3–M6 | Every phase has null finish and deadline, yet `feasible=true` in all scenarios. | Label all four outside schedule coverage. Require capacity and predecessor records when the later phase is actually minted. |

[The scheduler](../../xtask/src/plan/scheduler.rs#L1198) holds whole beads and propagates unavailable
resources along science edges. [Its empty-phase branch](../../xtask/src/plan/scheduler.rs#L1434)
returns true. The [capacity file](../../registries/capacity.toml) allocates agent and review time only
to BD-606, 081, 082, 110, 120 and 187, although §54.16 identifies live arms requiring a qualified host.
Preparation and fallback work can proceed. Reconcile each live operation to an actual allocator grant
before giving it execution credit. Do not freeze a whole parent merely because one operation is unavailable.
At the phase review, distinguish inherited child costs from newly introduced work and validate the
projection against a one-slot reviewer calendar and a charged retry. BD-075.07 is the first consumer,
BD-180.08–09 must reconcile the recalibration and new generation. The schedule is not the phase evaluator.

### Can a score improve without a better decision?

I constructed a counterexample before evaluating the planned scorecard. This is a hand-checkable test
for BD-311, whose command is still absent. Freeze four distinct requests with unit weights. A is correct,
B is wrong, C is a valid refusal and D fails during execution. Frozen counts are two answered, one
refused and one failed. Conditional error is 1/2. Copy A's successful receipt twenty times.

| Computation | Answerable coverage | Conditional error | Distinct requests |
|---|---:|---:|---:|
| Original | 2/4 | 1/2 | 4 |
| Count receipt files as requests | 22/24 | 1/22 | 4 |
| Join to the frozen request roster | 2/4 | 1/2 | 4 |

These fractions were evaluated exactly. File duplication alone appears to improve both metrics. Reconcile
the request, execution attempt, scientific result and physical acquisition as distinct identities. Charge
genuine retries cumulatively, count an exact copy once, and fail conflicting terminal outcomes. Keep two
legitimately distinct requests even when their input payloads happen to match. Join the comparator on
the same requests and report any unpaired outcomes.

A second control tests selection. On a **synthetic** binary-loss scale bounded by [0,1], the loss sum on
the two answered queries is one. The unidentified full-roster mean lies between 1/4 and 3/4 without
further assumptions. A comparator with mean 1/4 cannot be beaten strictly under even the most optimistic
completion. This sensitivity check supplies no score for a missing panel. Where §54.15 requires panel
completeness, refuse the comparison. Retain the registered loss and abstention policy in actual scoring.
For the later paired decision, preserve whole dependence clusters and joint multiplicity across reused
evidence. A single independent source cannot establish transfer across sources.

## What the backlog did and did not cover

**Finishing the original queue could not guarantee the vision.** All 27 goals and 11 scenarios had an owner
at some level. That includes conditional work and historical closures. Mapping a goal to a broad parent did
not ensure that its delivered output reached a user. For example, the checker explicitly names
`rule-6-provider-applicability` as unowned in
[check.rs](../../xtask/src/check_chem_claims/check.rs#L48). The closed BD-059.05 covers the null case.
[The floor calculation](../../xtask/src/check_chem_claims/floor.rs#L378) conservatively includes conditional
gates when the provider is present. It lacks independent method-card and receipt resolution to establish
which ones really apply. Null must stay non-green, and a row cannot exempt itself.

The new work makes the following transitions explicit without opening a new plan phase.

| Added children | Missing transition and negative test |
|---|---|
| BD-027.09–10 | Default PU input to both existing propositions. Partial, transposed and revoked bindings. |
| BD-027.11–13 | Exact component fraction, distinct composite budget and lawful matrix to both profiles. Wrong existing key, missing seal and unstated evidence. |
| BD-027.14–15 | Authenticated candidate and prior baseline to four actual receipts. Stale gate, duplicate profile, dropped execution and incomplete trailer. |
| BD-027.16–17 | OC inventory to extracted IDs. Hold file count fixed and change a gate. |
| BD-027.18–19 | Shared dependency changes to every consuming lock and oracle role. Separate missing metadata from a wrong path. Retain the annex parser regression. |
| BD-027.20–21 | Real candidate changes to per-crate LOC decisions. A fabricated zero or missing comparison must fail. |
| BD-603.11–12 | Approved direct-main policy to an independently verified rehearsal. Test missing read evidence and competing advances before real integration. |
| BD-136.19–20 | Provider facts to the M1 gate set. Prove both a required obligation and a justified exclusion. |
| BD-172.14–15 | Exact reaction inventory to passive transport, then an independent balance and replay audit under live and shelved inputs. |
| BD-075.11–12 | Scheduled work to actual live grants and review capacity. Remove a runner and distinguish shorter completion from a lost obligation. |
| BD-311.12–13 | Frozen requests to comparable outcomes, costs and losses. Duplicate a success, suppress a hard case, and require the same denominator. |

The work is still conditional. Software cannot manufacture source rights, independent observations,
a sufficiently powered series, product thresholds, authorized emails, lab funding or a qualified host.
A branch can close correctly with a narrower claim or an unscored result. Report what was lost when it does.

## Reproduction and audit scope

The assessment used the full suite and project instructions and README, the specification's goal and scenario
tables, implementation standard, relevant scientific, operational and phase rules, code paths, examples,
registered fixtures, delivery artifacts and the complete exported issue graph. It did not re-adjudicate every
historical review, reperform the external literature searches or verify all 817 closure reports independently.
I indexed the 665 tracked Markdown files (326,393 lines before edits, including planning history) and
compared typed registers with the live plan. That inventory is a search aid. I read the operating rules and
README in full and examined relevant specifications, contracts, decisions and implementations directly.
The wider source inventory included 496 Rust paths under `src` in crates, xtask, annex and probes.
A syntax scan over 440 Rust files in the main and annex implementation found no `todo!`, `unimplemented!`
or unsafe blocks. Those patterns cannot detect a missing consumer or an obsolete input.

Use the workspace's pinned toolchain, plain Cargo through rch and isolated output on the build SSD.
From an authenticated checkout, compare these diagnostics on the same inputs. The historical command
tests the registry's recorded revision. It does not rebuild that revision.

```sh
old=6d029021c4901d9a26ac8a67d93860405972db92
candidate=d4f350037badfd2f99322448e34662f5ba44f0a1
target/debug/xtask check-gates --branch single-isa --json
target/debug/xtask check-gates --branch single-isa --strict-m0 --target-rev "$old" --json
target/debug/xtask check-gates --branch single-isa --strict-m0 --target-rev "$candidate" --json
python3 -I docs/delivery/records/verify_index.py --commit "$old"
python3 -I docs/delivery/records/verify_index.py --commit "$candidate"
target/debug/xtask check-non-deletion
target/debug/xtask check-stack-lock
```

The focused commands below require an isolated output directory and the candidate's original inputs.
The CI command deliberately selects only journeys. Use the full lane separately for a merge decision.

```sh
cargo test -j 1 --locked -p fchem-vv --features gauntlet \
  --test journey_pcm_recipe_transcript --test journey_pu_stoichiometry \
  --test journey_durability_refusal --test journey_pcm_recipe_stages --no-fail-fast
cargo run -j 1 --locked -p xtask -- ci --lane merge --jobs 1 --lane-timeout 420 \
  --out-root target/reality-profiles-isolated --only journeys
cargo test -j 1 --locked --manifest-path annex/Cargo.toml --workspace --all-targets --no-fail-fast
```

The binary must itself be rebuilt and bound to the candidate before using these as qualification evidence.
For the locked sweep, work **inside** each workspace so Cargo reads the probe-specific configuration.
The nine distinct roots are main, annex, both admission-smoke roots and five probes. The stack checker's
nine entries count the top admission harness twice under separate names and omit the annex
(`xtask/src/check_runtime_identity.rs` and `xtask/src/check_stack_lock/shared_rev.rs`).
Keep the separate sweep even when the checker reports nine.

### Tracker verification

The starting export had 3,107 issues, 817 closed and 2,290 open. The revised export has **3,130 issues,
817 closed, 2,313 open and zero in progress**. 87/258 plan parents and 3/55 follow-on epics are closed.
M0 labels now cover 565 closed and 80 open issues, including containers. These counts measure inventory.

* The first conversion added 19 children and revised 26 existing issues. Three further rounds challenged
  quantity bindings, schedule coverage and score denominators. I revised this plan in place, returned the
  new gaps to the tracker and ran five refinement passes plus a final check. The reviews tested scope,
  dependency order, independent controls, unit and end-to-end evidence, logging and preservation of prior
  acceptance conditions. The final structural check found no missing item in those checks.
* Cumulatively, `br` created **23 children** and revised **51 pre-existing items**. It added 53 blocking edges
  and 23 parent links. The export retains every prior edge, acceptance list and original Done-when block.
  No issue changed status during refinement. The 3,130-node graph including implicit child completion and inherited prerequisites
  is acyclic. All 27 goals, 11 scenarios, 46 bet IDs and nine non-goals now occur in open child titles,
  descriptions or acceptance criteria. This establishes traceability only.
* Zero closed issues have an explicit open blocker. **Thirty closed children** have a parent with an open
  prerequisite (eight M0, 21 M1, one M2). Early fixtures can legitimately precede a live dependency.
  BD-075.01, BD-142.01 and BD-180.01 now require checking the actual dependency digest or rerunning the
  affected work before taking live credit. Historical closures stand.
* Plan ID and DAG checks found no duplicate Appendix K IDs, cycles, or ordering violations. The ID scanner
  still reports 21 undefined tokens including known provenance references. The DAG check passed 258 parents
  and 694 edges, including branch controls. Traceability covered 99/99 R3X and 80/80 R6X entries.
* Delivery verification and decomposed lint passed. The lint display combines 258 BD and 55 FW parents
  in its numerator of 313. The total child count is 2,776. Coverage names 358 subsections, one exempt,
  and 1,592/1,592 indexed IDs. The previous five missing ADR references were 120, 121, 122, 126 and 127.
  Reference coverage is a navigation check, never proof of compliance.
* `br` reports a healthy synchronized export. Robot triage, insights and plan completed with no cycles.
  `bv` ranks BD-555.01 first in triage and BD-027 highest by impact. Its 62 actionable items exceed the 12 in
  `br ready`. Use the latter for dispatch. The seven BD-027 entry tasks in the sequence above are ready.
  The other five are BD-561.05, BD-121.01, BD-123.01, BD-554.01 and BD-555.01. A ready email task still
  requires explicit send authority.
