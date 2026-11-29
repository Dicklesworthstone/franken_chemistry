# Round 3 (polishing the granular set): cc_p1

Partition: `planning/beads/partitions/R3_cc_p1.txt`, 67 families (BD-004, BD-020, BD-035, BD-036, BD-039, BD-130,
BD-152 to BD-180 with BD-400, BD-403, BD-404, BD-456 to BD-460, BD-500, BD-501, BD-503, BD-506, BD-301 to BD-311,
BD-352 to BD-354, BD-184, BD-187 to BD-191). Brief: `DECOMPOSE_BRIEF.md`, "Polishing the granular set".

## Families

- BD-035 (3 children): BD-035.03 relabelled `kind:record` -> `kind:receipt` (D1 rulings). Bodies unchanged: the row criteria (a)-(e), the gate table (CG3-01/-02 PD-27, CG3-11 PD-541/PD-33, CGX-04 PD-47, CG5-01 PD-39, CGO-01 PD-60), the IO refusal codes and the budget line match §44.2 row 3, §48.6-§48.11 and §29.6; the corrected G-SUB-11 cite (P-1) and the BD-019 wait (Q-1) are carried; no JSON-lines `bead` field to fix (row checks log commands, not §56.0 events).
- BD-004 (8 children): BD-004.05 now carries the COVERAGE_CLOSURE rows it owed (OPEN-SUB-08, FD-23 to FD-34, §41.1): FD-21 to FD-35 each as its own rev-less row with its §41.3 posture, gate and fallback (replacing "as each §41.3 row"); the §41.1 five postures and the "Not admitted" reopening event per row; the OPEN-SUB-08 default for FD-25, FD-29, FD-30, FD-32, FD-33 (admitted only by a bump PR naming the consumer, enforced by BD-020's rev-less arm); the shape check compares FD-21 to FD-35 with §41.3 and gains a fifth planted negative (FD-25 without its reopening event); superseding acceptance item; long paragraphs rewrapped. BD-004.08: summary log line `bead` BD-004 -> BD-004.08, the rerun counts five planted negatives, superseding acceptance item. BD-004.01-.04, .06, .07 unchanged: clauses, arms (both directions, CGR-06), log fields and [U] defaults check against §41.3-§41.7 and the archive.
- BD-020 (18 children): BD-020.08 summary log line and BD-020.18 close-out log line carried `bead` `BD-020`, now
  their own refs (superseding acceptance items); BD-020.09 names `BD-020.09` for the harness's own runs; BD-020.10-.17
  logged `stage` examples (`rev-planted` etc.) that matched no fixture, now each arm's actual fixture names; BD-020.18
  Inputs gain BD-010's G-SUB-03 drift baseline (the archive's input, otherwise carried by no child); the 120-char line
  in BD-020.18's E2E bullet rewrapped. Every clause, arm, honest control, failure row and budget line checked against
  the archive and §41.4-§41.6, §50.1: carried.
- BD-130 (14 children): D1 rulings cc_d2 Q-08..Q-12 now stated as accepted defaults in .07 (Q-08), .13 (Q-09, both
  dispositions), .05 (Q-10), .12 (Q-11), .08 (Q-12); §38.4/§23.3 contact-transient rules carried (COVERAGE_CLOSURE §38.4
  row routes them to BD-130): .01 declares the loaded state (`contact_pressure`, `compressive_strain`), .04 evaluates
  at it, reports effusivity per contact time, flags points below the validated contact time `out-of-domain` (no code in
  the plan [U]) and states the ER-E0 claim (§6.9), .05 states ER-E0; .12 checks each entry against §40.1's month
  ceilings (COVERAGE_CLOSURE §40.1 row); .03 gains tests for its two untested failure rows (typed construction error,
  watchdog deadline teardown); .07's log names PROT-DSC-02 slow-rate cooling (§38.8 excerpt)
- BD-152 (11 children): coverage rows confirmed as content: PROT-SORP-02 (.07 step 3 and unit test) and
  `FCHEM-PROT-NOT-EQUILIBRATED` (.03 step 5, planted point and twin; .07 step 3 and test; repair "hold to
  equilibrium" per §29.6 L6395); PROT-AGE-04 was named only, so .05 gains a no-observable unit test over its full
  cycle; .02 gains a provider-refusal pass-through test and row (§23.3 aging row, C042), .05 the C042 row; .02–.09
  enumerate the §56.0 log fields (crate and inputs named; .04 `fchem-packs` for the lint arms); .08 gets
  `crate:xtask` (its fixtures live in the xtask test tree)
- BD-036 (17 children): log field `bead` `BD-036` -> each child's own ref in BD-036.07, .09-.16 (with `ts` and
  `run` added where the field list lacked them, and BD-036.14's `inputs` given its seed-record digest); BD-036.01-.06
  and .08 had no JSON-lines line, now one §56.0 line per test fixture (journey null, refusal code where the fixture
  refuses); BD-036.17 `kind:record` -> `kind:receipt` and its summary also written as §56.0 JSON lines; one acceptance
  item per child. Gate rows CG3-01, CG3-02, CG3-11, CGX-04, G-RUNG-01 and the §46.4 hot-path line rechecked against
  the plan: carried, quoted verbatim where they are budget lines.
- BD-153 (12 children): stochastic fixtures now state their sizing: .05 registers system size, seed count and
  per-seed event budget with the finite-size envelope [U]; .07 carries §48.6's AR(1) fixture (φ = 0.9, 20-batch-means SEs
  at 10⁴ and 2·10⁴ steps) in its design step with a stationary start [U] and registered kMC start states (CGR-80); .10
  registers the harmonic sampler's start, step and sample size [U]; .09 gains a thread-cap test for its untested
  `ResourceContract` row; .01–.10 enumerate the §56.0 log fields (crate, inputs, `budget.cores` ≤ 8)
- BD-039 (6 children): log field `bead` `BD-039` -> each child's own ref in BD-039.01, .03, .04 (with `ts` and
  `run` added) and BD-039.05 (whose summary and comparison lines now carry the full §56.0 field set); BD-039.02's
  harness logs the running child's ref (.02 synthetic, .03 controls, .05 full set); BD-039.06 `kind:record` ->
  `kind:receipt` and its summary also written as §56.0 JSON lines; one acceptance item per child. Pin values, the
  OPEN-DATA-05 default and re-verification, App. I's network-use reject, the three-arm table, the TARGET-miss default
  and the out-of-scope list rechecked against the archive and §33.2, §37.5, §53.1: carried.
- BD-154 (9 children): archive drops restored: .02 now scores `J0-touch` with `NULL-2` only under a sealed
  pre-analysis plan (archive acceptance item 2; new edge .02 → .06; unsealed-score test and row) and reports `NULL-2`'s
  margin beside every score (§38.8 stage 9); .04 carries the archive row "missing required null arm (NULL-2/NULL-R)" for
  `NULL-R` (`FCHEM-GYM-NULL-MISSING` test and row); .06 seals a registered `NULL-R` cost in the plan and refuses
  post-hoc metric or cost edits (archive acceptance item 5); .08 drives `J0-touch` under the sealed plan; .01–.07
  enumerate the §56.0 log fields
- BD-501 (10 children): BD-501.01 gains a unit test for its edit-after-seal refusal (failure row untested);
  BD-501.02 gains unit tests for post-hoc exclusion (`FCHEM-GYM-DEVIATION-STRATEGY`, enrollment whole) and for
  `PerProtocolCausal` without preregistered identification assumptions (§25.7); BD-501.03 carries the Done-when's
  "cannot beat chamber-variance floor" as a property test (SE >= σ_chamber = 2.0, df = 2 for any m, r; derived formula
  reproduces 2.0109 and 2.0011) and §25.7's chamber × formulation metamorphic test; BD-501.05 states its stochastic
  sizing (20,000 runs per simulated case, §25.7; estimator, start, no integrator), the full CGR-80 registration field
  list, the worked binomial counts and the `fchem-gate-tolerances.toml` entries, and tests its CGR-05 failure row;
  BD-501.06 gives the arm (c) monotonicity planted defect a construction [U]; .01-.08 and .10 enumerate the §56.0 log
  fields (crate, inputs). Numbers, arms (a)-(e), PD-183a/b, PD-484, refusals and the BD-180 hand-off rechecked against
  §25.7, §50.2 and the archive: carried. Edges and labels correct (BD-108 is in the ancestry).
- BD-460 (7 children): BD-460.04 gains the edge to BD-460.03 (its helper prints the tipping point for a
  non-positive margin; .03 was cited but not an input) and unit tests for `None`, an empty set, the compile-time guard,
  the non-positive-margin form and the source scan its acceptance list named; BD-460.02 tests its NL-07 failure row
  (no path to colour, ER or grant); BD-460.03 marks the bisection bracket width [U]; BD-460.06 Inputs name BD-065 and
  BD-129 for `data/journeys/j-b-01-network/` (§37.2, §37.4), with an ancestry edge to BD-129; .01-.05 and .07
  enumerate the §56.0 log fields. Worked case (e = 3; +1.0 at 2.0, -0.5 at 3.5), G-CLM-74's three arms, PD-178, the
  refusal and the out-of-scope lines (BD-562, G-GYM-511) rechecked against §11.3, §11.4 and the archive: carried.
- BD-458 (8 children): BD-458.01 unit test for unattested provenance stored as `Unknown`; BD-458.03 unit tests for a triggered diagnostic on clean classes and the `threat_model` fields, plus the §47.7 rule 5 `custody: cooperative` rule on kept labels (OPEN-OWN-100); BD-458.04 one-actor count scoped to independence evidence; BD-458.05 Inputs name BD-061.04 (CGO-03 driver and record, new edge, container table cell updated), shared-weight reviewer passes the workflow check per §27.1 (child had refused it), "signed" = attributed (§47.3, §47.7 rule 4), new unit and metamorphic tests, superseding acceptance item
- BD-155 (7 children): COVERAGE_CLOSURE OPEN-RUNG-14 and RISK-08 confirmed carried as content in BD-155.03
  (Purpose quotes both rows; design step 3 attaches RISK-08's scoped response and OPEN-RUNG-14's answer to the record;
  acceptance item 3) and BD-155.07 (close reason states RISK-08); BD-155.03 gains the unit test that each outcome's
  record carries both; BD-155.04's no-true-edge property states its sizing ([U] default: a CGR-80 registration,
  i.i.d. cohorts per seed, exact binomial count at the sealed α); BD-155.06 quotes the RULE 1.1 line for the run;
  .01-.05 and .07 enumerate the §56.0 log fields. K1 arithmetic (28 pairs, 0.5⁴ = 0.0625, ≥ 5 units), the four arms,
  the three-field record, kill scope, not-run and freeze forms and the budget lines rechecked against the archive,
  §15.4 and §53.1: carried. Edges (BD-123, BD-125, BD-143 in the ancestry) and labels correct.
