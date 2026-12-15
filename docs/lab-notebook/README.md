# FrankenChemistry lab notebook

These are the December 2026 research runs on cooling materials, reversible coatings and liquid mixtures.
Start with the **[two-feed experiment](surface/RESULTS.md)**. It shows how a failed prediction led to
a follow-up formulation chosen after seeing the results. Open the [blend explorer](surface/research.html) from a local
checkout to move between the feeds. The plots work offline. A Git hosting site may display HTML as source.

Two other results change which experiments are worth doing.

- **[Coating mechanics](coating-mechanics/RESULTS.md)** revisits an apparently successful switch.
  Replacement bonds can reconnect the simulated network after the original load-bearing bonds have broken.
  Read this before interpreting gel recovery as strength recovery.
- **[Cooling on reuse](cooling-rate/RESULTS.md)** shows a reversal. With the assumed slow freezing rate,
  PW05 absorbs 2.54 kJ/m² more than P05 on first contact and 1.08 kJ/m² less on the third.
  The result changes with recovery time. [Check how much transition energy returns during rest](../delivery/BD-554/README.md#how-much-transition-energy-returns-during-rest)
  to see why high heat uptake can coexist with incomplete recharge and how a finer grid changes the
  simulated result at 47 minutes.

All model outputs here are **Estimated**. No new substance was synthesized, no manufacturing route
qualified and no validation grant issued. The studies used published data, illustrative inputs and
off-graph Python reference calculations. Some also exercised issued Rust recipes. The
[reference guide](../delivery/BD-554/README.md) explains the boundary and gives runnable examples.
The [prior work comparison](NOVELTY_LOG.md) separates what was already published about the ingredients
from the proposed experiments on mixing, thermal memory and acoustic timing.

## Finding an experiment

Each row links to the report and the associated files. Within each group, read down to see how later
tests revised earlier conclusions. The protocols describe what the analyst intended to predict.
The results include controls, failures and follow-up work.
Before retrying a failed prediction, check [what evidence would change the result](NEGATIVE_RESULTS.md).
Run `python3 -IB planning/tools/check_negative_results.py` from the project root to check the evidence
hashes, Bead references and page against the [source list](NEGATIVE_RESULTS.toml). The check appends
its result to the [FW-61 log](../delivery/FW-61/log.jsonl).

### Cooling and phase change

| Question | Read first | Inspect the evidence |
|---|---|---|
| Can two blends remember a mixing event? | [Six-paper test and candidate](thermal-memory/RESULTS.md) · [Interactive readout](thermal-memory/explorer.html) | [First freeze](thermal-memory/protocol.md) · [Transfer and pressure](thermal-memory/transfer.md) · [Replay](thermal-memory/REPLAY.md) |
| Could a slow or incomplete phase change fool the readout? | [Three more papers and a two-reading control](thermal-memory/extension/RESULTS.md) · [Trial planner](thermal-memory/extension/design.html) | [Missing-property test](thermal-memory/extension/plan.md) · [Assays and replay](thermal-memory/extension/REPLAY.md) |
| Can the split tolerate a late opening? | [Rebalanced loads, pressure sensitivity and two masked forecasts](thermal-memory/extension/CHALLENGE.md) | [Replay seven sources](thermal-memory/extension/CHALLENGE.md#reproduce) · [CLI examples](thermal-memory/extension/REPLAY.md#additional-challenge-operations) |
| Does changing the split solve the mixing problem? | [Four loads and a conflict between melting observations](thermal-memory/extension/CONTACT.md) | [Calculate a split](thermal-memory/extension/CONTACT.md#calculator) · [Replay](thermal-memory/extension/CONTACT.md#replay) |
| How accurately can we predict a pure melting point? | [Twenty structures, five papers and a mixture diagnostic](thermal-memory/extension/CRYSTAL.md) | [Replay the temperature comparisons](thermal-memory/extension/CRYSTAL.md#replay) · [Scores](thermal-memory/extension/crystal-scores.json) |
| Does the prediction transfer to new molecules and mixtures? | [19 held-out structures and six binary curves](thermal-memory/extension/TRANSFER.md) | [Replay and negative controls](thermal-memory/extension/TRANSFER.md#replay) · [Scores](thermal-memory/extension/transfer-checks.json) |
| Why did two acids miss? | [Equilibrium limits and specimen identity](thermal-memory/extension/ACIDS.md) | [Replay](thermal-memory/extension/ACIDS.md#replay) · [Checks](thermal-memory/extension/acid-checks.json) |
| Can we predict two alkane phase diagrams? | [31 masked interior temperatures and two eutectics](thermal-memory/extension/PARAFFINS.md) | [Run the solver](thermal-memory/extension/PARAFFINS.md#calculator) · [Replay](thermal-memory/extension/PARAFFINS.md#replay) |
| Can changing the crystals alone rescue the predictions? | [346 masked mixture observations and 15 eutectics](thermal-memory/extension/LATTICES.md) | [Activity and solid composition](thermal-memory/extension/LATTICES.md#calculator) · [Replay](thermal-memory/extension/LATTICES.md#replay) |
| Can we predict which crystal melts last? | [Nine diacid diagrams and a test for adipic and sebacic acids](thermal-memory/extension/ACTIVITY.md) | [Liquid free energies](thermal-memory/extension/ACTIVITY.md#calculator) · [Replay](thermal-memory/extension/ACTIVITY.md#replay) |
| Which published values can distinguish two foams? | [Precision and rounding](examples/foam-precision.html) | [Specimens and claim IDs](examples/literature.html) · [Estimates](examples/foamEstimate.json) |
| Can two ester blends distinguish three pressures? | [575 temperatures and a separate polyol test](pressure/RESULTS.md) · [Explorer](pressure/indicator.html) | [Replay](pressure/REPLAY.md) · [Controls](pressure/audit.json) · [Mixed-crystal model](../delivery/BD-554/README.md#allow-mixed-crystals) |
| Does separating the same inventory give two melting windows? | [Phase diagram](phase/report.html) | [Protocol](phase/protocol.md) · [Challenge](phase/challenge.md) · [Estimates](phase/predictions.json) · [Pressure test](phase/pressure_scores.json) |
| How much heat is useful inside a temperature interval? | [Melting windows](melting/report.html) | [Trial notes](melting/trial.md) · [161 forecasts](melting/forecasts.json) · [Scores](melting/final-scores.txt) · [Weighing variants](melting/variant-results.json) |
| Does the design survive nonideal mixing? | [Coexistence](coexistence/work.md) · [Plot](coexistence/report.html) | [Separation protocol](coexistence/trial.md) · [Feed](coexistence/lever.toml) · [144 scenarios](coexistence/lever1.json) · [Errors](coexistence/lle.txt) |
| Can a slab predict measured temperatures and fluxes? | [Heat-flow findings](heat-flow/work.md) | [Protocol](heat-flow/trial.md) · [Forecasts](heat-flow/panel1.json) · [Four panels](heat-flow/replay2.json) · [Sensor bias check](heat-flow/work.md#could-sensor-bias-explain-the-discrepancy) |
| Does the first-contact ranking persist? | [Repeated contact](contact/work.md) | [Ten uses](contact/ten-PB-replay.json) · [Calorimetry](contact/acid-score.json) · [Sensor protocol](contact/precontact.md) · [Robot scores](contact/robot.json) |
| How much does the freezing rate matter? | [Finite-rate recovery](cooling-rate/RESULTS.md) | [Illustrative rates](cooling-rate/rates.json) · [12 foam cases](cooling-rate/study3.jsonl) · [Panel retest](cooling-rate/panel-rate.json) |
| Does the best blend beat either ingredient alone? | [Repeated-use search and grid refinement](../delivery/BD-554/README.md#select-for-repeated-contact) | [Synthetic inputs](../delivery/BD-554/counted/screen.json) · [Two crystal models and pure controls](cooling-rate/screen.json) |
| Does the advantage hold on the same contact at both temperatures? | [Paired control search](../delivery/BD-554/README.md#does-the-blend-beat-the-controls-under-the-same-conditions) | [One command across two grids](../delivery/BD-554/README.md#choose-one-blend-across-two-grids) · [Heat storage and recharge](../delivery/BD-554/README.md#where-did-the-extra-heat-go) |
| Can one blend absorb enough transition heat and recharge between uses? | [Three trade-offs among 13 blends](../delivery/BD-554/README.md#which-blends-trade-uptake-for-recovery) | [Try 50% and 51% release](../delivery/BD-554/README.md#can-the-same-blend-meet-both-targets) |
| How much rest keeps PW05 ahead of P05? | [Recovery intervals and the fourth-use reversal](../delivery/BD-554/README.md#compare-recovery-intervals) | [Three uses](cooling-rate/recovery.json) · [Ten uses](cooling-rate/recovery-ten.json) · [Finer grid](cooling-rate/recovery-fine.json) |
| Should the filled foam go near the surface? | [Layer order and recharge at fixed inventory](cooling-rate/LAYERS.md) | [Six layouts](../delivery/BD-554/foam_layout.json) · [Thirteen comparisons](cooling-rate/layouts.jsonl) |
| Can pressure or surface contact change the choice? | [Loaded PU foam and the third-use reversal](cooling-rate/COMPRESSION.md) | [Compression assumptions](../delivery/BD-554/foam_compression.json) · [52 comparisons](cooling-rate/compression.jsonl) |
| Can temperatures predict the third contact? | [Two identical first contacts, opposite outcomes](cooling-rate/PROBES.md) | [Sensor assumptions](../delivery/BD-554/foam_probe.json) · [Probe histories and predictions](cooling-rate/probe.jsonl) · [Choose the next reading](cooling-rate/PROBES.md#what-should-we-measure-next) |
| Can one feed buffer two subzero bands? | [Ice and activity](ice/research.html) · [Sources](ice/REPLAY.md) | [Plan](ice/protocol.md) · [459 splits and 45 controls](ice/design.json) · [Heat transfer](ice/transport.json) · [Sensitivity](ice/stress.json) |

### Reversible coatings

| Question | Read first | Inspect the evidence |
|---|---|---|
| Where does an ideal network first span the sample? | [Gel onset](examples/coating-onset.html) | [Illustrative recipe](examples/jb01.json) · [Sweep](examples/jb01_sweep.json) |
| Can connectivity return during a hot hold? | [Kinetic study](coating-kinetics/coating-study.html) · [Study sequence](coating-kinetics/REPLAY.md) | [Protocol](coating-kinetics/protocol.md) · [Initial scores](coating-kinetics/scores.json) · [Transfer test](coating-kinetics/transfer-score.json) · [Hold histories](coating-kinetics/dwell.json) |
| Can a layer switch twice? | [Two transitions](reversible-coating/RESULTS.md) | [Criteria](reversible-coating/criteria.md) · [Original forecasts](reversible-coating/sealed.json) · [Scores](reversible-coating/scores.txt) · [960 scenarios](reversible-coating/robust.json) |
| Which original strands survive? | [Mechanical interpretation](coating-mechanics/RESULTS.md) | [Pulse](coating-mechanics/pulse.json) · [Recovery](coating-mechanics/rest.json) · [Tensile ranks](coating-mechanics/ranks.txt) · [Checks on 1,712 scenarios](coating-mechanics/proof.txt) |
| Does the same pulse pass on a finer grid? | [Run the synthetic coating example](../delivery/BD-554/README.md#coating-pulse) | [Recovery and retention criteria](../delivery/BD-554/pulse.json) |

### Liquid mixtures and transfer tests

| Question | Read first | Inspect the evidence |
|---|---|---|
| Which mixture errors can we fix? | [Ternary and acoustic corrections](ternary-response/RESULTS.md) | [Three replays](ternary-response/replay.py) · [Interior controls](ternary-response/scores.json) · [Temperature transfer](ternary-response/thermal_scores.json) · [Volume coordinates](ternary-response/size_scores.json) |
| How much do measured binary interactions improve liquid predictions? | [Fifteen-paper comparison](liquid-response/RESULTS.md) | [Run the model](../delivery/BD-554/README.md#liquid-response) · [Three freezes and replay](liquid-response/REPLAY.md) · [Lactate test](liquid-response/revisit.json) |
| Can three liquids vary acoustic delay at nearly constant impedance? | [Candidate formulation and nine-paper test](acoustic/RESULTS.md) | [Replay and freeze records](acoustic/REPLAY.md) · [Source conflicts](acoustic/audit.json) · [Proposed ternary](acoustic/redesign.json) |
| Can density vary at nearly constant refractive index? | [Optics](optics/report.html) | [Protocol](optics/protocol.md) · [Gradient predictions](optics/gradient/predictions.json) · [Scores](optics/scores.json) · [Proposed bench test](optics/bench.md) |
| Does evaporation preserve composition? | [Solvent comparison](vapor/report.html) | [Protocol](vapor/plan.md) · [Methods](vapor/methods.md) · [Predictions](vapor/freeze/prediction.json) · [Transfer scores](vapor/cross_results.json) |
| Which predictions transfer to new mixtures? | [Five-paper study](surface/RESULTS.md) · [Explorer](surface/research.html) | [Four forecast and score pairs](surface/REPLAY.md) · [41 post-reveal blends](surface/design.json) · [Butler calculation](surface/src/surface.py) |

## What was held out

**Forecast order is asserted for all 54 records on 23 study pages.** The [trial list](FREEZES.toml)
distinguishes archived predictions from digests and scored summaries from the actual outcomes.
Run `python3 -IB planning/tools/check_freezes.py` to check the recorded bytes, page disclosures
and commit order. A score committed later would still leave the date of access to the observations
unknown. The [cold-start forecast](thermal-memory/extension/cold.json) is the one such case.
Its bytes appear in `a23ab12`, ahead of the [scores](thermal-memory/extension/cold-scores.json) in
`b1cf043`. The other 42 archived forecasts lack strict precedence. Eleven more have only a digest.
The checks record local results in [FW-61](../delivery/FW-61/log.jsonl).
No external timestamp was requested (owner decision `fc-bd-001-bixl3`).

Use `--json` for the individual records, or inspect one after checking the whole notebook.
For example, from the project root run

```sh
python3 -IB planning/tools/check_freezes.py --trial thermal-memory/extension/cold
```

Read `history` alongside `score_kind`. Here the forecast precedes a **summary**, so
`outcomes_ordered` is false. A digest-only record names a public checksum list or a specific
constant in the scoring program. It does not require access to a quarantined file.
Use `--log PATH` to write a separate receipt to a new file. Existing files are left untouched.

The [headline comparisons](TRIALS.toml) list the scores, controls and selection rule for each
reported masked comparison in the gallery. The count is specific to the stated endpoint.
Design searches have separate denominators. The list was reconstructed from the archived reports
and cannot establish that an unrecorded alternative was never tried. Later analyses need separate
confirmation. The other cards identify their calculations or retrospective comparisons explicitly.

Each of the 54 records also gives the population, conditions and source for its scope.
These summaries were reconstructed after scoring from the archived protocols and reports.
They cannot establish what was specified in advance. The checker verifies the public checksums
of those sources and reports. The website build compares the scope printed next to each score
with its record. A narrower comparison must be marked post hoc and cannot reuse the original score.
For a future Git-backed trial, include the trial ID, population and conditions verbatim on three
consecutive lines in the protocol. Its bytes must be present with the earliest forecast and stay
unchanged. The outcomes must appear later. These checks establish file order only.

In a masked run, the intended procedure was to select inputs and record predictions before inspecting
the corresponding outcomes. Programs could read the complete papers to make those splits. The analyst had access to the
source files. Local hashes establish identity, not independent custody or the absence of prior exposure.
Some comparisons use previously seen outcomes or empirical parameters. Rows from one study can be
correlated. The **1,565 scalar outcomes** in the surface study come from five papers.

Keep the original forecasts separate from designs selected after seeing the answers. For example,
the revised feed pair uses the measured surface tension curve. It needs a fresh experiment.
All these historical outcomes are now exposed. A new blind test needs unseen data and a separate custodian.

## Reading the files

- [sources.tsv](sources.tsv) maps study-relative original filenames and SHA-256 digests to archive paths.
  `identical` means the bytes match. `adapted` includes extracts, reformatted tables, link changes and
  reports edited for portability. `digest-only` records provenance for omitted material.
- The `original/` folders preserve run manifests. Entries refer to the original directory structure,
  including omitted files. Machine-specific prefixes were shortened. The digests inside those manifests
  belong to the historical files. Use [SHA256SUMS](SHA256SUMS) for the files in this checkout.
- The archive includes authored reports, computed forecasts, scores, controls, example recipes and
  attributed, redistributable literature records. Restricted or unassessed source documents, raw
  observation tables and private parameter files stay outside Git. The heat-flow and contact dashboards
  embedded measured traces. Their written reports and numerical comparisons are included here.
- Read units and error definitions in the accompanying protocol. Some forecast tables retain only
  row identifiers and computed fields. Preserve row order when comparing them with the original run.
  `study3.jsonl` has one JSON object per line. Historical test counts refer to the versions then in use.


## Check a local copy

From the repository root, verify the archived bytes and exercise the six interactive studies.
The Node checks run the embedded JavaScript with example controls. They do not measure visual layout.

```sh
(cd docs/lab-notebook && shasum -a 256 -c SHA256SUMS)
(cd docs/lab-notebook/pressure && shasum -a 256 -c SHA256SUMS && node check.cjs)
(cd docs/lab-notebook/surface && node check.cjs)
(cd docs/lab-notebook/ice && node check.cjs)
(cd docs/lab-notebook/coating-kinetics && node check.cjs)
(cd docs/lab-notebook/thermal-memory && node check.cjs)
(cd docs/lab-notebook/thermal-memory/extension && node check.cjs)
```

The [BD-554 reference tests](../delivery/BD-554/README.md) use Python, NumPy and SciPy.
The [literature reader](../delivery/FW-50/inspect_anchors.py) checks the repository's four
licensed packs with `b3sum`. These examples need no network or private data.

```sh
export OPENBLAS_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1 OMP_NUM_THREADS=1
D=docs/delivery/BD-554
python3 -IB -W error docs/delivery/FW-50/test_inspect_anchors.py
python3 -IB -W error -m unittest discover -s "$D" -p 'test_*.py'
python3 -IB "$D/reversible.py" "$D/reversible.json"
```

For the latest liquid mixture tests, see the [replay and custody notes](ternary-response/RESULTS.md#replay-and-custody).
For the surface study, follow the [separate replay instructions](surface/REPLAY.md). A matching digest verifies the computation.
Assessing predictive accuracy also requires the experimental outcomes.