- BD-459 (8 children): BD-459.02 unit tests per GR-0 refusal code (`FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-CLM-NO-USEFUL-BOUND`), component query, NL-07 fallback, Determinism-class row; BD-459.03 Determinism-class row; BD-459.04 prospective order per G-CLM-72 (seal the risk record before the endpoint data) with a test, [U] seed and sample size logged; BD-459.06 ADR-071 row carried as content (scope and policy-row amendment route, INV-CLM-71) and the two `CONTRACT.md` conformance-list updates, which no sibling produced; ADR-071 confirmed carried (.01 quotes it on the type, .06 cites both halves)
- BD-156 (8 children): COVERAGE_CLOSURE rows confirmed as content: BET-23 (BD-156.03 Purpose quotes the bet, the
  falsifier and the no-L4 consequence; steps 3-4 report per-family sealed-then-scored counts with the note; .04 feeds
  the counts), FCHEM-CLM-NO-TIME-WITNESS (BD-156.04 step 4 and unit test on an unwitnessed seal) and RISK-15 (.04
  Purpose, now also a unit test: no `Validated`, no L4 argument from an unwitnessed seal). BD-156.01 restores the
  archived "rejects ... truncated seals" as a unit test (truncated record, seal removed mid-chain); BD-156.02 tests
  the `BlindedArchive` path and its seq-monotonicity failure row; BD-156.03 tests its index/log disagreement row;
  BD-156.04 tests `FCHEM-CLM-NO-ACQUISITION-COMMITMENT`, the [850] ranked repair and production `P-FCHEM-ADMIT-1`
  denying all three `AcquisitionCommitment` kinds; .01-.06 and .08 enumerate the §56.0 log fields. Hash formulas,
  the four gate rows, the custody arm (BD-608 in the ancestry) and the budget lines rechecked: carried.
- BD-158 (8 children): BD-158.01 unit tests for Brier `p` validation and the CRPS quadrature-fallback bound; BD-158.02 Monte Carlo fixture states estimator, seed and a [U] draw count and tolerance in `fchem-gate-tolerances.toml`; BD-158.04 INV-CLM-14 restated as the plan's acquisition-commitment rule with a test, ER-E0 cross-code cap test; BD-158.05 unit test for the §54.0 rule 7 disposition mapping (§10.3); FCHEM-CLM-COMPILATION-CAP row confirmed carried as content (.04 design, planted compilation-as-ER-V and honest ER-E1 twin; .06 gate arm)
- BD-157 (8 children): BD-157.06 adds the archived gate table's "naive ledger-order-only build" as a planted
  mutant (it sat in the table but in no planted list or test); BD-157.01 tests its design-step-4 build-artefact check
  ([U] mechanism) and the no-`ClaimAdmissionHandle`-leak rule (`xtask check-color`, G-CLM-04); BD-157.04 asserts each
  refusal's ranked repair (named in its acceptance, untested); .01-.06 and .08 enumerate the §56.0 log fields. Refusal
  precedence ([850] over the K-OBS clause code), the six planted measurements, PD-447, both mode labels, the DUR4 code
  (R2P-019), the no-signing-key rule (§47.3, §47.7 rule 4), KILL-CLM-02 and the budget lines rechecked against the
  archive: carried. Edges (BD-505, BD-050, BD-608 in the ancestry) and labels (`crate:fchem-vv` on .05) correct.
- BD-500 (8 children): BD-500.04 simulation fixture states seed, estimators and a [U] run count and tolerance (analytic values are the pass criterion); BD-500.05 quotes §49.3 rule 11's deny-all ("none is green", D-005) and rule 14's target clause; BD-500.06 adds G-CLM-80's family-fingerprint arm (§10.6: "a family expansion or procedure switch creates a new policy fingerprint and receipt") as a fourth liveness pair, with the §50.2 on-failure line
- BD-456 (9 children): BD-456.03 planted improper weighted-interval and log scores ([U] forms, as in BD-158.02) and a log-score propriety property; BD-456.05 unit tests trigger `FCHEM-GYM-CENSORED-SCOPE` by name; BD-456.06 stochastic fixtures state seed, estimators and a [U] unit count, analytic values the pass criterion; BD-456.07 adds the G-DATA-04 propriety arm for WIS and log score and the crossing-repair arm (both required by §10.6 and handed here by BD-158.06 but absent from the gate table), the §50.1 on-failure lines, and the ADR-074 other-arm beads in the records; ADR-074 row confirmed carried as content (.07 quotes it and its records cite it, naming BD-457, BD-458, BD-460)
- BD-162 (9 children): BD-162.07 now owns the parent's `fchem-gym` `CONTRACT.md` update (FD-06, G-GYM-08 with
  PD-435/PD-186/PD-120, BET-13 per objective, CG5-01 per-operation properties with arm (d)'s determinism), which no
  sibling produced, plus admission unit tests; BD-162.06 gains the edge to BD-162.05 (arm (c) runs on .05's frozen
  campaigns, seeds and harness; container table row and order sentence updated), an arm (c) paired-seed test with both
  directions live and arm (d) planted/honest tests for the policy under test; BD-162.05 quotes §27.4's arm (a)/(b)
  thresholds verbatim (was paraphrased), names BD-503 and BD-609 inputs, states its stochastic sizing, and tests
  `FCHEM-GYM-COUPLING-UNDECLARED` / `FCHEM-GYM-PAIRING-DETERMINISM` (G-GYM-101) and the arm (b) unresolved-cell rule;
  BD-162.02 carries the EVSI formula, §27.4's STOP rule and the `IdentifiedResult` Sound-only invariance path (was an
  untested "refuse" with no code) as unit tests, and the independent-assay-on-A value; BD-162.03 tests
  `SelectionEpisodeId`/pool-size scope and the §27.3 label lift; BD-162.04 tests objective scoping and kill routing;
  BD-162.08 states its fixture default and step payload in the body; .01-.08 enumerate the §56.0 log fields. Arms,
  numbers (50.0/49.0/40.0/39.0, 2/0.1, 1/0, ≤ 0.7×), refusal and budget lines rechecked against §27.4, §50.2, §51.1.
- BD-159 (11 children): new BD-159.11 carries §11.3's per-endpoint refusal and out-of-domain rate control-band
  monitor (COVERAGE_CLOSURE §11.1 row, M2 half; D1_LEAD_RULINGS), registered under INV-CLM-81, banded on BD-056.03's
  M0 baseline (edge to fc-bd-056-6no.3, in the ancestry), alarms through .02's variants on both edges into .03's AN
  records, with refusal, unit, property and §56.0 e2e tests; close-out .10 now depends on it and the container's
  Decomposition list, table and body items name it. OPEN-CLM-80 (§11.4, §53.1: "decided with BD-159 at M2") was
  carried by no child and .01 called its defaults "not an OPEN item": .01 now states them as OPEN-CLM-80's, .07 runs
  its decisive step (§53.1), .10 records the decision. .01 adds §10.3's pin-bump fresh start, the K-family typed
  aggregate (§10.5) and the no-deletion rule; .02 the low-coverage miss probability 0.35 (G-CLM-07 (a)); .04 the r = 4
  row (k ≥ 33, power 0.9385, larger cohort); .05 G-CLM-07 (b)'s power ≥ 0.95 thresholds, exact P(≥ 9) = 0.9991446,
  exact-computation and seed rule; .06 G-CLM-07 (c)'s fixture definitions (truth law, coverages, widths, diagnostic
  named per `Contradicted`, quantile grid, odd/even subgroups, counts and six Clopper–Pearson intervals); .07 its
  stochastic sizing. INV-CLM-16 and OPEN-CLM-06 confirmed as content in .03. One acceptance item per changed child.
- BD-506 (8 children): BD-506.06 now owns the parent's `CONTRACT.md` updates in `fchem-arena` and `fchem-durability`
  (G-GYM-82 with PD-188/PD-438/PD-439, CG5-01 per-operation properties with the parent's determinism line), which no
  sibling produced, and gains `crate:fchem-durability`; BD-506.01 refuses a `None` detection limit (the [U] sketch's
  `Option` contradicted the Done-when's required content and the child's own unit test) and tests each of the five
  contents and the H1-H3 assay coverage; BD-506.03 tests §27.4's ~174-specimen figure ([U] threshold default 0.05)
  and the declared-clustering-criterion rule for display partitions; BD-506.04 tests the not-discriminating variant;
  BD-506.07 states its fixture default, contents and payload in the body (were "above") and tests that computed
  signatures never replace measured markers; .01-.06 enumerate the §56.0 log fields and state property sizing.
  Numbers (0.450/0.401/0.00135, 1.5000/4.5000, 2.0000/6.0000, 3.0000/9.0000), arms, the "not identified" fallback,
  refusals and budget lines rechecked against §27.4, §50.2 (G-GYM-82) and §37.4.
  - Also: BD-159.01–.08 and .10 e2e lines now enumerate every §56.0 field with `crate` (they said only "the §56.0
    fields").
- BD-160 (9 children): .01–.07 and .09 e2e lines now enumerate every §56.0 field with `crate` = `"fchem-gym"` (and
  `inputs` where the child names it: document digest, evidence digests). Every clause, structural check (draw
  commitments [841]/[840]/IDEMPOTENCY-CONFLICT, α debits [842], retirement [843]/[844], receipt-only [845],
  deterministic-grid guard, custody label), the regression arm (≤ 123, P[X ≥ 124] = 0.0095, 0.52 at 0.0615, reuse
  > 99 %), the RULE 1.1 receipt, OPEN-GYM-06, OPEN-OWN-100, BET-22 and the out-of-scope list checked against the archive
  and §27.2, §47.7, §50.2: carried. No COVERAGE_CLOSURE row.
- BD-163 (6 children): BD-163.04 states a [U] default for G-GYM-05's unnamed `GateKind` (fixed at registration;
  CGR-80's fields registered if stochastic; `≥ 90 / 100` stays the criterion) and tests the 90/89 boundary, the
  gap-ladder-only run without G-GYM-08, the interval and the register entry; BD-163.02 tests the VOI-admitted direction
  (was only the refused one) and the post-`KILL-GYM-02` refusal; BD-163.03 tests `FCHEM-GYM-UNOBSERVABLE` by name and
  the blinding form of the permutation control (acceptance-only before); BD-163.01 tests its untested
  registration-refusal row and the menu, and its sign property gains G′ (§26.5 "opposite directions"); BD-163.05
  states its inputs, crate chain and payload in the body (were "above"); .01-.04 enumerate the §56.0 log fields. Fox
  arithmetic (272.7 K → 285.7 K), the G-GYM-05 row, the §39.6 pair and the budget lines rechecked against §26.5,
  §50.2 and §48.5 (CG2-01): carried.
- BD-161 (9 children): .02's resource refusal named `FCHEM-WK-BUDGET` (§29.6, §43.2) and a determinism-class test
  added for `FCHEM-WK-DETERMINISM-UNMET` (§43.2), each with a failure row; .02's body gains CGX-07's request/response
  envelope (§48.9), the request/reply sketch and the kind-ratchet default that only its acceptance held ("default
  above" pointed at nothing); .08's `journey` value [U] (default null), `crate` and `inputs`; .01–.07 and .09 e2e lines
  enumerate every §56.0 field with `crate`. One acceptance item on .02. Confinement, G-WK-01/-100/-101/-04, G-SUB-02/-10,
  CG1-06 (slope 2, 0.2 gate, PD-24), CGX-05 (PD-48, NL-71), fail-closed §43.4, the worker projections and the
  out-of-scope list checked against the archive and §41.4, §43, §48.4, §48.9: carried. No COVERAGE_CLOSURE row.
- BD-503 (8 children): ADR-081 confirmed as content in .06 (decision record cited by the G-GYM-81 record, naming
  BD-501, BD-502, BD-506). .03 gains §26.5's Decision STOP condition ("insufficient expected or robustly bounded
  decision value (over a declared ambiguity set, §11.3)") with a unit test and the rule that "any learned policy answers
  to the same physics and evidence contracts"; .04's two-step world states that the uninformative `E` is "otherwise a
  fair coin"; .02 records that the plan catalogues no `FCHEM-` code for an infeasible action ([U]); .01–.06 and .08 e2e
  lines enumerate every §56.0 field with `crate`. One acceptance item each on .03 and .04. The 45.00/22.00 world, the
  destructive ordering, batching 14/24, both baselines, the size-cap default, G-GYM-81's four arms and failure
  consequence, and the out-of-scope list checked against the archive and §26.5, §50.2: carried.
- BD-164 (7 children): BD-164.02's "ED-22 case" was mislabelled: §25.7's overstatement example is the chamber
  design (coupon-level power 0.926 against chamber-level 0.355), while ED-22 is the paired-block fixture whose power
  legitimately rises (0.3230 → 0.9184, SE 1.0000 → 0.4472); both are now unit tests with the plan's numbers, the
  report never clamps a rise, BD-501 is a named input, and a superseding acceptance item names the stale wording;
  BD-164.01 tests §27.2's random-fitted-model and parameter-draw cluster rule and gains a failure row for the unsealed
  run ([U] no code); BD-164.03 states its stochastic sizing from the committed §27.2 request (draw count, rule, power,
  world key); BD-164.06 states its chain and payload in the body (were "above"); .01-.05 enumerate the §56.0 log
  fields and state property sizing. G-GYM-10's row (§50.2, §27.2 table), L9/L11 (§7.5), INV-GYM-04, the
  "No qualification" fallback and the budget lines rechecked: carried.
- BD-457 (8 children): BD-457.06 gains the two G-DATA-71 arms the §50.1 row names but no child ran as an arm: frozen
  model (disjoint future units collapsed, or a frozen model's fit data counted as independent, §10.6, fails; correct
  conditioning passes) and shared draw (one random draw split into blocks fails; one block passes), plus a fallback
  unit test (no green record → `ConnectedComponents`) and a superseding acceptance item; BD-457.05 carries the
  Done-when's "unit tests per law on the six-lab case" (each law reports 0.18 / 0.84 at the two levels, [U] default:
  refuse a level it cannot serve), a planted/honest test of the coverage verifier itself, and its stochastic sizing
  ([U] world count registered with a CGR-80 envelope, as G-GYM-511 does); BD-457.04 tests `SharedDraw` merging and
  §10.4's "membership recorded before outcomes"; .01-.06 enumerate the §56.0 log fields and state property sizing.
  Six-lab values (0.1826/0.8367/2.2361/2.3875), n_eff 1.105, the refusal, OPEN-DATA-03's default, the fallback and
  the budget lines rechecked against §10.4, §10.6 and §50.1: carried. Edges (BD-158, BD-018, BD-130 in the
  ancestry) and labels correct.
- BD-165 (10 children): BD-165.01-.08 and .10 list the §56.0 log fields and name `crate` and `inputs` (.08 per
  arm crate); BD-165.04 gains an Arrhenius-recovery unit test, a planted Kramers-Kronig failure refusing
  `FCHEM-PROT-KK-FAIL` (§36 Prony row; CG0-10) with a non-passive CG0-80 case, an INV-DATA-12 determinism property and
  the KK failure row; BD-165.05 a `FCHEM-PROT-PRONY-NEGATIVE` pass-through test and row; BD-165.06 design steps and
  unit tests for the per-axis `FCHEM-DATA-AXES-MISSING` lint, card provenance (`Origin::Calibrated`,
  `ConstitutiveFit`, most restrictive licence tier, §6.7 uncertainty) and `MaterialCard::supersede` (§36.6), which
  its acceptance named but no test exercised. One superseding acceptance item per changed child. TTS, first-order,
  `vertical_shift`, WLF re-reference and pole (248.4 K), CG3-05 numbers (1e-13, 2.66e-15, PD-07 5.573 decades) and
  the D-003 forms recheck against §36.1, §48.6 and §56.5. BD-165.09 unchanged.
- BD-166 (6 children): BD-166.01 gains the G-DATA-93 (b) rights-purpose arm (its `FCHEM-DATA-RIGHTS-PURPOSE` had
  no triggering test) and the §33.6 check-4 T-FACTS-cap arm (33 claims vs ≤ 32) with its failure row; BD-166.02 a
  KILL-DATA-02 arm under the OPEN-DATA-750 default (unresolved, and resolved-beyond-uncertainty, both dropped); BD-166.03
  the OPEN-OWN-10 family check with a planted pooled group; BD-166.04 an ER-E1 ceiling check (§34.6), the shortfall
  record qualified as attributed and review-attested, never an authenticated signature (§47.3; §47.7 rule 4), and a
  typed default for the pre-seal holdout read; BD-166.06 the same qualification of the evidence's "signed shortfall
  record"; .02-.05 list the §56.0 fields, and every transcript names its `crate` (.01 `xtask`; .02-.04
  `fchem-packs`, from BD-121 and BD-122; .04 seal line and .05 `fchem-ledger`). One superseding acceptance item
  per child. MVC-1 counts, OPEN-DATA-750, OPEN-OWN-06/-10 defaults and the KILL-DUR-01 vocabulary (§51.0
  `UNMEASURED-KILLED` / `MEASURED-MISS`) recheck against §34.3-§34.7, §51.0-§51.1 and §53.
- BD-400 (13 children): .01 axes now §30.5's exact lists (L6709-L6711, replacing a guessed [U] list) with
  consumers, plus a planted missing-axis card per key; .02 PROT-DSC-60 carries the §23.3/§38.6 panel in full (≥ 3
  holds × ≥ 2 size fractions × ≥ 5 cycles at a fixed remelt, held-out fraction and protocol, paired structural assay,
  axes, M2 card/M3 data) with planted under-specified copies; .03 registers the §20A.4 consumer slots
  `as_made_intact_fraction` and `as_made_retained_core` (BD-303's row: "BD-400 registers those consumers"; no child
  carried them), GF-75 world (iii), tests for the enthalpy-model and capsule-card triggers of
  `FCHEM-PROT-CAPSULE-INTEGRITY`; .04 GF-60 and lognormal-tail fixtures (median 3 µm, σ_ln = 0.6), the closure
  statement, `Estimated` colour (§16.2 row h), planted tail-folding test; .05 the varying-history λ(s) and other §16.8
  identity fixtures; .06 the recalescence and high-shell-resistance fixtures, ΔT_ad, tolerance-file input
  (fail-closed); .07 §16.8 designs and pair, rank-not-count rule, bulk-curve labeller test, OPEN-RUNG-60 cite
  corrected (§53.1 L12733); .08 Inputs: the Nakamura law is BD-148's (outside the ancestry), so the guard takes a
  descriptor, with §16.8's admission test and held-out-miss test; .09 gate table gains GF-60, enthalpy-closure and
  heterogeneity arms and §16.9's arm texts; .10 new edge to .09 (the harness it keeps green; container table cell
  updated); .11 §54.9 state, blocked decision and re-open trigger; .11 and .13 read "signed" as attributed (§47.3,
  §47.7 rule 4; superseding item in .13); .01-.11 and .13 enumerate the §56.0 log fields; one acceptance item each.
  .12 unchanged (fields, both forms, schema check carried).
- BD-167 (9 children): BD-167.01-.07 list the §56.0 log fields and name `crate` and `inputs`; BD-167.02 states its
  stochastic fixture (seed committed in the sealed world manifest, per the parent's "Shadow world draws use committed
  seeds"; sample size = the sheet's specimen count; no estimator; no new integrator); BD-167.05 gets
  `crate:fchem-cli`, since it edits the `ingest.observation` handler BD-151 created (BD-151 labels `fchem-cli`), with
  its Files default naming that crate; BD-167.08 names its four verified properties in its steps and gives `journey`
  and `stage` a default. One superseding acceptance item per changed child. G-DATA-10/-11 arms (both directions),
  OPEN-GYM-12, OPEN-DATA-09, the BD-104 fixture-local seal limit, the BD-180 hand-off (BD-156, BD-501 non-ancestors)
  and the D-003 forms recheck against §27.3, §35.1-§35.5, §50.1 and §56.5. BD-167.09 unchanged.
- BD-168 (12 children): coverage row OPEN-GYM-07 confirmed as content: BD-168.03 applies the §53.1 L12661 default
  (JSON over `fchemd`'s local socket, one copy per call, charged to the receipt) with a copy-count unit test and the
  receipt property; BD-168.10 runs the M2 benchmark that the row says decides it (App. K L16328), the default in
  force and any change by owner ruling [U]. No new child. BD-168.10 relabelled `kind:probe` -> `kind:test` (a
  benchmark; §53.1 names no probe); BD-168.02 and .07 get `crate:xtask` (G-SUB-02 and G-SUB-106 are xtask-owned,
  §50.1; .07's socket arm runs under `xtask check-runtime-identity`, §47.5, merge-blocking); BD-168.01-.10 list the
  §56.0 fields and name `crate` and `inputs`, and .09 its `stage` (`g-gym-14`). One superseding acceptance item per
  changed child. Toolchain pin, runtime ids (`=0.6.2`, `83e918637`), the §29.1 never-exposed verbs, both refusal
  codes' roles, OPEN-GYM-02/OPEN-OWN-100 defaults and the G-GYM-14 arms recheck against §29, §42.7, §47.7 and §50.
  BD-168.11 and .12 unchanged.
- BD-169 (11 children): .05 carries §37.5 row 2's "the capsule population reproduces GF-60" (step and test; no
  child had it) and names BD-148's composite as the scalar and BD-400.08's guard; .04 tests the equilibrium
  `PcmComposite` recharge refusal `FCHEM-PROT-SUPERCOOL-UNMODELLED` (§29.6; §37.4 "Recharge refused until the variant
  exists"); .03 names PROT-DSC-02's melt, slow-rate cooling and isothermal-hold segments (§37.4); .07 new edge to
  BD-103.04 (TASK-J-A-02-01's `EvaluatorQualified` record on GF-55, PD-155; in the ancestry; container table cell
  updated) and a `FCHEM-GYM-EVALUATOR-UNQUALIFIED` test; .01 Inputs name BD-130.01; .02 missing-card refusal default
  [U]; .01-.08, .10, .11 enumerate the §56.0 log fields; one acceptance item each. .09 unchanged (full field list,
  both modes, schema check).
- BD-170 (11 children): .05 Inputs name where "touch and stiffness" come from (§37.4 J-A-03 row L8354: foam-layer
  effusivity via BD-130's `J0-touch` worker stages, cellular scaling or measured data, Prony comfort at skin
  temperature), with a fail-closed default when the worker stage refuses; .07 Inputs name `storage_modulus` and
  `recovery_time_to_fraction` (PROT-CS-04), new edge to BD-103.04 (evaluator qualification; container table cell
  updated) and a `FCHEM-GYM-EVALUATOR-UNQUALIFIED` test; .01 declaration names §37.4's four contents, Inputs name
  BD-130.01; .02 and .03 carry §38.2 stages 3 and 4's claim classes, .03 the radiation source (§16.2, C111);
  .01-.08, .10, .11 enumerate the §56.0 log fields; one acceptance item each. .09 unchanged.
- BD-353 (11 children): BD-353.03 `DiffusionSpec` field names corrected to §12.2 (`kind`, `frame`, `basis`,
  `dependence`; BD-350.01 owns the type), with a `FCHEM-RUNG-SLOT-SEMANTICS` unit test, a SelfTracer property and a
  [U] code for the D(T)-only refusal; .02 tests §29.6's underidentified-inventory point-flux refusal and GF-52's
  "every early t"; .05 carries §16.4's square-gradient admission conditions (κ never from the mesh) and §16.6's FD
  rates (819, 3,277, 13,107) with refinement and unadmitted-provider tests; .07 carries the §16.4 kinematic forms,
  the J = 1.5/2 bound values and G-RUNG-52's mass-fraction arm (App. E.13); .04 tests the no-free-energy refusal and
  the W3 admission rule; .06 the §16.6 mass-conservation property and a [U] planted frame defect; .01 names the
  §16.4 struct fields and the bin-total rule; .08 states its fixture sizing; .09's arm table now holds every M2 arm
  of §16.6 with its direction; .01-.09 and .11 e2e lines enumerate the §56.0 fields. One acceptance item per changed
  child. BD-353.10 unchanged.
- BD-171 (11 children): coverage rows confirmed as content: OPEN-GYM-09 in .06 (label, never removes or accepts,
  probe-tack acceptance via G-DUR-01, BET-10 decides; "covariate on every tack-relevant verdict" now has its own
  test) and RISK-10 in .03 (beside §39.12) and .07 (status), where the measurement plan plus typed refusals were
  shipped only on the zero-pairs path: .07 now ships them on either KILL-WEDGE-12 trigger (§40.5), reads UA-07/08's
  month-6 answer state from BD-011 (new edge, in the ancestry), notes BET-10 pending (M4), two tests; .03 carries
  §37.4's "Indeterminate until undecidable pairs exist"; .01 new edge to BD-103.04 (the task's `EvaluatorQualified`
  record) and Inputs name BD-065.01; .08 `FCHEM-GYM-EVALUATOR-UNQUALIFIED` test; container table cells updated;
  .01-.08, .10, .11 enumerate the §56.0 log fields; one acceptance item each. .09 unchanged.
- BD-190 (9 children): BD-190.03 carries CG0-02's closed-volume criterion verbatim (exchange terms explicit) with a
  planted dropped-exchange-term kernel (the PD-15 analogue), CG0-03's invalid-record rule and its fixture sizing;
  .05 quotes CG1-02 verbatim (last two consecutive local orders within 0.2; dropped levels recorded) as an arm row
  and states PD-03 as §48.4 gives it (CN forcing at tₙ, not tₙ₊½; p = 1.015 against honest 2.000); .07 and .08 carry
  the §16 module (d) ceiling (Rank / SeedPrior; surface-tack Indeterminate) with a unit test; .01 tests CG0-03's
  typed refusal after failed retries and gains a precondition failure row; .02 names its planted undeclared-face
  test; .06 states its fixture sizing; .01-.07 and .09 e2e lines enumerate the §56.0 fields. One acceptance item
  per changed child. Edges and labels recheck.
- BD-191 (11 children): BD-191.07's planted defect corrected to §50.1's PD-549 (a `fchem-packs lint` that admits an
  axis-missing card; the axis-removed cards are its probes; "Gate stays red"), with a design step and a superseding
  acceptance item; .03 quotes G-PROT-03 whole and adds a `FCHEM-PROT-CONFORMANCE-UNPINNED` [104] unit test and
  failure row, the new-simulator-binding `ProtocolId` metamorphic test and its fixture sizing; .04 quotes G-PROT-02
  and plants a `fchem-protocol` source file naming a protocol code; .01-.03 state that tests read the cards as data,
  since G-PROT-02 fails on a protocol code in `fchem-protocol` source; .01 carries §23.3's `StateCheckpoint`
  product, compositions, standards families, PROT-AGE-07's M3 binding and PROT-AGE-06's `FCHEM-DUR-SERVICE-LIFE`
  refusal (fchem-durability's); .02 the standards families and the `surface` slot; .05 tests an unmatched-T dark
  arm; .09 "signed under" the fingerprint becomes sealed, keyed on the recorded fingerprint (§47.3, §47.7 rule 4);
  .01-.09 and .11 e2e lines enumerate the §56.0 fields. One acceptance item per changed child. BD-191.10 unchanged.
- BD-352 (8 children): COVERAGE_CLOSURE ADR-054 confirmed as content: BD-352.01 quotes App. J L15475 (one
  registered potential on a declared reference volume, Π in both s and μ, ψ_network local until OPEN-RUNG-50) and
  its close reason cites ADR-054, with .02 carrying the constrained formulation. .01 adds §16.7's ceilings (ψ_mix
  SeedPrior; ψ_network SeedPrior, Rank in family; ψ_interface declared), the elastic member and the UA-08 extension,
  a colour-ceiling unit test and an OPEN-RUNG-07 failure row; .02 adds INV-RUNG-51's declarations (variables,
  multipliers, reference, bath Legendre transform) and the admitted reduced/bath-grand-potential form with both
  directions tested; .03 the §16.7 equilibrium definition (no δ-derived partition coefficient); .04 completes the
  sampler (Z standard normal; 3e-3 in both C and J) and names its estimator; .06 quotes PD-410's per-state miss
  (|Π|·v₁/max(|μ|, RT), above 1e-8 wherever |Π| > 2 Pa) and records G-RUNG-50's coupled-transport dissipation
  clause as stage 2; .01-.06 and .08 e2e lines enumerate the §56.0 fields. One acceptance item per changed child.
  BD-352.07 unchanged.
- BD-403 (12 children): BD-403.01 and .02 designs now carry the §39.2 field list, origin modes, card struct, box
  dimensions and booking per transfer kind (they sat only in the acceptance lists); .02 tests booked-reaction
  stoichiometry (INV-DUR-50), bloom, counterface and out-of-box cases, and states two [U] gaps in BD-354's ledger
  (no counterface reservoir, no bulk-to-surface transition); .03 states §39.2's separate-observables text and §29.6's
  raising crates, and tests PROT-SURF-01 friction offered as PROT-TACK-60 tack; .04 tests the band and the
  per-endpoint footprint, and gives a missing footprint a [U] code; .05 carries §23.3's observables, axes and
  per-count balance, plus the PROT-AGE-07 no-binding and INV-SUB-06 rule, and tests the wipe-only arm; .07 states its
  stochastic sizing and close-or-refuse rule; .08 moves the planted out-of-box card out of arm (e) into a
  supporting-control row (the box half belongs to M3 arm (c)), records arm (c)'s deferral (§56.0 rule 4) and owns the
  `CONTRACT.md` Determinism-class rows that no child wrote; .09 tests shelved refusal inside a card's box and each
  safety refusal by name; .10 carries §56.7 item 5's state rules (exactly one state, never `MEASURED-MISS`, a re-open
  trigger, only a live module is shelved), BD-175 and G-WEDGE-04 row 5; .10 and .12 read "signed" as attributed
  (§47.3, §47.7 rule 4); .11 states its payload and Inputs in the body; .01-.10 and .12 list the §56.0 fields. One
  acceptance item per child. Edges and labels correct.
- BD-354 (9 children): COVERAGE_CLOSURE ADR-051 confirmed as content: BD-354.01 quotes App. J L15472
  (per-transition reversibility, never per species; species inventory with a stoichiometric ledger; element and
  charge closure; one water inventory) and .03 builds the ledger under INV-DUR-50, both close reasons citing ADR-051.
  .06 gives GF-53 arms (b) and (c) planted defects so each arm runs both ways ((b) an unbooked wipe removal refusing
  `FCHEM-DUR-TRANSITION-UNDECLARED`; (c) [U], a repartition that does not return); .07 states §9.8's per-sub-arm
  closure (element and charge exact, each species ≤ 1e-12) with unit tests for oxidation, binding and post-reaction
  wipe (their amounts [U]); .02 tests §29.6's "reversibility set by species" refusal; .03 carries §39.2's three
  kinds of change with separate extents, with a unit test; .04 states its fixture sizing; .01-.07 and .09 e2e lines
  enumerate the §56.0 fields. One acceptance item per changed child. BD-354.08 unchanged.
- BD-404 (12 children): archive and plan drops restored: .04 now classifies per §9.3.1 (vanishes after erasure with
  unchanged markers: physical; persists with changed markers: chemical; otherwise Indeterminate), with a four-case
  test; .03 and .05 carry the §23.3 PROT-AGE-60 refusal of an erasure that crosses a declared degradation threshold
  (carried by no child; [U] no code) and the §9.3.1 route-segment rule; .05 states the full §23.3 row (marker arms
  PROT-SOL-01 and PROT-SPEC-01, no observable of its own, readout via PROT-DSC-01) and tests the marker arm, which the
  acceptance named but no test exercised; .06 states the §30.5 axes and consumer (the body only pointed at the row)
  and §24.2's structural-history axis as part of card identity; .02 carries §24.2's card-transfer rule,
  `StateSlots.unknown` and a no-coupling test, with a [U] code for a missing slot; .01 records the per-family rule and
  its Determinism-class row; .07 states its stochastic sizing; .08 states that the planted worlds supply the coupling
  ([U]: without an admitted card the slot has none), records the arm (b)–(d) deferral (§56.0 rule 4), writes both
  G-DUR-60 crates' `CONTRACT.md` with the Determinism-class rows that no child wrote, and gains
  `crate:fchem-specimen`; .09 tests the shelved form with a card present and each kept refusal by name; .10 carries
  §56.7 item 5's state rules and the §54.9 cells, and reads "signed" as attributed (with .12); .11 states its payload
  and Inputs in the body; .01-.10 and .12 list the §56.0 fields. One acceptance item per child. Edges correct.
- BD-188 (10 children): BD-188.01-.09 now enumerate the full §56.0 log field set (`crate` = the probe's package
  [U], as BD-119's lines; `xtask` for .08's `check-schedule`); .01 Inputs carry BD-119's full provision and gain unit
  tests for the bonded forms at hand-checked geometries, exclusions, 1-4 LJ scaling and the retyped-factor catch; .02
  a round-trip test of the declared electrostatics choice; .04 and .07 state their stochastic fixture sizing (configs
  per term, difference step; NVE start point, run length, estimator, step bound) [U]; .07 names BD-119's velocity
  Verlet (PD-10) as input; .08 names BD-119.09's `check-schedule` fixtures; the rigid-motion arm's planted direction
  (PD-28 breaks ΣF = 0), carried by no run, is now live (.06 battery parameterized on the force provider, run by .09
  on .07's planted force); planted-fixture failure prints (CGR-06); one acceptance item each. .10 unchanged.
- BD-189 (10 children): BD-189.01-.09 now enumerate the full §56.0 log field set (.08 gained `crate`, `policy`);
  .01 Inputs name the BD-188 children each frozen value comes from (.02 scheme, .03 force field, .05 C1/C2, .07
  timestep), the compiled configuration carries BD-188.05's C1 decomposition and C2 partition, and the Done-when's
  "else that control reruns at the frozen values" branch, owned by no child, is now .01's step 2 with a unit test;
  .02 tests the drift guard's honest direction (admit after a passing rerun) and names BD-188.07 as input; .03 tests
  the `linux-rlimit` refusal (OPEN-SUB-170 default) and the qualified `linux-cgroup2` pass; .06 tests the reported
  ratio form (cost 1 − C1/C2 for BD-174's "> 25 %" comparison); .07 planted-fixture failure print (CGR-06); one
  acceptance item each. .10 unchanged.
- BD-172 (13 children): .02 now states that PROT-AGE-06 and PROT-AGE-07 have no binding at M2 (BD-191; §23.3,
  §39.7): their segments enter the history as measured checkpoints from BD-191's witnessed fixture (K-OBS under BD-157's
  test-only fingerprint, never a production receipt), and a virtual run refuses `FCHEM-PROT-NO-PHYSICS`; the child had
  the wipe segment "run". It also carries PROT-AGE-05's dry-control arm and light/dark and wipe/rest order tests. .01
  names its inputs (BD-131's schema; BD-112.05's `fchem journey lint`; it said "None") and the declaration's stages and
  modes; .03 tests that the rerun is live; .04 and .05 test each kept refusal by name; .06 names BD-506.07; .07 tests
  the plan in both BD-404 forms; .08 tests per query class (including OPEN-OWN-12's below-lowest-T case) and BD-131's
  baseline, and §39.8's owner's-phrase refusal (MR47 E007, the C091 cheapest-first plan, OPEN-OWN-11/-10) as a golden
  case; .09 tests each §9.7 conformance element and OPEN-OWN-12, and logs `Estimated` and `PriorUse`; .10 extends
  `crates_exercised` to `fchem-specimen` through BD-404's rerun (G-SUB-06); .11 gains the determinism property;
  .01-.10, .12 and .13 list the §56.0 fields. One acceptance item per child. Edges (BD-353.10, BD-156 and BD-112
  are in the ancestry) and labels are correct.
- BD-174 (11 children): coverage rows confirmed as content: W5 (.06 step 3 and acceptance: compression set, 22 h at
  70 °C, short by 2.57×10¹¹, beside W4 and W6, no K2 outcome feeds a slot) and §21.1 (the table was cited but its
  shortfalls sat only in .06's background: the record now carries all five, E′ 7.5–8.2 decades and 3.25×10⁶,
  2.57×10¹¹, 2.05×10¹⁴, Tg 10.4 decades, with the C107 line, and a unit test checks them). .06: every KILL-RUNG-02
  outcome now carries all three §54.0 rule 7 fields (`UNMEASURED-KILLED` and the not-fired row lacked conclusion and
  action; conclusion `Inconclusive`, rule 7's default; action [U]), with a unit test. .05 gains a test for its
  `FCHEM-SUB-CAMPAIGN-UNAPPROVED` row; .01, .02, .07 Inputs name the BD-189 children they read (.05, .06, .09);
  .02-.09 enumerate the full §56.0 field set; .02-.04, .08 planted-fixture failure prints (CGR-06); one acceptance
  item each. .10, .11 unchanged.
- BD-173 (9 children): .01 gives each outcome its §54.0 rule 7 disposition and handles a quarter whose only
  non-passing conditions are `PENDING`; the record and the streak machine had no slot for it. Such a quarter records
  `Pending`: never `PASS`, and never a measured failure (§51.1 "each a measured record"). .02 moves each condition's
  artefact into the design (they were in acceptance only), anchors the churn window, sets the Fail/Pending rule and
  adds the `CONTRACT.md` Determinism-class rows (CG5-01). .03 names the blocker and refuses diagnostics used as a
  measurement with `FCHEM-WK-NOT-ADMITTED` (§43.4 DESIGN item 2). .04 adds `Pending` to the generator and states the
  sample size. .07 runs each blocker and a `Pending` fixture. .08 tests that no M2 record fires KILL-WK-02 (earliest
  month 15). .01–.06, .08 and .09 list the §56.0 fields; .07 gives `crate` and `budget` in full. One acceptance item
  per child. Edges (siblings and BD-082) and labels are unchanged.
- BD-175 (10 children): coverage rows confirmed as content: §18.2 (.03 cites it by number with DPD χ→a_ij,
  MARTINI 3 later, unmeasured cost needing a receipt, G-RUNG-11 then G-RUNG-06 on a measured morphology observable,
  SeedPrior/Indeterminate without data; now also §18.2's cost DERIVATION, labelled and never a measurement, and its
  J-A/J-B relevance, with a unit test) and NONGOAL-06 (.06 stated it beside KILL-PORT-01; now a unit test makes every
  lane name its consuming-law slot and its own kill). .06's "each major avenue" relied on records of BD-174 (outside
  the ancestry) and BD-310 (a descendant) "when they exist": SR3's tranche and K2 month-12 decision are now written
  from plan text (§17.7, §54.9 SR3 K2 row), BD-174 cited only if present, and A01–A10's tranches named as living in
  BD-310's `docs/delivery/lanes-28a.md` (never waited on), no edge needed; .06 gains an OPEN-PORT-01 cap test;
  .01-.09 enumerate the full §56.0 field set (`crate` = `xtask` [U]); .08, .09 planted-fixture failure prints;
  acceptance items appended. .10 unchanged.
- BD-176 (10 children): .02 INV-GYM-01 was glossed as "scores confer no validation claim"; now its §22.5 text (a
  verdict never reads a reward) with a reward-independence property test; .03 gains refusal fixtures for its four
  untested failure-row codes (UNAUDITED-TASK, EVALUATOR-UNQUALIFIED with its G-GYM-50 meaning, FOIL-AS-CANDIDATE,
  TASK-MUTATED); .05 completes the OPEN-GYM-06 default (no `model-robust` label until a reserved variant exists),
  states the CGR-80 OC record (fields, binomial acceptance counts) and §28.3's finalist perturbations; .07 gains
  SUB-CAMPAIGN-UNAPPROVED and GYM-CHUNKING tests and row, and its declaration fixes seeds and the top-5% denominator
  [U]; .01-.08 enumerate the 15 §56.0 fields; superseding acceptance items. .09, .10 unchanged (fields, record,
  budget lines verbatim, evidence match the archive).
- BD-187 (8 children): COVERAGE_CLOSURE NS-08 confirmed as content: .06 carries the Purpose quote, the three
  outputs, the C144 arithmetic and FW-12/FW-13 out of scope; it now cites D1P-032 (accepted, not yet in the plan) for
  the chemical-part code, names each form's deciding test and SERVICE-LIFE's first repair (§29.6), and gains a
  per-form routing unit test and the C144 test's units [U year length, default 8760 h]; .07's e2e run now includes the
  NS-08 scenario (the row's "e2e check"). .02 glossed PD-157 as a PROT-CS-03 series; now §23.5's 90% PROT-CS-04
  request with the PROT-CS-03 analogue beside it (no PD id [U]); .05 logged the form in `policy`, now in `inputs`;
  .01-.06 enumerate the 15 §56.0 fields; superseding acceptance items. .08 unchanged. Every code named is in §29.6.
- BD-178 (10 children): .01 and .07 carried a CG1-06 band "slope 2.0 ± 0.2" that is not plan text (§48.4 L11540:
  "slope 2 until the roundoff floor"); .01's table now quotes §48.4 and reads the band from `fchem-gate-tolerances.toml`
  (INV-VV-02), and .07 gets a superseding acceptance item. PD-35 is given its register text, "thermostat RNG state
  omitted" (App. PD L16743), in .01, .05 and .06, with the non-MD form marked [U]. CG1-04's "declared order reduction
  [U]" is restored in .01, .05 and .07. The M2 expansions are now content: .01 states both, with a non-double-count unit
  test; .03 gets the `CG0-09 (bridge)` arm row (PD-18, PD-412; NASA-9 card, §48.3 L11522); .06 gets the `CG0-11 (kMC)`
  row, which is not live without a BD-153 planted fixture. .06 gains the stochastic fixtures from plan text: the CGR-80
  binomial counts, the CG3-09 estimator and AR(1) case, PD-185's 12 kT / step 0.35 / 10⁴-step fixture and the dispersed
  honest starts; BD-153's OC record supplies the network seeds and starts [U]. .06 and .03 quote the OPEN-VV-04, -12 and
  -02 defaults verbatim (§53.1). .07 gains the CG0-08 `fs-flux` worker arm and the no-host arm: the worker refuses
  `FCHEM-SUB-HOST-UNQUALIFIED` and the arm is recorded `Unavailable`, never a measured miss (§46.1 L10817; OPEN-SUB-100).
  .03-.06 get a deferred-record unit test. .08 names the widest-D-003-alone and scoped+KILL-WK-03 forms (§56.5
  L14013/L14027). .09 carries the OPEN-VV-12 default. .01-.10 list the full §56.0 field set. .01 gets `crate:fchem-vv`
  (it edits the tolerance file, §48.13). One acceptance item each. Edges unchanged.
- BD-179 (8 children): checked against the archive, §0.2 item 7 (L74), §29.6 and the BD-141 row (L14000). Every
  refusal code the family names is in the §29.6 catalogue: `-CAPABILITY`, `-PRINCIPAL-DENIED`, `-SERVICE-LIFE`,
  `-EXTENSION-GAP`, `-PROGNOSIS-NOT-QUALIFIED`, the three `-PROCESS-*`, `-SCALAR-REDUCTION-UNADMITTED`,
  `-STRAIN-DOMAIN`, and the aliases `FCHEM-WK-UNAVAILABLE` and `FCHEM-MLIP-OOD`. Every named input (BD-108, BD-112,
  BD-139, BD-143, BD-600) is in the ancestry. .02 gains a unit test of its ADR-106 normalizer use: transport-only fields
  stripped, any other drift fails. .02 also triggers its typed refusal example by canonical name, with OPEN-GYM-02's
  §53.1 default quoted. .04's alias arm names the canonical codes from the §29.6 alias table. .06 gets the [U] home of
  its freshness check (default: beside `xtask docs --check`) and `crate:xtask`. .01-.08 list the full §56.0 field set.
  One acceptance item each. Edges unchanged.
- BD-184 (11 children): .07's unit test let `deflection` run under KILL-WK-03, but its `load_unload` readout is
  worker-backed, so it now refuses FCHEM-WK-NOT-ADMITTED (§29.6 WK row) while the journey continues, and gains the
  INV-PROT-50 strain-domain test and row; .09 carries §37.6's "NO-ADMITTED-RUNG ... carries the same contract" with a
  missing-rung contract check on the .06/.08 gated stages (new sibling edges .09 -> .06, .08; container table cell
  updated), and .06/.08 state it; .08 states OPEN-OWN-11 per §25.4 (enclosure, `ThresholdUnset{slot}`, THRESHOLD-UNSET on
  binary use) with a test; .02 tasks regain §37.6's "<= X" threshold slots; .06/.07 moved the branch or form from
  `policy` to `inputs`; .01-.09 enumerate the 15 §56.0 fields; superseding acceptance items. .10, .11 unchanged.
- BD-301 (3 children): .01 checked against OPEN-OWN-40 (§53.2 L12762), the K stages (§20A.3 L4286-4291) and
  OPEN-OWN-14 (L12761): faithful. .03 checked against §56.0 rule 6: BD-302 is not a descendant of BD-301 in the graph.
  .02 now carries the Appendix F rows of UA-40 and UA-41 verbatim (L15059-15060) and states what an answered UA-40
  opens (stage K1). It gains a source-fidelity unit test. Acceptance item 1 had given UA-40 the source "S01 / A03";
  per App. F, A03 belongs to UA-41, so a superseding item now names the right sources. .01-.03 list the full §56.0
  field set. Edges and labels unchanged.
- BD-177 (9 children): .03 and .04 logged the branch form in `policy` (§56.0's policy version); now the record
  digests that fix the form go in `inputs` (superseding item for .03's stale item 3); .01-.07 enumerate the 15 §56.0
  fields; superseding acceptance items. Rest unchanged: KILL-GYM-06's three-way conjunction and fallback, KILL-GYM-01's
  census rule (VOI excluded, OPEN-OWN-11 cells apart), the §40.1 month-12 row, the per-form refusal codes (all in
  §29.6), MR47 Sev-0 and the budget line match §22.5, §37.5, §40.1 and §51.1; edges and labels correct.
- BD-163 (cc_p1 follow-up, after batch 12 found the §56.0 `policy` field misused elsewhere): BD-163.02 and .04 logged the selector (`voi` / `gap-ladder`) in `policy`, which §56.0 reserves for the policy fingerprint (plan example `"v1"`; §7.2, A10); the selector now has its own `selector` field ([U] name); superseding acceptance items. Partition scan: BD-157, BD-500 and BD-191 log the policy fingerprint there (correct); BD-178's "active branch form" goes to batch 13.
  - BD-178 and BD-301 addendum (lead's note): §56.0's `policy` field is the admission policy fingerprint (§7.2
    L2345; A10 L1380), never a branch form or a disposition. BD-178.01-.10 had logged it as "the branch form" (the
    original .03/.07 lines and this round's field lists), and BD-301.01 as "answered or default". Both now log
    `policy` null: BD-178 carries the branch form as BD-143's manifest digest in `inputs`, and BD-301.01 carries its
    disposition in `outcome`.
- BD-306 (10 children): checked against the archive and §20A.6. The numbers match L4361-4425: 146/200, 18 and 5,
  the CDF values, 0.062, 1.3e-35 and 0.8⁴⁰. The refusal codes all exist in §29.6 (`-SPLIT-CUTS-GROUP`,
  `-BASELINE-INPUT-LEAK`, `-CIRCULAR-TARGET`, `-STUDY-MIXED`, `-NO-PREANALYSIS`, `-PRESEAL-INGEST`, `-OUT-OF-DOMAIN`,
  `-PROCESS-RATE-FORM`, `-RIGHTS-PURPOSE`), and every named input is in the ancestry; BD-301, BD-459, BD-500 and
  BD-157 are unrelated, as the children state.
  - .02 named BD-306.01 as an input "(sibling, no edge)". It now has the edge, and the container's Depends-on cell
    is updated. .02 also states how it is worked without BD-301: default (c) governs until a written ruling
    (§53.0 rule 4), and a later (a) or (b) ruling adds a stage and withdraws no card (§20A.3 stage table). It gains
    a `FCHEM-DATA-RIGHTS-PURPOSE` unit test and failure row (§33.7).
  - .05's unit test now names `-NO-PREANALYSIS`, `-STUDY-MIXED` and `-PRESEAL-INGEST`. .07 states its stochastic
    fixture parameters: start seeds, estimator, sample size, and no integrator [U]. .01 quotes OPEN-OWN-06's §53.2
    default.
  - `policy` was the decision-function digest in .03, .07 and .09. That digest now travels in `inputs`, and
    `policy` is null, since §56.0's field is the admission policy fingerprint. .03 and .09 get superseding
    acceptance items. .01-.10 list the full §56.0 field set. One acceptance item each.
- BD-302 (12 children): .05 had a property the plan does not state (tightening the tolerance never raises the
  error; adaptive steps do not guarantee it), replaced by GF-40's "to its declared tolerance" at every tested
  tolerance, and gains GF-40's §20A.6 setups and a >64-state case; .07 gains GF-41's signed-integral trap (-6 J for a
  3 K rise) and a no-declared-threshold unit test, and the hot-wall mutant's value (T0 + 10 K = 306.15 K); .08 gains
  GF-77's six setups and three derivation mutants (no flux 300 K, Delta_rH with C_v off by 60.000 K, alpha_T = 0);
  .10 gains GF-76's setup, the 0.783/0.114 fractions and the dropped "below 1 %" of the convergence property; .09
  names BD-350's `DiffusionSpec` (was "its owner bead"), adds species and M2-domain unit tests and an INV-RUNG-491
  property; .04 states how it is worked without BD-301 (not an ancestor: default (c), PD-144 not applicable) and .12
  checks OPEN-OWN-40 at the closing revision; .11 states `journey` (the `journey.toml` id [U], as BD-304.05),
  `inputs`, `colour`, `grants`, `policy` and BD-306's card; seeded properties (.04, .06-.09) state seed, count [U]
  and step bound; .01-.12 list the fifteen §56.0 fields. One acceptance item each; edges and labels unchanged. All
  refusal codes checked in §29.6.
- BD-305 (8 children): checked against the archive, §5 NS-40 (L936-946), §20A.4, §20A.7, §29.6, §31.6 (45.73 pphp,
  [3.57, 4.40], [0.0933, 0.0938] match L7054-7058), §37.2, §50.1 and §51.1. Every refusal code exists in §29.6.
  - .06 mis-cited two rules, now fixed in place: the colour rule is §5's NS-40 row, and INV-RUNG-41 is "Every
    `ProcessPrediction` closes its ledger, or refuses `FCHEM-RUNG-PROCESS-LEDGER`". The every-merge receipt is §37.2's
    `EveryMerge` rule, not INV-WEDGE-03, which is the outcome ratchet. .06 gains ratchet and no-stub
    (INV-WEDGE-02) property tests, and a superseding acceptance item.
  - .01 declares the two NS-40 refusal cases (out-of-box mould temperature, `-PROCESS-RATE-FORM`; 10 mm slab,
    `-PROCESS-SPATIAL`), which its failure table named without a test. .02 runs them through `specimen.bind` with
    G-RUNG-41's planted unclosed ledger (`-PROCESS-LEDGER`), cited from BD-302.08 and BD-303.03, not duplicated.
  - .03 said extraction adds no refusal; §29.6's `FCHEM-PROT-EXTRACT-UNDEFINED` [103] ("rule undefined on the
    trace") now has a symmetric sim/lab test ([U] fixture). .07 quotes G-SUB-06 (§50.1) and KILL-WEDGE-10 (§51.1)
    verbatim.
  - .01-.08 list all 15 §56.0 fields with values; `policy` is null everywhere except .06, where it is the admission
    policy fingerprint on an event whose passport carries a grant. One acceptance item each.
- BD-303 (9 children): .01's CO2 formula `n_CO2_gen(t) = n_H2O_0 · X_W(t)` read `X_W` as a water conversion, but
  §20A.2 defines `X_W` as NCO consumed by water; it now states 1 mol CO2 per mol water reacted (half the NCO consumed
  by water with the urea step on), keeping the old formula as superseded, and gains stoichiometry and
  unclosed-ledger (`FCHEM-RUNG-PROCESS-LEDGER`) unit tests; .04 gains the UA-41 fallback unit test (mould/flow geometry
  refuses `FCHEM-RUNG-PROCESS-SPATIAL`, App. F) that its acceptance item 3 named but no test carried; .05 and .06 gain
  unit tests for their [U] defaults (no open-cell card, no paraffin-expansion card); seeded properties (.01, .04-.06)
  state seed, count [U] and step bound; .08 states `inputs`, `refusal`, `colour`, `grants`, `policy`; .01-.09 list the
  fifteen §56.0 fields. One acceptance item each; edges and labels unchanged. GF-42, UA-41, J-A-03 and every refusal
  code checked against §20A.6, App. F, §37 and §29.6.
- BD-307 (10 children): checked against the archive and §20A.6 (L4376-4400, L4436-4458), §29.6 and §51. Every
  refusal code exists in §29.6, and every input is in the ancestry (BD-301 is named only for OPEN-OWN-40, whose
  default (c) governs).
  - `policy` held a digest in .04 (design digest), .07 and .10 (decision-function digest). The digest now travels in
    `inputs`, and `policy` is null, since G-RUNG-40 is a `UtilityComparison` and never an input to `grant()`. .09
    logs the admission policy fingerprint only for an admitted slot's grant. .07 gets a superseding acceptance item.
  - .07 gains §20A.6's before-scoring refusals on the measured path (`-SPLIT-CUTS-GROUP`, `-BASELINE-INPUT-LEAK`,
    `-CIRCULAR-TARGET`; PD-220 and PD-221 cited from BD-306). .09 gains the `FCHEM-RUNG-OUT-OF-DOMAIN` test for an
    admitted slot outside its validity-domain axes (§20A.6 L4373). .01's body now carries its PRESEAL-INGEST unit
    test, which only its acceptance item named.
  - .02 and .08 state their seeded property generators (seed in `inputs`; case count [U]; no estimator or
    integrator). .01-.10 list all 15 §56.0 fields with values. One acceptance item each.
- BD-308 (9 children): checked against the archive, §12.2 (L2608-2616), §29.6 and §31.3 (L6953-6966; the 4 vs 2.5
  fixture recomputed: n' = (√½, 0, √½) gives ½·1 + ½·4 = 2.5). Every refusal code exists in §29.6, every input is
  in the ancestry (BD-145 is P1's non-edge), and no `policy` misuse was found.
  - .03's "unequal order, symmetry or component semantics refuses" now names `FCHEM-RUNG-SLOT-SEMANTICS` (§12.2:
    "otherwise the claim refuses"), with a failure row. .05's interface-resistance arm, which was only in its gate
    table, is now a named unit test.
  - .06 states that the plan gives no GF-45 fixture values, no early time and no tolerance [U]; the test declares
    them and logs them in `inputs`. .01, .05 and .07 state their seeded property generators (case count [U]).
  - .01-.09 list all 15 §56.0 fields with values; `policy` is null throughout (exploratory, §26.5). One acceptance
    item each.
- BD-304 (6 children): .04 listed BD-354 (`WaterView`) and BD-146 (`CoatingState`) beside its ancestors, but neither
  is in BD-304's ancestry; they are now cited only, and the child is worked without them as the plan intends (L1
  `fchem-claim` registration, no L3->L3 edge): its test asserts the emitter side (mutating the inventory's `water`
  entry changes what `initial_water` resolves to; no other water value), superseding acceptance item 3's `WaterView`
  round trip, which is BD-354's own row clause; .01's `Bi_T_max`, `Bi_m_max`, `Da_max` were unmarked invented bounds,
  now [U] (the plan fixes only Bi_m <= 0.01 for 1 %) with a fail-closed default and its unit test, and its
  `DiffusionSpec` input is BD-350's; .03 gains the GF-77 (c) coupling (-4.020 K), unclosed-ledger and missing-card unit
  tests; .02's thick film gets its [U] fixture default; seeded properties (.01, .03, .04) state seed, count [U] and
  step bound; .05 states `inputs`, `refusal`, `colour`, `grants`, `policy`; .01-.06 list the fifteen §56.0 fields. One
  acceptance item each; edges and labels unchanged.
- BD-309 (9 children): checked against the archive, §20A.6, §29.6, §54.15 and the §56.5 row. Every refusal code
  exists in §29.6, and every named input is in the ancestry (BD-302, BD-180 and BD-458 are cited only, never as
  edges).
  - .04's overlap plant now names `FCHEM-DATA-SPLIT-CUTS-GROUP`: per §20A.6, each route cluster is a
    `DependenceGroupId`, and a split with runs of one cluster on both sides refuses. It gets a failure row.
  - .07's missing-assay unit test names `FCHEM-GYM-PANEL-INCOMPLETE`.
  - .05 logged a bare `policy`. It is now null, and the selection-policy digest travels in `inputs` (as in .06);
    superseding acceptance item.
  - .08 gains `crate:fchem-gym`: its unit-tested seal guard is code. Its file is [U], beside .01's record.
  - .01, .03, .05, .06 and .07 state their seeded property generators (case count [U]). .01-.09 list all 15 §56.0
    fields with values. One acceptance item each.
- BD-310 (4 children): checked against the archive, §28A/§28A.1/§28A.2 (L6171-6257), §29.6, §50.4 G-PORT-101
  (L12347), §51.1 (L12426, L12464), §52.2 RISK-41 (L12579), §53.1/§53.2 and §54.13 (L13227-13229). All five cited
  refusal codes exist in §29.6; BD-302…BD-307 are not in the ancestry and are now cited only (A03's state and pointer
  written from §28A). RISK-41 (coverage row) is now content: .02 reports each of its three signals with its value and
  source section, never cleared, with a planted record. .01 states the G-PORT-101 tranche rule (dated window end =
  continuation decision; values [U], fail-closed one-RULE-1.1-run envelope unless OPEN-OWN-02 approves) and completes
  A06's entry and A10's kill cells from §28A.1; .02's OPEN-OWN-10 default read "ester and ether", now the §53.2 text
  (ester, ether and polycarbonate, no cross-family pooling); .01-.03 gain planted records for every rule (both
  directions); .01-.04 list the 15 §56.0 fields (`policy` null, `journey` null). One acceptance item each; edges and
  labels unchanged.
- BD-311 (11 children): checked against the archive, §54.0 rule 6 (L12880-12892), §54.15 three scorecards
  (L13325-13337), G-PORT-100 (L12346), KILL-PORT-100 (L12414), KILL-WEDGE-14, RISK-42, PD-149/PD-265 (App. K) and
  §29.6. Edges, labels and ancestry inputs correct (BD-459, BD-307 and the other M2 siblings stay `Pending` deficits).
  .04, .05, .06 and .10 logged the validator's PD id in the §56.0 `refusal` field, which holds a typed refusal; §29.6
  has no scorecard code, so the defect now goes in `outcome` and `refusal` is null (superseding items on .04 item 3
  and .10 item 2). .01's "a receipt with no class refuses" is now a non-zero exit naming the path, with no code
  minted. .07 gains §54.0 rule 6's experimental-design gain (a measured experiment-selection gain alone makes a
  product exit) and KILL-PORT-100's consequence (one open next-review item per target task, never filled by the
  tool; refusal-safety verdict unaffected), each with a unit test. .02 gains §54.15's per-scorecard status rule
  ("excellent on the first ... the report says so"; no overall verdict) with a unit test. Seeded property generators
  are stated (.01-.04, .09; case count [U]); .01-.11 list the 15 §56.0 fields (`policy` null). One acceptance item
  each.
- BD-180 (11 children): checked against the archive, §37.5 G-WEDGE-02 (L12333), §54.0 rule 6 (L12880-12892), §54.4
  kills, crates and claims (L13004-13010), §54.15 (L13325-13337), §56.6 minting (BD-675, next id above), KILL-PORT-100
  (L12414) and §29.6 (the three row-form codes exist). Every input, projected producer and cited bead is in the
  ancestry (BD-154, BD-158, BD-162, BD-191, BD-500, BD-193, BD-501, BD-606 included); edges and labels correct; no
  `policy` misuse. .06 gains §54.0 rule 6's experimental-design gain (a measured experiment-selection gain alone makes
  a product exit), KILL-PORT-100's "next phase review must name ..." and "Refusal-safety gates are unaffected", and
  §54.15's separate reporting, each with a unit test. .05's BD-501 replay states BD-501.05's stochastic fixture
  (one registered seed per replicate, rejections / runs at α = 0.05, 20,000 runs per case per §25.7, no integrator,
  the two CGR-80 OC entries) and takes BD-501.05 as an input. .01-.11 named "the §56.0 fields" without values; each
  now lists the fifteen (`policy` null, branch form via BD-143's manifest digest in `inputs`; `refusal` only a §29.6
  code a row form records). One acceptance item each.

## Proposals

- BD-403: BD-354's ledger cannot book two transfers BD-403's cards need: a removal to the counterface (§39.2
  `removed`: "mass to the wipe, counterface or medium") and a rest-only bloom from bulk to surface; plan text "each
  with its amount per reservoir (bulk, surface layer, wipe, medium, vapour)" (App. glossary L14445; same list §39.2
  L9004) → "(bulk, surface layer, wipe, counterface, medium, vapour)", with §39.2's `MigrantTransition` list gaining
  the counterface and bulk-to-surface transfers (or a ruling that counterface transfer is never booked).

## Questions for the lead

Each question carries the fail-closed default the polisher applied; that default governs in the beads until the
lead rules.

- BD-004: the lock field that carries a not-admitted row's reopening event is unnamed in §41.5; default used: a per-row field named in the evidence, holding the row's gate cell text (BD-004.05).
- BD-020: stale acceptance items in BD-020.08 (item 3) and BD-020.18 (item 3) name the old `bead` value; default
  used: the appended superseding items govern.
- BD-130: the near-1 s refusal of §38.4 ("refused below the validated contact time") has no FCHEM code in the plan;
  default used: the point carries §23.3's `out-of-domain` flag and is not scored (BD-130.04)
- BD-154: the container's Decomposition table still lists .02 as depending on .01 only; default used: the
  container body is left unchanged (polishing may not edit it outside a new child), and the edge in `br` governs
  (resolved: cc_p1 updated the table row)
- BD-501: G-GYM-80 (a)/(d) false-failure rates and seed counts are not given in the plan; default used: stated in
  the CGR-80 registration, then frozen by CGR-05 (BD-501.05).
- BD-501: `PerProtocolCausal` without identification assumptions and an edit after sealing have no FCHEM code;
  default used: refused at sealing / refused on digest mismatch (BD-501.02, BD-501.01).
- BD-460: the container's Decomposition row for BD-460.04 still lists "BD-460.02" only and says .03 and .04 run in
  parallel; default used: the new edge governs, and the lead refreshes the table at `nest`.
  (resolved: cc_p1 updated the table rows for .04 and .06 and the order sentence)
- BD-460: bisection bracket width is not in the plan; default used: an input recorded and printed beside `e*`.
- BD-458: may a CGO-03 reviewer who shares the transcriber's weights pass the workflow check? default used: yes, per §27.1 ("an independent actor for workflow purposes, not independent evidence"), logged as one actor, with the independent check mandatory; BD-458.05 item 4 governs over item 1
- BD-155: the plan gives no cohort count for BD-155.04's false-pass property; default used: registered as a CGR-80
  entry before the test runs.
- BD-162: the estimator and the arm (a) contrast behind "95 % paired lower bound > 0" are not given in the plan;
  default used: one-sided Student-t (df = 9) on per-seed `0.7 × baseline_cost − voi_cost` (arm (a)) and on the
  regret-plus-cost difference (arm (b)), named in the frozen campaign record before any run (BD-162.05).
- BD-159: the band's construction and width, the out-of-domain baseline, the M2 refusal-event producer and what a
  refusal-rate alarm demotes are not in the plan; defaults used (BD-159.11 [U]): bands registered per endpoint
  centred on BD-056.03's digest, missing band refuses `FCHEM-CLM-MONITOR-UNREGISTERED`, refusals read from
  `fchem-ledger`, the alarm freezes promotion and only a `DataDefect` resolution cascades demotions.
- BD-159: the container's `**Container.**` line still says 10 children; default used: left unchanged (polishing
  edits only the Decomposition section), and the Decomposition list and table govern.
  (resolved: cc_p1 updated the note to 11 children and appended a superseding container acceptance item)
- BD-506: the Bayes-error threshold for a confusion edge is not given; default used: the fixture's 0.05 target
  (§27.4's "needs about 174 specimens for 0.05"), recorded with the fixture (BD-506.03).
- BD-163: the plan names no `GateKind` variant for G-GYM-05; default used: fixed at registration before the run,
  with CGR-80's OC fields registered if it is `StochasticOperatingCharacteristic` (BD-163.04).
- BD-503: §26.5 does not say what happens to a `Decision` STOP with unresolved cells and no recorded justification;
  default used: refused, and the campaign continues (BD-503.03).
- BD-457: the container's Decomposition row for BD-457.06 says "the four planted/honest pairs"; default used: the
  container is left unchanged (no edge or child was added) and BD-457.06's six pairs govern.
  (resolved: cc_p1 updated the container row to six pairs)
- BD-457: the plan does not say which analysis law serves which target level on the six-lab case; default used: a
  law that cannot serve a level refuses it rather than reporting another level's value (BD-457.05).
- BD-166: the plan names no refusal code for a scoring run reading the MVC-1 holdout before its seal (§27.1);
  default used: `FCHEM-GYM-SEALED-READ` (§29.6 [840]), the sealed-read lane violation (BD-166.04).
- BD-166: the container's Evidence (and archive) says "signed shortfall record"; default used: read per §47.3 as
  attributed and review-attested, carried in BD-166.04 and BD-166.06 (container text unchanged).
- BD-400: the re-open trigger of BD-400's §54.9 shelving record is unnamed; default used: the §56.6 M3 row's
  opening condition, PROT-DSC-60 data (BD-400.11).
- BD-400: the container's Evidence says "Signed `§54.9` record"; default used: attributed and review-attested,
  never an authenticated signature (§47.3), recorded in BD-400.11 and BD-400.13.
- BD-167: no journey bead composes the Shadow round trip, so the e2e's `journey` value is unset; default used:
  `journey` = null and `stage` = the fixture name, as §56.0 sets for non-journey checks (BD-167.08).
- BD-170: §37.4's J-A-03 row lists foam-layer effusivity and Prony comfort at skin temperature, but no bead in
  BD-170's ancestry names the in-band Prony card that feeds stiffness and `TASK-J-A-03-01`; default used: a measured
  card from the sealed corpus, else the quantity is a flipping unknown and the touch ranking is not scored where
  the worker stage refuses (BD-170.05, BD-170.07).
- BD-353: §16.6 names no planted defect for the frame arm; default used: a ternary frame map dropping the
  Maxwell–Stefan cross terms, [U], must fail (.06, .09).
- BD-191: G-PROT-02 forbids a protocol code in any `fchem-protocol` source file, and the plan does not say
  whether test files count; default used: they count, so the card tests load cards as data (.01-.04).
- BD-403: how is a counterface removal booked? default used: it is unbookable, so it refuses
  `FCHEM-DUR-SURFACE-MASS-UNCLOSED`; a burnish-only `Rub` applies (BD-403.02).
- BD-403: how is a bloom booked without a bulk-to-surface `MigrantTransition`? default used: an internal move
  between the inventory's `bulk` and `surface` reservoirs under the card's declared `Rest` map, total unchanged
  (BD-403.02).
- BD-403: §29.6 names `fchem-claim` with `fchem-gym` as the raising crates of `FCHEM-GYM-TACK-BY-FRICTION`; default
  used: the check sits in `fchem-durability` at the endpoint boundary, with the canonical code (BD-403.03).
- BD-403: the re-open trigger of BD-403's shelving record is unnamed; default used: G-DUR-61 arms (a), (b), (d) and
  (e) recorded green (BD-403.10).
- BD-354: §9.8 names no planted defect for GF-53 arms (b) and (c); default used: (b) an unbooked wipe removal
  (the plan's unbooked-loss refusal), (c) [U] a repartition that does not return to equilibrium (.06).
- BD-404: arm (a) needs "a common readout gets different predictions", but without an admitted card the slot has no
  response coupling; default used: the frozen planted world carries a fixture-only structural-relaxation card, never
  admitted, its predictions `Estimated` (BD-404.08).
- BD-404: the plan names no FCHEM code for a missing slot in a flagged family, for a card transfer across a
  different known structural history, for an unkeyed Tg input, or for an erasure past the degradation threshold;
  defaults used: `FCHEM-DUR-STRUCTURAL-STATE-UNKNOWN` for the first two (BD-404.02); refusal before evaluation or
  application, logged, for the last two (BD-404.01, BD-404.03).
- BD-404: the re-open trigger of BD-404's shelving record is unnamed; default used: G-DUR-60 arm (a) recorded
  green (BD-404.10).
- BD-174: §54.0 rule 7 leaves the portfolio action to "the registered decision policy", which the plan does not
  state for KILL-RUNG-02's rows; default used: `Stop` on all-atom MD when KILL-RUNG-02 fires, `Continue` when it
  does not (BD-174.06).
- BD-173: does a `Pending` quarter (no measured unmet condition) extend, reset or keep the KILL-WK-02 streak?;
  default used: it keeps it (neither extends nor resets, as the no-measurement form), and is never `PASS`.
- BD-173: which §54.0 rule 7 disposition does "no admitted worker, no RECONV measurement" carry?; default used:
  `OperationallyBlocked`, or `Unavailable` on KILL-WK-03's no-qualified-host branch (§43.4 DESIGN item 3).
- BD-173: what date anchors the 30-day `fs-material` churn window?; default used: the pinned FrankenSim rev's
  commit date, stored in the record, so a rerun gives the same count.
- BD-176: BD-176.02 acceptance item 1 carries the old INV-GYM-01 gloss; default used: the appended item governs.
- BD-178: BD-178.07 acceptance item 1 says "slope `2.0 ± 0.2`" for CG1-06; default used: the superseding item
  governs (slope 2 until the roundoff floor, band from `fchem-gate-tolerances.toml`).
- BD-184: no bead is named to attach the six-field contract to FCHEM-PROT-NO-ADMITTED-RUNG (§37.6 L8484-8485);
  default used: BD-184.09 checks it and fails closed if absent (no weaker pass).
- BD-301: BD-301.02 acceptance item 1 credits `A03` to UA-40; default used: the superseding item governs (UA-40
  "R3X review, S01"; UA-41 "R3X review, S01, A03").
- BD-306: BD-306.03 item 3 and BD-306.09 item 1 log `policy` as the decision-function digest; default used: the
  superseding items govern (digest in `inputs`, `policy` null).
- BD-302: §20A.3 caps the local integrator at 64 lumped states but names no §29.6 code for a larger route;
  default used: refused before any step with no `ProcessPrediction`, code [U].
- BD-305: BD-305.06 item 3 glosses INV-WEDGE-03 as "fresh receipt on every merge"; default used: the superseding
  item governs (§37.2 `EveryMerge` for the receipt; INV-WEDGE-03 is the outcome ratchet).
- BD-303: BD-303.01 acceptance item 1 carries `n_CO2_gen(t) = n_H2O_0 · X_W(t)`; default used: the superseding
  item governs (CO2 = water reacted, `X_W` as §20A.2 defines it).
- BD-307: BD-307.07 item 3 logs `policy` as the decision-function digest; default used: the superseding item
  governs (digest in `inputs`, `policy` null).
- BD-307: the "refuses" in BD-307.01 (ordering guard), .06 (check before the fixture) and .07 (changed
  decision-function digest) map to no §29.6 code. Default used: no code is minted. The request is denied before
  any outcome is read, and the cluster or observable is recorded ineligible or unscored (§20A.6's own
  consequence). Each row is marked [U].
- BD-304: BD-304.04 acceptance item 3 asks for a `WaterView` round trip, which needs BD-354 (not an ancestor);
  default used: the superseding emitter-side item governs here, and the view half stays BD-354's row clause
  ("`CoatingState.water` a view of the inventory's water entry", §56.5 L14116).
- BD-309: BD-309.05 item 3 logs `policy` with no value; default used: the superseding item governs (`policy`
  null, selection-policy digest in `inputs`).
- BD-309: these refusals map to no §29.6 code: .03's digest-mismatch refusal, .07's second reveal and .08's
  seal-before-arms refusal. Default used: no code is minted; the refusal is reported with its evidence, the design
  stays unsealed, and the score is zero. Each is marked [U]; the same holds for BD-307.01, .06 and .07.
- BD-311: BD-311.04 item 3 and BD-311.10 item 2 put the PD id in `refusal`; default used: the superseding items
  govern (defect in `outcome`, `refusal` null).

## Process notes

- Work split: cc_p1 polished BD-004 and BD-035 and made the follow-ups below; 15 subagent batches of three to five
  families each, at most two at a time, polished the other 65 families under one written brief (in the session
  scratchpad). Totals: 545 of 630 children changed, one child added (BD-159.11, the §11.3 refusal-rate monitor, with
  an edge from its close-out), and 12 containers edited only in their Decomposition rows, order sentence,
  `**Container.**` child count or with a superseding acceptance item (BD-154, BD-159, BD-162, BD-169, BD-170,
  BD-171, BD-184, BD-306, BD-400, BD-457, BD-458, BD-460).
- cc_p1 follow-ups: BD-154, BD-460 and BD-457 container rows brought in line with the new edges and arm count;
  BD-159's container note and range counted BD-159.11; BD-163.02 and .04 stopped logging the selector in the §56.0
  `policy` field (found by a partition scan after batch 12 met the same misuse; BD-178 was routed to its batch);
  BD-004.05 names FD-24 and FD-30 to FD-33 as pinned-binary rows, closing the last two uncovered App. K IDs.
- Recurring defects fixed across the partition: the `bead` log field naming the plan bead instead of the child
  (BD-004, BD-020, BD-036, BD-039); e2e sections that said only "the §56.0 fields", now listing all fifteen with
  values; the `policy` field holding a branch form, selector or digest (now the policy fingerprint or null, with
  digests in `inputs`); untested failure rows and refusal codes; stochastic fixtures without seed, sample size,
  start point or step bound ([U] where the plan is silent); "signed" read as attributed and review-attested, never a
  cryptographic signature (§47.3, §47.7 rule 4).
- Rule incident (RULE 1): early in the round a subagent overwrote and then removed `reflow.py`, a helper script
  cc_p1 had written in the session scratchpad (not a tracked file). cc_p1 recreated it and added an explicit
  never-delete, never-move rule to the subagent brief; no later batch removed any file.

## Checks

```
$ python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD, WP or FW id; epics,
children and their edges follow DECOMPOSE_BRIEF.md
$ python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems
lint (hierarchy): 307 of 258 plan beads decomposed; 2704 children; 0 with problems
$ br dep cycles --json
{"cycles":[],"count":0,"active_count":0,...}
$ python3 -I planning/tools/bead_coverage.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md --list
subsections: 359; named by a bead 358; exempt 1; uncovered 0
Appendix K IDs: 1554; uncovered 0
```

PASS BEADS R3 cc_p1 DONE
