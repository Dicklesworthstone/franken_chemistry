# franken_chemistry

<div align="center">

[![status: partial M0 implementation](https://img.shields.io/badge/status-partial_M0_implementation-blue.svg)](./COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md)
[![License: MIT + Rider](https://img.shields.io/badge/License-MIT_+_OpenAI/Anthropic_Rider-blue.svg)](./LICENSE)
[![toolchain: nightly-2026-08-31](https://img.shields.io/badge/toolchain-nightly--2026--08--31-purple.svg)](./COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md)
[![unsafe: forbidden](https://img.shields.io/badge/unsafe-forbidden-success.svg)](https://github.com/rust-secure-code/safety-dance/)
[![substrate: FrankenSim](https://img.shields.io/badge/substrate-FrankenSim-teal.svg)](https://github.com/Dicklesworthstone/frankensim)
[![runtime: asupersync](https://img.shields.io/badge/runtime-asupersync-orange.svg)](https://github.com/Dicklesworthstone/asupersync)
[![deps: Franken-only runtime](https://img.shields.io/badge/deps-Franken--only_runtime-black.svg)](./COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md)

**FrankenChemistry is a partly implemented Rust laboratory for materials design. Today you can balance a reaction, check a formulation against weighing records and trace why the coating example refuses to predict service life.** [How we know](web/src/claims.ts)

The goal is to carry a material from molecules through processing and specimen history to virtual tests in
FrankenSim. The plan calls for comparisons with simple alternatives and controls before a design earns a
recommendation. A calculation alone cannot validate a material. Models yield `Estimated` results and the
admission verifier currently denies validation.

</div>

## Try it

With Bun and the [reviewed web module](web/CALCULATOR.md#inputs-outputs-and-installation) installed,
you can run the Rust web calculators in a terminal from the repository root.

```sh
bun web/src/calculate.ts balance 'C3H8 + O2 -> CO2 + H2O'
bun web/src/calculate.ts smiles 'OCCO'
bun web/src/calculate.ts admit H2O
```

The coefficients for the reaction are 1, 5, 3 and 4. The other commands return the molecule ID
for the supplied structure and the admission receipt for the molar-mass enclosure of water.
See [the terminal examples](web/CALCULATOR.md) for all eight operations, including a batch where a
1 mg change makes the weighing record incompatible with the recipe.

For a worked foam example, [open the offline batch calculator](web/CALCULATOR.md#compare-two-melting-scans-offline).
It runs the Rust weighing calculation on two editable files. The synthetic repeat scan gives half the original
melting heat on the same core sample. The finished pad has a separate full-melt estimate.

For the staged `fchem` command, build from the repository root.

```bash
cargo build --release --locked --manifest-path annex/Cargo.toml -p fchem-cli
```

On a Mac whose `cargo` sends its builds to Linux workers through `rch`, that command gives a program that does not run
on the Mac. Run `python3 planning/tools/fchem_mac.py` instead. It puts a program for Apple silicon at the same path, but
only if it gives the recorded answer to every recorded question. [Build on a Mac](annex/README.md#build-on-a-mac) says
more.

After the build succeeds, run these six examples in the same shell. The first line locates the binary in Cargo’s
output directory, including when you set `CARGO_TARGET_DIR`.

```bash
fchem_bin="${CARGO_TARGET_DIR:-annex/target}/release/fchem"

"$fchem_bin" formula balance C3H8 O2 --to CO2 H2O
"$fchem_bin" formulate recipe crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml
"$fchem_bin" compare index crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml \
  annex/fchem-cli/examples/inputs/illustrative-2k-pu-index-108.toml
"$fchem_bin" durability screen data/journeys/j-b-02-coating-refusal/tasks/TASK-J-B-02-01.req
"$fchem_bin" --args annex/fchem-cli/examples/cases/pad-overnight.args
"$fchem_bin" --args annex/fchem-cli/examples/cases/coating-sink.args
```

The first balances propane combustion. The second compiles an illustrative polyurethane coating recipe and gives the
isocyanate index its datasheet ranges allow. The third asks whether two recipes really differ within those ranges, and
which assay would tell. The fourth refuses to predict coating service life and lists the measurements that would help
answer the question. Exit code 2 is expected for that refusal.

The last two start from a recipe. How much of its cooling does a foam pad get back overnight? How much of a coating that has
not cured completely can leave it in 30 days? Each file holds one long command and explains its options. Copy it, put
in your own recipe and values, and run it with `--args`. All values in them are made up.

Every result says what kind of claim it is. This early build prints `NoClaim` for bookkeeping, `Estimated` for models
and `Refused` with a reason. `"$fchem_bin" --help` lists the verbs. [More in `annex/`](annex/README.md#try-it).

Two worked examples show how a choice of inputs can change a decision.

- [Which chains can separate from a solvent?](docs/implementation/POLYMER_SOLUTION.md) Two synthetic distributions
  have the same number and weight averages. Only one can lower its free energy by separating in the model.
- [Should two capsule feeds share a liquid?](docs/implementation/MELT_WINDOW.md) Changing the starting temperature
  can reverse the comparison. With a measured scan, you can also [integrate the heat in the working range](docs/implementation/PCM_RETENTION.md)
  or [use the scan shape in a contact calculation](docs/implementation/SCAN_TOUCH.md).

## Status

> **M0 is partially implemented.** The thirteen M0 crates cover exact arithmetic and atomic weights, formulas and
> reaction conservation, molecular graphs, polymers, water-aware formulations, ingredient and route identities,
> content-addressed records, specimens and exposure histories. They also supply typed claims and refusals,
> admission, pack licensing, the verification harness and resource controls. One of the thirteen,
> [`fchem-xcheck`](docs/delivery/FW-58/CLOSEOUT.md), independently computes both exact bounds for molar mass
> on supported formulas without isotope labels. For example, `H2O` gets two checks and `[2]H2O` gets one.
> K-VER decides admission in both cases. The sealed corpus contains
> [four CC-BY-4.0 literature packs](docs/delivery/BD-056/seal_record.toml).
> [Inspect the rows by specimen and method](#inspect-the-literature-packs).
>
> Three journeys run through `cargo xtask journey run`. J-B-01 now reports the commanded index and active-hydrogen
> balance conditional on the illustrative input cards. Network and tack stages remain absent. J-B-02 refuses the
> service-life question and names the measurements needed to answer it. The synthetic J-A-01 recipe gives
> a capsule mass fraction of 3/10 and an unscored upper budget of 60 kJ/kg of composite for full transition.
> This estimate cannot establish cooling. The real profile still lacks a permitted, sealed matrix.
> An [off-graph research example](docs/delivery/BD-554/README.md) uses the Rust recipe reports to
> compare isolated and pooled phase-change blends, including nonideal mixing heat and weighing samples.
> It also [simulates transient heat flow](docs/delivery/BD-554/README.md#heat-flow-over-time) through
> layered blends and partially recharged articles. Only one of four historical panel tests met both
> core-temperature targets. The foam prediction remains experimental.
> Open the [J-A decision chart](docs/delivery/FW-73/decision.html) locally to see when uncertainty in either
> foam reverses the ranking, or when supercooling puts overnight recharge in doubt.
> The [finite-probe example](docs/delivery/BD-554/README.md#finite-contact-rest-and-reuse) follows a
> sample across repeated uses. The [published foam comparison](docs/delivery/BD-554/README.md#published-foam-comparisons)
> reads two sealed literature packs and tests whether a cooling advantage survives repeated contact
> under explicit melting and freezing time assumptions. A separate calibrated sensor model achieved 0.150 K mean absolute
> temperature error over 240 held-out robot contacts in one session.
> The [reversible coating example](docs/delivery/BD-554/README.md#reversible-coatings) compares
> isolated premixes with a uniform film of the same mass. The [pulse test](docs/delivery/BD-554/README.md#coating-pulse)
> checks whether the skin reconnects while the body retains its original strands and shows when
> this result changes on a finer grid.
> Adhesion, clean release and coating lifetime remain unmeasured.
>
> **M0 exit (BD-075) remains open.** On 26 December every check of the merge lane passed at one revision, `30adb700`.
> The [record of attempts](docs/delivery/FW-74/attempts.jsonl) lists the runs that failed or were lost before that, with
> their causes. The [exit record](docs/delivery/G-WEDGE-00.md) shows eight of the nine criteria of plan §37.5
> met. Structure parsing missed its target and used its fallback. No kill criterion fired.
> All 29 M0 verification gates have a reusable receipt there. [Replay the review](docs/delivery/BD-075/README.md)
> to see which receipts still apply after a change and how the five components and the graph round trip
> determine `G-RUNG-01`. Only the x86-64
> branch was run ([single-ISA record](docs/delivery/SINGLE_ISA_BRANCH.md)). The exit waits for one
> protected integration (G-SUB-103) and for the close-out of its remaining issues.
> K-VER admits model-free enclosures only. No measured or validated chemistry claim is admitted.
> See the [23 December reality check](docs/delivery/REALITY_CHECK_2026-12-22.md) for the working examples and gaps,
> the [21 December review](docs/delivery/REALITY_CHECK_2026-12-21.md) for the previous comparison,
> and the [earlier verification results](docs/delivery/REALITY_CHECK_2026-12-11.md) for scope and revisions.
> See [the implementation status](docs/implementation/SR0.md) for usage, verification and remaining boundaries.
> The design is [`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`](./COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md)
> (version 0.9; 17,114 lines at the R7 snapshot, `planning/reviews/snapshots/PLAN_R7.md`). It went through seven
> review rounds and two external deep reviews before any code was written.
> [How the plan was produced](#how-the-plan-was-produced) records each round and its findings. The work is tracked as
> `br` issues in `.beads/issues.jsonl`. The kernels are partial under the plan's §0.2 definition. They do not close a
> milestone or admit a physical claim.

> **A note on tense.** The linked SR0 implementation status describes working code. Everything from `## TL;DR`
> on describes the **target state** in the plan, except "How the plan was produced" and the current tree under
> "Repository layout", which describe what exists. Present tense ("`fchem-admit` holds the only verifier") describes
> the design, not running code. Every command is a target-state command quoted from the plan, and section numbers (§)
> point into it. Counts are as of the R7 plan, frozen as `planning/reviews/snapshots/PLAN_R7.md`; accepted bead-polishing
> proposals may amend them in detail. The plan's labels carry over:
> **FACT** (verified in a cited file, command or audited claim), **DESIGN** (decided), **HYPOTHESIS** (names the test
> that would confirm or kill it), **TARGET** (a measurable goal, not yet a measurement), **OPEN** (unresolved, with a
> fail-closed default) and **[U]** (an external statement not verified in the program) (§0.1). One plan rule binds
> this file too: "Validated" appears here only as the name of a claim class, never as a description of any result,
> because a "Validated" on any surface without an admission receipt is an anti-goal (§4.3 item 4; KILL-WEDGE-05).

| Exists now | Target state (the plan) |
|---|---|
| A Rust workspace with thirteen crates (elements, formula, molgraph, polymer, formulation, registry, specimen, claim, admit, packs, vv, runtime, and the independent checker xcheck), a staged `fchem` command in `annex/`, JSON examples, unit and integration suites for the crates and `xtask`, the journey runner with three journeys, `cargo xtask ci`, the claims registry with 29 historical single-ISA gate records, and a sealed `data/chemdb` holding 4 curated CC-BY-4.0 packs | Full M0 exit (`BD-075`), green flagship journeys, expanded measured corpus, and scientific admission |
| The plan, version 0.9, dated 2026-11-28 | 28 main-workspace crates, a worker workspace, an MCP workspace and `xtask` (§44) |
| The modes-of-reasoning case file, report and 152 audited claims | `fchem`, `fchemd` and `fchem-mcp` binaries over one verb registry (§29) |
| The Brenner session, the idea wizard and the drafting spine (`planning/`) | Journeys `J0-touch`, `J0-network` and the coating refusal journey on every merge (§37) |
| Review prompts, reviews, integration logs and frozen plan snapshots | Expanded measured `data/chemdb` corpus, green flagship journeys under `data/journeys/`, and a full receipt ledger (§44.1) |
| `AGENTS.md`, `CHANGELOG.md`, `LICENSE`, `.gitignore` | A 36-month delivery in seven phases, M0–M6 (§54) |

---

## Use the current SR0 slice

For a quick J-A example, use the [offline chart](docs/delivery/FW-73/decision.html) or run the same comparison
from the repository root with Python 3.11 or later.

```sh
python3 -IB docs/delivery/FW-73/decision.py contact 26.19 113.4 --errors 0.20 2
python3 -IB docs/delivery/FW-73/decision.py recharge 27.10 100 --supercooling 4 --supercooling-error 0.10
```

The rival foam absorbs more heat over 30 minutes at the center values. Varying its melting point by ±0.20 K
and fusion heat by ±2 J/g together leaves the ranking unresolved. The overnight example straddles the 90% target.
Both are `Estimated` results for one [assumed scenario](docs/delivery/FW-73/ACCURACY.md). See
[the research summary](docs/delivery/FW-73/CHARTER.md) for the distinction between measured inputs, predictions
from neighbours and predictions from molecular structure alone.

**Does the same foam still lead on the second use?** The recharge chart starts fully melted. To start the rest
with the heat and melt profile left by the first contact, use the [two-contact comparison](docs/delivery/FW-73/repeat.py)
with NumPy and SciPy. Each `--shifts` pair gives assumed supercooling in kelvin for the rival and reference, in that
order. The two pairs below are alternative scenarios.

```sh
python3 -IB docs/delivery/FW-73/repeat.py 26.19 113.4 --shifts 2 2 --shifts 4 2
```

At 2 K for both foams the rival absorbs more heat on both 30-minute contacts. At 4 K for the rival it leads by
0.46 kJ/m² on the first use and trails by 6.02 kJ/m² after eight hours at 22 °C. That leaves the second-use
ranking unresolved across the two cases. During that rest the rival releases 48% of the latent heat present at
unloading, equivalent to 40% of full capacity. Try `--rest-minutes 60` for a shorter rest or `--json` for both grids
and the heat balances.
These `Estimated` results assume a fixed 25 mm layer and a shifted freezing curve. Check heat flux and temperature
on the same sample through both contacts and the rest before drawing conclusions about a real foam.

**Can the same material clear contact and recovery?** For the separate trials, find the
[melting intervals that satisfy both tests](docs/delivery/FW-73/ACCURACY.md#which-melting-points-work-for-both-tests).
At 113.4 J/g and 4 K of supercooling, different parts of the range pass each test. No midpoint
from 26 to 27.5 °C clears both in the chart. Try 2 K to see where the two ranges overlap.

```sh
python3 -IB docs/delivery/FW-73/both.py 26 27.5 --pair 113.4 4 --threshold 0.9
```

**Can the model name the winner and miss both heat totals?** In a local website preview, open
`/research/measurements/#probe-reader`. Keep the three simulated pairs for case 39. Choose
**Try 0.0329–0.0331**, open **Do both heat totals fit?** and try the case 39 heats.
Then add 1,000 J/m² to both with **Try both +1,000**. The sign still agrees, but no single
history fits both totals. The [raw flux example](docs/delivery/BD-554/PROBE_HEAT.md) also allows
uncertainty in the meter gain.

**Does cooler foam let as much water evaporate?** In the [paired plate example](docs/delivery/FW-82/BREATHE.md),
the synthetic candidate absorbs 530 J/m² in ten seconds against 400 J/m² for the reference.
Its vapour resistance is 30 m² Pa/W against 10 for the reference. In a local website preview, open
`/research/measurements/#wet-plate` and choose **Overlap**. The two ranges overlap, yet the
candidate still resists vapour more because the foams share one calibration. Choose **Tie**
or **Reverse**, then save the readings to replay that comparison from the command line.

The [heat balance](docs/delivery/FW-82/CONTACT_BALANCE.md) follows the same two contacts. In this example the
denser cut takes in 130 J/m² more and uses 60 J/m² less for melting. The [force and thickness readings](docs/delivery/FW-82/LOADED_TOUCH.md)
show why two cold cuts can each appear soft enough yet require different calibrations of the same force gauge.

**Does a foam stay within a stiffness range at every test point?** In the
[nine-point shear example](docs/delivery/FW-82/DMA.md#does-the-foam-stay-inside-its-storage-band), the
synthetic foam gives 95 kPa at 33 °C and 1 Hz. That clears a 40–150 kPa window. At 30 °C and 2 Hz
it exceeds the ceiling. At 36 °C and 0.5 Hz it falls below the floor. The command tests those listed
conditions only. A separate recovery measurement is needed to judge how the foam springs back.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/superpose.py" "$D/foam-cool.csv" "$D/foam-reference.csv" "$D/foam-warm.csv" \
  --reference 306.15 --vertical none --glass-events 1 --first-order none \
  --factors 0.5 1 2 --peaks-hz 1 --laws 0.001 5 --unlisted-times \
  --storage-grid 40000 150000 --temperatures-c 30 33 36 --frequencies-hz 0.5 1 2
```

The [paired recovery example](docs/delivery/FW-82/DMA.md#does-the-same-foam-recover-in-time) adds a
height record from that synthetic foam. At 5 s the foam is back to 98% of its original height.
With a height speed limit of 0.25 mm/s it must have reached 95% between 4 and 4.4 s.

**How much melting heat survived cycling?** In [the synthetic cycling example](docs/implementation/PCM_RETENTION.md),
a coupon drops from 10 mg to 8 mg. Both scans give 10 J/g of the material left in the pan at unit gain,
but only 80% of the original melting heat remains. `fchem durability retention` compares both scans
on the original composite mass basis.

To [read the scans partway through heating](docs/implementation/PCM_RETENTION.md#how-much-of-the-signal-has-arrived-by-301-k),
add `--through-k 301`. By 301 K the cycled coupon has given 40 mJ of indicated heat, half its own
total and 40% of the original full signal. The temperature is the instrument setting.
To [estimate how much heat crosses a loaded surface](docs/implementation/SCAN_TOUCH.md), give
`fchem meso touch --instantaneous-scan` the power readings, current mass and layer properties.
This assumes the heating response is local and immediate.

**Can one foam meet its firmness and density limits?** The [synthetic compression readings](docs/delivery/FW-82/FIRMNESS.md)
give 20 N at 25% compression and 30 N at 40%. Each stress range overlaps its target. Meeting both requires
a density of at least 20.2 kg/m³, above the example ceiling of 20 kg/m³.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/firmness.py" "$D/foam-firmness.toml" \
  --stress-kpa 2.02 2.12 3.03 3.18 --max-density-kg-m3 20
```

**How long did the foam take to spring back?** In [this synthetic height series](docs/delivery/FW-82/RECOVERY.md),
a 20 mm coupon was compressed to 15 mm. The first reading at or above 95% of its initial height could
be the one at three or ten seconds. At three seconds the same height loss gives 4.5–5.5% of the original
thickness and 18–22% of the imposed compression. Which percentage the lab reports matters.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/recovery.py" "$D/foam-recovery.csv" --height-fraction 0.95 --max-set-percent 5
```

[Compare a dry coupon with a humid one](docs/delivery/FW-82/RECOVERY.md#can-dry-and-humid-coupons-agree-at-every-visit).
At each time the two readings could mean equal compression set. One initial thickness per coupon
must explain all the readings, and that leaves at least a 0.4743 percentage point gap somewhere.

**Which coating reading would settle the result?** In the synthetic J-B
[two-inspection example](docs/delivery/FW-82/INSPECTIONS.md), one coupon exceeds 20 J/m² when wet
and clears that limit after drying. The other lacks a dry reading. Recovering it settles the final
count. Add `--if B dry clear` to see what would remain open. The calculation assumes one force gain
between 1 and 2 across all traces. It covers those inspections only and gives no service life.

```sh
p=annex/fchem-durability/examples/inputs/tack-panel
python3 -IB docs/delivery/FW-82/inspections.py --gain 1 2 --files "$p/panel.exposure" "$p"/*.tack
```

**Can one coating meet both stiffness and loss limits?** In a [synthetic frequency sweep](docs/delivery/FW-82/DMA.md),
readings on either side of 1 rad/s leave two possibilities. Some spectra meet a storage ceiling of 5.6 MPa
and a loss floor of 4.4 MPa together, and others miss. The command below includes a third reading at 1 rad/s.
Now every compatible spectrum on the stated grid meets both limits. This calculation gives no tack or service
life estimate. The [soft-feel example](docs/delivery/FW-82/SOFT_FEEL.md) pairs the 1 Hz shear response with a
separately measured glass-transition step on the same material.

```sh
python3 -IB docs/delivery/FW-82/dma.py docs/delivery/FW-82/synthetic-dma.csv \
  --omega 1 --tau 0.1 1 10 --target 5600000 4400000
```

**Can I combine sweeps at different temperatures?** In the [three-temperature example](docs/delivery/FW-82/DMA.md#can-the-same-spectrum-describe-three-temperatures),
one of nine combinations of frequency shifts fits all three synthetic sweeps on the chosen relaxation grid.
At 313.0575 K and 2 rad/s, the storage modulus is 5.775 MPa and the loss modulus is 4.725 MPa.
Add [`--laws 0.001 5`](docs/delivery/FW-82/DMA.md#which-temperature-laws-still-fit) to see why the shifts
can fit a Williams–Landel–Ferry curve yet leave its coefficients poorly constrained.

**What is E′ at 1 Hz and 33 °C?** [Ask in laboratory units](docs/delivery/FW-82/DMA.md#a-reading-at-1-hz-and-33-c)
with `--at-hz 33 1`. The wide synthetic tension sweep gives about 9.78 MPa on its declared grid.
The narrower GF-01 sweeps support 0.2 Hz at this temperature and refuse 1 Hz.

**Can I use an export in Hz, °C and MPa?** The [rectangular specimen example](docs/delivery/FW-82/DMA.md#read-a-sweep-in-hz)
uses two synthetic shear readings. At 1 Hz they fix G′ at 3 MPa and G″ at 2 MPa in the passive model.
Grid frequencies name the peaks of the relaxing modes. The two limits on the command line use Pa.

```sh
python3 -IB docs/delivery/FW-82/dma.py docs/delivery/FW-82/instrument-shear.csv \
  --at-hz 33 1 --peaks-hz 0.1 1 10 --target 3000000 2000000 --unlisted-times
```

For a recipe with a declared cure, [compare the permanent shear from the network](docs/delivery/FW-82/DMA.md#which-dry-volume-would-agree-with-a-freshly-cured-recipe)
with the spring allowed by a sweep. The worked coating rules out the affine member even when relaxation times are free.

The M0 identity APIs now include explicit polymer microstructure, versioned equivalence with retained input
receipts, attributed normalizer migrations, stable formulation concepts, and competing specimen interpretations
that share their observations. These are the implemented BD-552.01–.06 slices; they preserve historical identities
and refuse unsupported property or evidence transport. See [identity revisions](docs/implementation/SR0.md#identity-revisions-and-microstructure-bd-552)
for the API boundaries and validation status.

The first executable slice covers exact compositions and conditional PU stoichiometry. It does not yet provide
the full simulation, claim-admission, runtime or journey system described below.

```bash
cargo test --locked --workspace --all-targets
cargo run --locked -p fchem-formula --example formula -- 'CuSO4·5H2O'
cargo run --locked -p fchem-formula --example formula -- --reaction -2 H2 -1 O2 2 H2O
cargo run --locked -p fchem-formula --example formula -- --balance C3H8 O2 --to CO2 H2O
cargo run --locked -p fchem-formulation --example pu -- \
  --polyol diol 70 108 116 --polyol triol 10 320 340 \
  --water 0.06 --nco 21.5 22.1 --index 105
cargo run --locked -p fchem-formulation --example recipe -- \
  crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml
```

The formula example emits canonical composition, verifies supplied reaction coefficients, or solves a uniquely
balanced reaction with `--balance REACTANTS --to PRODUCTS`. Coefficients are exact positive integer strings in
the submitted order. Solved ordinary reactions share the manual verifier's conservation certificate; balance mode
also preserves explicitly declared isotope labels and refuses ambiguous or incorrectly sided inputs.
The PU example emits exact dose bounds, units, input provenance and conversion receipts.
Each command returns one JSON line. Invalid formulas, unbalanced reactions and missing water accounting return
typed refusals with repair actions and exit 2; explicit zero water is a declared dry assumption. Both examples
provide `--help` as JSON and label successful arithmetic as unadmitted.
The `recipe` example compiles the existing strict `fchem.recipe.v1` files, or reads one from standard input with
`-`. Its report connects ingredient, formulation and candidate identities to exact commanded bases, ordered route
operations, nominal and full-range balances, achieved index and sourced conversion receipts. Cards must match their
ingredient and role; explicitly identified water must be ordinary H2O. Distinct OH and COOH contributions from one
ingredient are supported, while overlapping total active-H and individual-site declarations refuse. A nominal dose
never replaces the range of indices it can achieve. See the [recipe report](docs/implementation/SR0.md#compile-a-complete-recipe-file-bd-041)
for the schema and reference-batch conventions.

The [carbonyl isotope screen](docs/delivery/BD-554/isotope/README.md#screen-a-molecule)
uses those molecular identities to compare two ways to label a molecule with carbon-13.
Run `bun docs/delivery/BD-554/isotope/sites.ts 'CC(=O)COC=O'` with the built WASM for a graph-only
check. The optional research calculation uses RDKit and PySCF to estimate gas-phase spectral separation.
Neither a balanced formula nor a separated pair of peaks establishes a synthesis route.
See [SR0 implementation and verification](docs/implementation/SR0.md) for the API scope, the foam example,
source-pin fallback used in verification and the remaining admission boundaries. All example recipes are illustrative.

To check one batch against its command, supply the balance readings and the same calibration for every weighing.
This example uses synthetic records for the coating above.

```bash
cargo run --locked -p fchem-formulation --example recipe -- weighed \
  crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml \
  crates/fchem-formulation/tests/data/weighings/illustrative-2k-pu-a.toml \
  --check-command --check-co2 \
  --balance-point 1.01 -0.01 illustrative-selection \
  --feed-reading polyester_diol 70 --feed-reading triol 10 --feed-reading solvent 40 \
  --feed-reading catalyst 0.05 --feed-reading water 0.06 --feed-reading hdi_trimer 41.5 \
  --article-reading 125
```

Each corrected mass is the scale times the indicated grams plus the offset in grams. `--check-command`
asks whether one calibration can reproduce **all** programmed feed masses. For this synthetic batch,
`command_match` finds a possible weighing at scale 1 and offset 0 g. Changing only the water reading from
0.060 to 0.061 g leaves each programmed mass inside its own range, yet no common calibration works.
Subtracting the catalyst reading cancels the offset. The target difference is 10 mg and the indicated
difference is 11 mg, so the scale would have to be 10/11. The balance allows only 99/100 through 101/100.
On failure, `command_match.conflict` identifies the original constraints and their contradictory bounds.
The check can run alone. An incompatible result still exits successfully. Read `command_match.status`
to distinguish the outcomes.

Run `bun web/src/weigh-oracle.ts` to compare the packaged WebAssembly module with exact vertex
enumeration on 100,000 synthetic records. The default requires a certificate for each negative answer.
For a local comparison with an older module, `bun web/src/weigh-oracle.ts 100000 --allow-legacy`
reports the number of certificates separately. A preview can explain a contradiction from the
displayed readings. Packaging and the publication build require the engine's own evidence.

`--balance-point` selects a separate example inside the original support. Here the six feed
weighings total 163.1661 g. The finished article weighs 126.24 g, leaving 36.9261 g of unassigned loss.
`balance_point` gives exact fractions for this one selection. Its source labels the choice of readings.
Omit `--article-reading` for a feed-only record. Omit all options after the two files to see just the original
report. The reported ranges still cover the full input support. Different slots can reach their extremes at
different readings, so combining their upper endpoints can give fractions that sum to more than one.
These calculations establish neither a probability law nor a measured material property.

`normalization.groups` gives the share of the dispensed feed for each package and for the recipe's
nonvolatile ingredients. The example puts package A at 74.22% to 74.42% of the feed. At the selected
weighing, `balance_point.groups` gives 121.2611 g for A and 41.905 g for B. The solids group overlaps
both packages and describes the feed before processing. Adding it to the packages would double count material.

If the record includes `[pu]`, compare `pu.achieved_index` for the whole weighing range with
`balance_point.pu_index` for the selected readings. Even after fixing the weighing, the example still
allows an index of about 100.71 to 110.62 because the ingredient assays span ranges.

With both `[pu]` and `[article]`, use `--check-co2` to ask how much net loss the water reaction
alone cannot explain. In this synthetic coating, at least **34.687 g** remains unexplained across the
whole weighing range. At the selected point only 0.0506 g of water is available, so even allowing
all its CO₂ to escape leaves **36.802 g** of the 36.9261 g loss unaccounted for.

`co2_check.excess_loss_lower_g` is the minimum net loss minus the CO₂ ceiling at the same weighing,
floored at zero. The calculation ranges over one shared
calibration and the declared readings. The other fields in that object describe the same minimizing
weighing. `balance_point.co2_check` evaluates the selected readings instead. Both use the highest declared
residual moisture and NCO content. Under PU-CONV-1 each mole of water consumes two NCO equivalents.
The check gives water priority and allows unrestricted escape. Zero is inconclusive. A positive value
cannot identify the missing material. Check the balance records and measure the escaping species
before assigning the loss. The calculation leaves the article composition and recipe identity intact.

For a selected weighing, `co2_check.if_limiting_reagent_exhausted` asks a second question. If the
limiting reagent was fully consumed and no material entered after dispensing, how much generated
CO₂ had to stay in the article? Try the [synthetic foam balance](docs/examples/recipe_foam_balance.toml).

```bash
cargo run -j 1 --locked -p fchem-formulation --example recipe -- weighed \
  crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml \
  docs/examples/recipe_foam_balance.toml --check-co2 --balance-point 1 0 foam \
  --feed-reading polyol_a 70 --feed-reading polyol_b 30 --feed-reading water 1.8 \
  --feed-reading deoa 0.5 --feed-reading surfactant 1 --feed-reading catalysts 0.3 \
  --feed-reading mpcm 15 --feed-reading pmdi 46.4 --article-reading 163
```

The feed weighs 165 g. Allowing nonwater sites to compete for NCO gives an estimated
3.387–4.397 g of generated CO₂ under the full-consumption assumption. Change just
`--article-reading` to see how the final mass constrains the answer.

| Final reading | Net loss | Retained fraction if only CO₂ escaped | What the balance implies |
|---|---|---|---|
| 163 g | 2 g | 40.96–54.52% | At least 1.387 g of generated CO₂ would have to remain. |
| 161 g | 4 g | 0–9.03% | Complete escape is possible if exactly 4 g were generated. |
| 160 g | 5 g | `null` | Even complete escape leaves about 0.603 g unexplained. |

The weighing alone cannot establish conversion or identify the gas. A zero amount of generated
gas also has no defined retained fraction.

Add `--check-command` beside `--check-co2` to see why matching the **total** mass is insufficient.
The 165 g recipe calls for about 45.9153 g of `pmdi`. The 46.4 g reading allows 46.3526–46.4474 g
after calibration, so `command_match.status` is `incompatible`. The gas calculation uses the
dispensed masses and leaves the recipe unchanged.

To [save and replay a counted batch](docs/delivery/BD-554/counted/README.md#save-the-readings-and-repeat-the-calculation),
put `--save-sample NEW_FILE` before `--empirical`. Reuse the exact recipe and weighing files with
`--replay-sample FILE` to recalculate the report, including any finished article. You can add
checks on replay. The saved file holds the inputs, so the checks use the original readings.
Pipe the report into [a repeated-contact study](docs/delivery/BD-554/counted/README.md#how-much-rest-does-each-batch-need)
to see which batches need more rest and whether a finer numerical grid changes the answer.

Rust callers can save a weighed feed with `RealizedComposition::to_replay_bytes()` and restore it
with `feed.joint_support().replay(&bytes)`. Replay requires the same batch source, recipe, programmed
total, calibration and reading ranges. It recomputes fractions from the readings and preserves the
distinction between a labelled point and a counted sample. For a counted sample with a finished
article, save `finished.to_replay_bytes()` separately. Call `law.replay_article(&article, &bytes)`
on the restored feed law with those final bytes and the original article record. Changing the sample
order, counts, checkpoint or retention sources breaks the pairing. The replay validates the readings
against the supplied ranges. It cannot authenticate their source.

The staged network and mesoscale kernels also run through the independent
[annex workspace](annex/README.md). It connects current recipes to network statistics,
chemical and trapped-entanglement plateau members, foam thermal diagnostics, and
recipe-bound PCM recharge capacity. For example:

```bash
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-network --example j0_network
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-meso --example j0_foam_recharge -- --time 600
```

These are conditional `Estimated` calculations with explicit inputs and applicability
limits. The staged workspace preserves the M0 schedule gates and grants no scientific admission.

`j0_network` uses a synthetic isocyanate dosed to hit index 105. To use the **J-B-01 journey recipe**
with its commanded 41.53 g of trimer, run [the file-based network example](annex/fchem-rung-network/CONTRACT.md#the-j-b-01-coating-file).
Both `network` and `recipe_network_migration` accept `--select-nominals` to derive the slot counts from
labelled assays while retaining the full input ranges. The M0 journey still ends at stoichiometry.

The same strict recipe files now feed the staged `network`, `foam` and `foam_thermal` commands through
`--bound-pu --recipe FILE`. Ingredient identities, full card ranges, nominal-derived commands and the original
route/candidate travel together; chemistry is not re-entered as a second flag-built recipe. Ratio recipes require a
physical batch mass, and participating residual moisture and inactive slots need explicit declarations. The standalone
`foam` example runs gas, composition and optional DSC/PCM accounting without requiring bulk thermal properties.
See [recipe-file model inputs](docs/implementation/SR0.md#use-a-recipe-file-in-the-network-and-foam-models) for runnable
examples and the explicit whole-batch scope required by a recipe-file foaming route.

`recipe_foam_recharge` extends those user-supplied recipes through conserved PCM inventory and an ordered recharge
history. It accepts explicit population classes, sourced kinetics and thermal-reduction bounds, carries growing
cohorts across stages, and reports available next-melt capacity in J and J/g of final article. The complete recipe,
capsule identity, DSC reference and original mass basis remain attached. See the
[recipe recharge guide](docs/implementation/RECIPE_RECHARGE.md) for a runnable synthetic control and input contracts.

`coupled_recharge` advances an explicit capsule population with specimen temperature feedback from crystallization
and finite heat transfer to chronological bath stages. It retains slow classes and the original crystallization
exotherm, reports sensible/latent/boundary energy closure, and reproduces the plan's recalescence control. This
experimental common-temperature subset carries instantaneous or sourced finite linear growth, including growing
cohorts across bath changes. It requires sourced point inputs and keeps the existing
prescribed-history guards. See the [coupled recharge guide](docs/implementation/COUPLED_RECHARGE.md) for a complete run,
numerical controls and the limits of the model.

`finite_bath_recharge` adds a separately sourced, finite-capacity thermal receiver. Both temperatures evolve
with crystallization feedback and continue across contact stages; the receiver cannot silently reset to its
initial temperature. Separate specimen, receiver and joint energy ledgers retain even temperature changes too
small to appear in the absolute Kelvin output. See the
[finite-receiver recharge guide](docs/implementation/FINITE_BATH_RECHARGE.md) for the two-body heat-exchange
control, explicit inputs and supported domain.

`recipe_coupled_recharge` binds that thermal feedback to the actual recipe and conserved core inventory. It keeps
separate crystallization and melting DSC records, derives total exotherm and sensible capacity from an explicitly
selected physical realization, and reports available next-melt capacity after every bath stage. Original supports,
material identities and distinct class allocations remain attached. See the
[recipe coupled-recharge guide](docs/implementation/RECIPE_COUPLED_RECHARGE.md) for an editable, runnable control.

The same command also accepts a [finite thermal receiver](docs/implementation/RECIPE_FINITE_BATH_RECHARGE.md).
Recipe-derived and jointly weighed articles can cool against a receiver that warms, while retaining both DSC
records and each stage's next-melt capacity. Bound library checkpoints continue the same receiver and growing
population; counted article reports preserve independent receiver histories and a shared work allowance.

Use [`--thermal-point` with a foam reaction](docs/implementation/RECIPE_COUPLED_RECHARGE.md#carry-a-foam-reaction-into-recharge)
to derive escaped CO₂ and final article mass from the selected water reaction and gas retention. The report keeps
the reaction balance alongside the temperature history and next-melt capacity.
The [foam contact example](docs/delivery/BD-554/README.md#from-a-foam-reaction-to-the-next-contact)
uses that history to show how brief melting can occur even when the final temperature is below onset.

When gas loss, core loading and melting heat vary together, use
[`--segment-point` with a joint melting segment](docs/implementation/RECIPE_COUPLED_RECHARGE.md#select-a-point-on-a-joint-melting-segment).
One coordinate selects all three inputs for recharge and the next contact. The cooling calculation
still uses a separate crystallization measurement or assumption.

For a [counted sample of weighed articles](docs/implementation/RECIPE_COUPLED_RECHARGE.md#recharge-a-counted-sample-of-weighed-articles),
use `--empirical` in the coupled command. Each observation keeps its own feed and finished mass readings, calibration
and temperature history. The report averages J/g after dividing by each article's mass and retains the individual
reports. All observations share one solver work allowance.
The [next-contact example](docs/delivery/BD-554/README.md#can-a-finite-probe-melt-the-recovered-inventory)
uses that report directly. In the synthetic comparison a 2 mm probe melts all the recovered inventory
in a 50 g pad and only about 68% in a 75 g pad.
The [contact and backing examples](docs/delivery/BD-554/README.md#how-much-of-the-melting-window-does-contact-reach)
separate the pad surface temperature, the amount recharged, the energy actually stored and the heat
that passes through to the support.
[Search the recorded rest times](docs/delivery/BD-554/README.md#which-tested-rest-is-long-enough)
for the first stage meeting explicit targets on every pad, melting endpoint and requested grid.
The [blend search](docs/delivery/BD-554/README.md#does-the-blend-beat-the-controls-under-the-same-conditions)
compares each contact against a sensible control and every pure ingredient under the same conditions.
In one synthetic example, the blend with the best worst-case heat uptake loses to a pure ingredient
on reuse. A different blend beats every control at both tested temperatures under ideal mixing.
The [heat balance](docs/delivery/BD-554/README.md#where-did-the-extra-heat-go) shows that its
second-use advantage came from sensible storage. Adding a second crystal model reverses the result.
Use [the blend comparison](docs/delivery/BD-554/README.md#which-blends-trade-uptake-for-recovery)
to see the trade-offs for every command, or [test explicit uptake and recovery targets](docs/delivery/BD-554/README.md#can-the-same-blend-meet-both-targets)
on both grids.

For a closed binary mixture at one pressure, [estimate how much of each ingredient melts](docs/lab-notebook/thermal-memory/extension/ACTIVITY.md#inventory-with-uncertain-pure-phases)
and [calculate heat between baths](docs/lab-notebook/thermal-memory/extension/ACTIVITY.md#heat-between-two-baths).
Supply pure liquid and crystal energies, the charge composition and molar masses.
The optional [structure calculation](docs/delivery/BD-554/BATH.md#start-from-structures) supplies group counts and
molar mass ranges. The liquid model still needs interaction parameters. These Python examples assume
equilibrium. Use the device calculations to study contact time and cooling rates.

For a contact experiment, [choose the next paired temperature reading](docs/lab-notebook/cooling-rate/PROBES.md#what-should-we-measure-next)
from the histories that still match earlier observations. In a separate [measured panel comparison](docs/delivery/BD-554/README.md#could-a-constant-sensor-offset-explain-the-panel-history),
the only forecast to meet both error targets still had a temperature discrepancy that no constant
sensor offset could explain under the nominal storage assumptions.
The [measured-interface replay](docs/delivery/BD-554/README.md#what-changes-when-we-drive-the-insert-from-measured-temperatures)
tests the gypsum boards and phase-change insert separately. It shows why smaller core
temperature errors can coexist with larger heat-flow errors.

With `--weighed-article`, both recharge commands report the programmed slot masses, corrected feed mass,
net loss and remaining fraction under `composition`. If the weighing includes `[pu]`, compare the programmed
and achieved indices there. The coupled report also evaluates the index at the selected balance readings,
scale and offset while keeping the assay and moisture ranges. With `[article.latent.repeat]`, the report
shows the repeat-to-reference melting heat ratio for the core sample under its own rest protocol.
The model still predicts recharge from the supplied thermal history. The observed ratio does not rescale
that prediction or establish article performance.

In either recharge command, end the arguments with `--weighed-article RECIPE WEIGHING --check-command`
to include the same feed check under `composition.command_match`. A compatible witness can differ from
the coupled model's selected balance point. It never replaces that selection or changes the capacity calculation.
Add `--check-co2` after the two paths for the same loss check under `composition.co2_check`. Each
coupled selection also gets `composition.selected_co2_check`, including every row of a counted sample.

The staged `migration` example evaluates release from named mobile bins into a
perfect sink, with an early-time approximation or explicitly selected finite-slab
depletion model (`--model finite-slab`). It keeps chemical sol separate from additives, requires
sourced mutual diffusion over temperature/concentration/state, and propagates an
unknown bin split to constrained accumulation bounds. It reports per-bin mass
transfer, fixed-domain swelling error and source assumptions as JSON. See
[mobile-species migration](docs/implementation/SR0.md#mobile-species-migration)
for a runnable two-diffusivity control and the model's applicability limits.
`j0_network_migration` also runs the complete illustrative coating recipe through
PU compilation, the network model, explicit transport-bin assignments and the
sink calculation; `--time` and `--batch-scale` expose its time and physical scaling.
Finite-slab transport preserves remaining-mass tails and shared inventory constraints
through depletion. Detailed process declarations now carry core route/candidate
identities, including mixing setpoints, foam pressure, package feeds and split/merge
topology. They describe commanded actions; achieved state remains a separate claim.

`recipe_network_migration` exposes that complete chain for user-supplied recipe files or stdin. It preserves the
physical batch and network binding, requires a transport mapping for every precursor population, and accounts for
each excluded ingredient as mobile material or an explicitly immobile remainder. Both early-time and finite-slab
models retain the original uncertainty and shared sol constraint. See the
[recipe migration guide](docs/implementation/RECIPE_MIGRATION.md) for a complete synthetic coating run and the
explicit retained-batch, transport-domain and mass-accounting contracts.
An optional sourced random-scission declaration now carries damaged-network sol into the same migration path.
Original chemical conversion, surviving bond occupancy and the full precursor inventory stay separate and visible.

`recipe_film_migration` carries that same recipe-derived inventory into finite concentration profiles and explicit
receivers on both faces. It retains the original mass supports, scission and excluded-ingredient accounting while
requiring a selected realization, sourced diffusion/stability declarations and complete boundary conditions.
New external species may enter from charged receivers without replacing the recipe's initial inventory. See the
[recipe finite-film guide](docs/implementation/RECIPE_FILM_TRANSPORT.md) for a complete synthetic run and its
independent scission and finite-partition conservation controls.

`recipe_film_history` continues that result through washing, receiver replacement, drying and renewed exposures.
It preserves actual cell profiles, source supports and separate removed, retired and newly introduced material
ledgers. Explicit temperature and transport-phase changes retain the same physical state, and every advance shares
the initial numerical work allowance. The [recipe exposure-history guide](docs/implementation/RECIPE_FILM_HISTORY.md)
provides a complete cleaner/wipe/dry/re-exposure control.

The staged `film_migration` example now evolves finite-film concentration profiles
with explicit boundaries on both faces. It supports finite partition reservoirs,
back-transfer and externally supplied species entering an initially empty film.
Each run selects a sourced realization of the original inventory and transport
supports, preserves per-species mass, and reports numerical error estimates and
refusals. See the [finite-film contract and executable example](annex/fchem-rung-meso/CONTRACT.md#selected-finite-film-transport).
These conditional numerical scenarios remain Estimated and unadmitted.
`film_history` continues those profiles through ordered time segments and sourced
replacement of finite receivers, preserving removed material in per-face wipe
ledgers. Its JSON retains the original input report and every event receipt.
An explicit film-side evaporation coefficient and zero ambient concentration
also support finite surface resistance and cumulative vapour accounting through
`--evaporating`; the solver does not infer material volatility.
Histories can also switch exposure boundaries in explicit `--change-boundary`
blocks: detach a cleaner bath, attach a newly charged medium, seal a face or
begin evaporation while preserving the actual film profile. Retired receivers,
old sink/vapour collections and introduced charges remain separately accounted.
An explicit `--change-conditions` block instead keeps the same receivers and
their actual contents through imposed temperature and partition-coefficient
changes. Heating and cooling can redistribute material without retiring or
recreating it; the original constant-D temperature/concentration domain still
applies, and each excursion declares its fixed-geometry premise.
For phases requiring different diffusion properties, `--change-transport` supplies a new sourced mutual-D
support, explicit selection and positive Gamma declaration for every species. Actual film/receiver masses and
all transfer ledgers persist; the new cards must cover the full retained concentration envelope. See the
[transport-phase guide](docs/implementation/FILM_TRANSPORT_PHASES.md) for a runnable warm/immobile history.

The staged `fchem-durability` kernel adds reactive migrant histories: exact molar
hydrolysis/oxidation bookkeeping, network binding, six explicit mobile reservoirs,
one authoritative water inventory, and persistent extraction/damage records.
The `migrant_ledger` example accepts an inventory and ordered transitions from a
file or stdin and emits JSON-lines receipts with complete balances. Forward and
reverse laws and reaction extents are explicit inputs; no kinetics or scientific
admission is inferred. See the [runnable migrant-history guide](annex/fchem-durability/examples/README.md).
An optional explicit bond-population mapping also connects booked A–B bond loss
to the existing scission solver, reporting surviving connectivity, original-basis
sol/strand statistics and reverse-gel status throughout the history.
Authored `plateau` queries then estimate permanent affine and phantom shear on an explicitly declared damaged-state
dry reference, with measured method-keyed Tg, temperature/frequency applicability and optional separately mapped
retained mass. Each reference belongs to one physical-history checkpoint; stale cards refuse.

Compare either estimate with a [shear sweep on the same dry reference](docs/delivery/FW-82/DMA.md#how-much-permanent-shear-can-the-readings-support).
In the synthetic example, the joint readings leave at most 740,000 Pa for a permanent spring. This rules out
the affine estimate even though it lies below every storage reading.

`migrant_film` continues an accepted reaction checkpoint through passive finite-film transport in **moles**.
Remaining reactants, products and the same water inventory keep their molecular identities; every excluded
positive entry is explicitly retained. The command preserves the exact ledger beside its separate numerical
profile and element/isotope audit. It neither invents molecular-weight conversions nor feeds numerical endpoints
back into the exact ledger. See the [molar transport guide](docs/implementation/MOLAR_FILM.md) for the runnable
hydrolysis/extraction example and complete sourced input format.

### Inspect the literature packs

In a local website preview, open `/research/measurements/catalog/` from the measurement tools. Search by sample,
property or method. Open a row for its source table, select **Model estimates only** to see the flagged rows or
download all four papers’ attributed data as JSON. The published tables and the simulated experiments are separate.

Use Python 3.11+ and `b3sum` from the repository root. The offline reader checks the pinned FW-50 seals,
pack components, journey bindings and source rights before displaying rows. The first command lists specimen
labels and property keys. Add `--json` to any query for exact stored decimals, units, uncertainty, provenance
and attribution. An unstated uncertainty is `null`.

```bash
python3 -I docs/delivery/FW-50/inspect_anchors.py
python3 -I docs/delivery/FW-50/inspect_anchors.py --specimen PUF-PCM5.0 \
  --property latent_heat_melting_dsc --property specific_heat_capacity_sensible
python3 -I docs/delivery/FW-50/inspect_anchors.py --specimen SUPUR-1 --model-only
python3 -I -B docs/delivery/FW-50/foam_effusivity.py
python3 -I -B docs/delivery/FW-50/test_inspect_anchors.py
```

For PUF-PCM5.0 the DSC latent heat is 5,242 J/kg. The sensible heat capacity is 1,620 J/(kg·K).
The [disputed apparent heat capacity](docs/delivery/FW-50/ANOMALIES.md) stays excluded.
For SUPUR-1, affine elasticity at 10 Hz gives 3,900 mol/m³ and the swelling model gives 2,200 mol/m³.
Both are model-dependent estimates with unstated uncertainty. Matching a specimen label establishes no
independence between methods.

Of 344 rows, 209 lack stated uncertainty. The reader flags the 28 rows marked as model-dependent by the
[extraction rules](docs/delivery/FW-50/stage_ccby_packs.py). Other rows can include derived observables.
The [original emitter](crates/fchem-packs/tests/fw50_emit_ccby_packs.rs) uses a single `lab-acquisition`
label per paper with the publication XML digest. The packs establish neither raw acquisition nor independent
event identity. This inspection grants no scientific authority and leaves the real J-A-01 matrix unresolved.

**Can the printed precision change the result?** For the P1 and PW1 foams, yes. The
[single-material thermal example](annex/fchem-rung-meso/CONTRACT.md#single-material-properties) computes
effusivity and diffusivity directly from bulk properties. The offline calculation above prints three example
commands, including a PW1 input that reverses the nominal order while reproducing all four published values
after rounding. It keeps the measurement uncertainties unstated.

## What "implemented" means here

The [guide to calculation guarantees](docs/rigor/STATEMENTS.md) explains what each interval, balance and
weighing verdict establishes. It includes the input assumptions, a nearby false inference and the tests
that distinguish the two. The [trust model](docs/rigor/TRUST_MODEL.md) names checks that reuse the
producer's code or data. Run `python3 -I planning/tools/check_trust_model.py` to check both guides against
the claim registry, pinned tables, dependency locks and Rust declarations. This does not run the Rust tests.

A capability is *implemented* only when all seven items of plan §0.2 hold:

1. code in the crate the crate map assigns;
2. a `CONTRACT.md` with every section §44 fixes;
3. tests against pinned oracles that are never regenerated from the candidate;
4. every gate its claim rows obligate, live in both directions on the current commit;
5. a green row in `fchem-claims.json` under `check-chem-claims`;
6. a journey receipt no older than 14 days that yields a quantity that was not an input;
7. docs: the `fchem --json` schema, stable exit and refusal codes, a Claim Passport rendering and an executed
   `robot-docs` example.

Anything less is *partial*. Of the 18 claims-registry rows, 6 are `green`: the
[gate receipts](docs/delivery/BD-063/receipts) supported those six rows at `30adb700`. The other 12 are not implemented and
stay `ungated`. The registry records that result. To apply it to another revision, run `check-chem-claims` there.
A change to a dependency can invalidate the evidence even when the test names stay the same.
Determine each capability's status from the seven conditions above, regardless of how much work it took.

"Implemented" says nothing about physical authority. An implemented capability may still emit only `Estimated` claims,
and usually will. At M0, before `fchem-cli` joins the root workspace (M1), item 7 is met by the `xtask journey`
[receipt schema](crates/fchem-vv/src/journey/receipt.rs) and an executed example. The
[BD-064.08 fixture](xtask/tests/journey_e2e.rs) produced this [J-Z-01 receipt](docs/delivery/BD-064/J-Z-01.json).
It shows one evaluated stage, one typed refusal and one absent stage. The run recorded no Git revision, so the
receipt illustrates the schema without attesting to the current build. The [BD-064 record](docs/delivery/BD-064/log.jsonl)
lists the original test log digests. For a coating example,
compare the [J-B-02 receipt](ledger/journeys/J-B-02/98282b2222fb843c35153e9415f1485bde2000824b2649b8ef1f3bfb06e28d89.30adb7000d44.json)
with its [run log](ledger/journeys/J-B-02/98282b2222fb843c35153e9415f1485bde2000824b2649b8ef1f3bfb06e28d89.30adb7000d44.jsonl).
FrankenChemistry makes no regulatory, toxicological, REACH/RoHS or
safety-certification claim (NONGOAL-02, §4.2). Maturity words follow FrankenSim's L1–L5 names verbatim.

## TL;DR

**The problem.** Every hard sub-problem in virtual chemistry has good tools. The habit that joins them is the
problem: a value leaves one tool and enters the next as a bare number, and what kind of number it was (computed or
measured, by which method, in which state, inside which domain) is lost (§1.1). The plan documents what that costs,
much of it on FrankenSim's own corpus. In FrankenSim's seed corpus 97.2% of uncertainty rows are `unstated`, and no
polymer, foam, elastomer or coating pack has a stated uncertainty row (E013, C025). Glass-transition values from
different methods share one property key, although loss-peak and tan δ Tg run "much higher" than the others for the
same material (C122). E′ at 1 Hz and 32 °C lies 7.5–8.2 decades beyond the 1–5 ns one MD run affords
(C107). With two competing degradation channels, a single-Arrhenius fit extrapolated to 25 °C overstates life 50–332×,
and the curvature test meant to catch it has power 0.053–0.068 (C141, C142). In a typical flexible-foam recipe, water
supplies about 77% of the active-hydrogen equivalents, so a recipe that forgets it under-doses isocyanate about
fourfold (DERIVATION, IW-05).

**The answer.** FrankenChemistry composes one identity layer, one claim authority and one protocol-run gym over
FrankenSim's evidence types and continuum laws, with refusal as a first-class output (§1). A candidate is a recipe
plus the route that makes it. The system predicts the achieved state from the route, runs the lab's standard tests on
it virtually, and returns numbers that say exactly what they are, or a refusal that names the cheapest test or experiment
set that would settle the question, with its lab sheet written, or says that no available observable can (EP-21). When the lab result returns, it is scored against the prediction
sealed before it existed, and FrankenSim's database gains a measured, licence-clean card (§1.3).

| | `franken_chemistry` (target state) |
|---|---|
| Identity | Content-addressed and state-qualified: elements with atomic-weight intervals, formulas as exact `ElementalMatrix` rows, molecular graphs with canonical BLAKE3 identity, polymers in BigSMILES with molecular-weight distribution and basis, formulations as exact rational simplexes in formulator units, routes, specimens and ordered exposure histories. Wet-then-hot and hot-then-wet never share a state-dependent claim (§0.4 item 13; §13; §30). |
| Claims | Every number that crosses a crate boundary has an origin (`Computed`, `Calibrated`, `Measured`), a form (`Prior`, `Ordinal`, `AnchoredContrast`, `Absolute`, `MechanismDiscrimination`, `NoUsefulBound`) and operation-scoped grants. No naked number crosses a crate boundary (GOAL-01; §6). |
| Authority | `Verified` only for model-free enclosures. Every model output is `Estimated`. `Validated(regime)` is minted only by `fchem-admit`, deny-all until a receipt store, an independent acquisition commitment and anchored measurements exist (§7; ADR-004 as amended). |
| Refusals | 229 canonical `FCHEM-<AREA>-<CODE>` codes (R7; see §29.6), each with ranked repairs. A refusal names the measurement or experiment set that would decide the question, or returns an irreducible-ambiguity result (§29.6; §0.4 item 4). |
| Comparators | R∅ and NULL-0, NULL-1, NULL-2 and NULL-R beside every scored claim. A claim that does not beat its strongest null is printed as not beating it (§25.5). |
| Gym | The atom is a protocol run on an identified specimen with a history. Its record has the shape of a lab record and a different type. Seven closed kernels, tri-state verdicts, a foil audit before every campaign, sealed predictions (§22–§28). |
| Process | `fchem-process` (SRP) predicts conversion, exotherm, gas, density, cell population and capsule exposure from an executable route, with a conserved ledger. Achieved state is predicted, measured or labelled hypothetical, never set (§20A; §31.3). |
| Durability | Forecasts, comparisons, mechanism discrimination and refusals on the DUR0–DUR4 ladder. Never a service life (FrankenSim MR47; §9). |
| Data | FrankenSim's matdb extended with measured, uncertainty-bearing cards behind a four-tier licence firewall. Computed values never enter the measured corpus (§32, §33; NL-01, NL-05). |
| Physics | FrankenSim's continuum laws (Prony/WLF, `PcmComposite`, enthalpy conduction) run in a separate worker process behind the `FCHEMWK` wire. The main graph links only FrankenSim's asupersync-free leaf, by exact git rev (§41–§43). |
| Runtime | `fchem-runtime` is the only constructor of `asupersync::Cx`. RULE 1.1 caps every run at 16 GiB, 8 cores and 3,600 s, builds and tests included, with retries charged cumulatively (§42, §46). |
| Agents | `fchem` (JSON-lines robot CLI), `fchemd` (job daemon, single ledger writer) and `fchem-mcp` with the same verb schema. A Claim Passport on every number, mandatory dry runs, idempotency keys and `next_actions` (§29). |
| Safety | Pure Rust. `#![forbid(unsafe_code)]` at every first-party crate root. No FFI, PyO3 bridge or runtime subprocess to external chemistry codes; external tools are offline oracles only (§47; NONGOAL-04). |

**What the integration should improve.** AiiDA records workflow provenance, OpenFF Evaluator represents
physical properties and HELAO connects experiments with analysis. The [prior work comparison](docs/lab-notebook/NOVELTY_LOG.md)
explains how these relate to the plan (§1.2 and Appendix I). FrankenChemistry aims to connect recipe, route
and specimen history with sealed predictions, explicit permissions and refusals that name the next measurement.
BET-180 compares decisions from the integrated system with decisions from the same parts used separately at
equal budgets. BET-42 and BET-49 test individual families. A better decision would support usefulness.
Historical priority requires separate evidence.

---

## Quick example

> Target state. None of these commands exists yet. Sessions are abbreviated as in §29.5, with hashes elided and
> numbers synthetic; where the plan marks field names as illustrative, so does this section.

The first public journeys run end to end from one command each (§38.8, §39.11), and a receipt replays
bit-identically on the same ISA (§37.3):

```bash
fchem journey run J0-touch --json      # J-A-01: PCM coupon, initial touch and sustained absorption
fchem journey run J0-network --json    # J-B-01: diol + triol + diisocyanate network coupon
fchem replay <receipt>
```

Excerpt of `J0-touch`'s JSON-lines output once worker admission (G-WK-01) has passed (§38.8):

```
{"stage":"recipe","outcome":"Evaluated","w_pcm":"3/10","basis":"mass","colour":"Verified"}
{"stage":"recharge","outcome":"Refused","code":"FCHEM-PROT-SUPERCOOL-UNMODELLED","decides":"PROT-DSC-02 slow-rate cooling"}
{"stage":"verdict","TASK-J-A-01-01":"Indeterminate","TASK-J-A-01-02":"Indeterminate","flipping":["OPEN-OWN-11"]}
```

The recipe is exact, so it is `Verified`. Recharge is refused because FrankenSim's equilibrium `PcmComposite` cannot
represent supercooling, and the refusal names the measurement that would decide it. Both verdicts stay
`Indeterminate` because the owner has not set thresholds (OPEN-OWN-11). Before G-WK-01, and for as long as KILL-WK-03
holds, the worker stage itself returns `Refused(FCHEM-WK-NOT-ADMITTED)` and the journey stays green: a typed refusal
is an allowed outcome, a stub is not (§37.1, §38.8).

The same system seen by an agent through the robot verbs (§29.5):

```text
# J-A touch run (CLI)
→ {"verb":"study.estimate","study":"@touch-pcm-01.json"}
← {"schema":"fchem.estimate/1","ok":true,"p50":{"wall_s":40},"p90":{"wall_s":95},"envelope_ok":true}
→ {"verb":"study.run","study":"@touch-pcm-01.json","idempotency_key":"k:6f2e…"}
← {"schema":"fchem.job/1","ok":true,"job":"j:0193","state":"queued"}
← {"schema":"fchem.verdict/1","task":"TASK-J-A-01-02","atom":"cool","verdict":"Indeterminate",
   "bounds":{"lo":"2.1kJ/m2","hi":"2.9kJ/m2"},"flipping":["ThresholdUnset{q-min}"],"passport":"p:…",
   "null":{"NULL-0":"no-prediction","NULL-1":"0.9kJ/m2","NULL-2":"0.8kJ/m2"},
   "next_actions":["owner ruling: set q-min (new TaskId)","lab.sheet PROT-TOUCH-02"]}
# J-B no-tack, virtual records only
→ {"verb":"eval.verdict","task":"TASK-J-B-02-01","candidate":"fchem:candidate:9a3c…"}
← {"schema":"fchem.refusal/1","ok":false,"code":"FCHEM-PROT-NO-ADHESION-LAW","atom":"no-tack",
   "verdict":"Indeterminate","covariate":{"view":"Rank screen, unvalidated","storage_modulus_1Hz_32C":"0.41MPa"},
   "next_actions":["lab.sheet PROT-TACK-01 --after sebum-route-1","eval.census --task TASK-J-B-02-01"]}
# An MCP client tries an owner verb
→ {"verb":"campaign.open","task":"TASK-J-B-02-01","alpha":"0.05"}
← {"schema":"fchem.refusal/1","ok":false,"code":"FCHEM-GYM-CAPABILITY","need":"qual:admin",
   "have":["run:virtual","seal","lab:sheet"],"next_actions":["ask the owner to open the campaign from the owner CLI"]}
```

`study.run` without a prior `study.estimate` is refused, the null arms print beside the verdict, and an owner verb over
MCP is refused with the capability it needs. Every number carries a Claim Passport (§29.4):

```json
{"schema":"fchem.passport.v1","value":{"q":"31.2","unit":"degC"},"authority":{"admitted":null,"declared":"Estimated"},
 "form":"Absolute","permission":"Rank","domain":"inside","determinism":"C1","provenance":"b3:5e1c…",
 "blockers":["ThresholdUnset{t-max}","NoCalibrationRecord{SR2-composite-k}"],
 "promote":[{"step":"owner sets t-max","cost":{"lab_tests":0}},{"step":"lab.sheet PROT-TOUCH-01","cost":{"lab_tests":3}}]}
```

And the owner's own phrase, "Formulation F will not get sticky after years of hand use", as a query (§39.8):

```
→ Refused  FCHEM-DUR-SERVICE-LIFE   MR47 (E007): no claim maps chamber or model time to field time.
  What can be said now:
    DUR0   polyol family = ester → hydrolysis chain in scope (C064, C092)
    Rank   w_sol(F) against w_sol(G), same family (rung-network; Prior until KILL-RUNG-01 passes)
    Rank   G′(1 Hz, 34 °C) against the 0.1 MPa shear line — "Rank screen, unvalidated" (D-006)
  Measurement plan (cheapest first; C091):
    1  dry-and-retest reversibility, with a dry-control arm            PROT-AGE-05 + PROT-DMA-01
    2  humidity-only / migrant-only / light-only factorial              PROT-AGE-01, PROT-AGE-03, PROT-AGE-06
       (light arm with its dark control at matched specimen T and RH)
    3  surface state before and after a cleaner-wipe program            PROT-SURF-01, PROT-AGE-07
    4  extraction, with GPC/IR of the extract                           PROT-SOL-01
    5  DMA near 1 Hz at 32–37 °C                                        PROT-DMA-01
    6  probe tack with every mandatory axis, before and after each arm  PROT-TACK-01
  Owner inputs missing: thresholds (OPEN-OWN-11), duty, polyol class (OPEN-OWN-10)
```

At M0 the same `data/journeys/` files run through a bootstrap runner, `xtask journey`, which writes the same receipt
schema. The `fchem` command that [Try it](#try-it) builds is a staged copy in `annex/`. It joins the root workspace at
M1, and `fchem journey run <id> --json` then replaces the bootstrap runner (§37.3).

---

## The two flagships

The owner named two targets (E002). The plan treats them as data, not crates: no crate, module, type or feature flag
is named after a flagship (INV-SUB-05, INV-WEDGE-01), and a third flagship is a new `data/journeys/` directory with
zero new crates (NS-09). The two journeys are not symmetric, and the plan says so up front (Part VI).

### J-A: a cooling viscoelastic foam (§38)

A viscoelastic polyurethane foam loaded with a phase-change material (PCM). Its thermal core lives inside existing
FrankenSim owners: `PcmComposite` calorics, fs-thermal enthalpy conduction and the effusivity partition (C078, C079).
It can reach benchmark-scored estimates, but only if rights-cleared PCM-composite benchmarks exist (DR-X2-17).

"Cooling" names at least two observables with different physics (C095), so every J-A run reports three separately
labelled scores, none called "cooling" (the OPEN-OWN-05 default; §38.1):

| Score | Observable | Protocol |
|---|---|---|
| `initial_touch` | Contact temperature and heat flux over the first seconds, at declared initial temperatures and contact condition | PROT-TOUCH-01 |
| `sustained_absorption` | Heat absorbed per contact area over a declared duty; time to latent exhaustion | PROT-TOUCH-02 |
| `recharge` | Crystallization onset against the return ambient; recovered capacity after a rest | PROT-DSC-02 |

What the plan already knows: a Fermi estimate puts the instantaneous touch benefit of 30 wt% PCM under 1 K, while
sustained absorption is conduction-limited (HYPOTHESIS, [U] inputs; §38.1). `PcmComposite` can represent capacity
exhaustion but not capsule loss, leakage or supercooling (§38.2). The physical part of compression set is modelled by
Prony recovery at small strain; the chemical part is refused (`FCHEM-DUR-CHEMICAL-SET`; §38.4, §38.7). And a naive
cool-touch requirement is passed by an aluminium block and failed by every foam, so "cool" has to be heat absorbed
over a dwell plus a compliance atom (GF-08; §28.1).

### J-B: a soft-touch coating that does not turn sticky (§39)

A 2K-PU soft-touch coating for a handheld device. The design tension is built in: soft feel needs low Tg and low
crosslink density, chemical resistance needs the opposite (E087; §39.1). A tack model must carry water, network state
and a migrant-species inventory as separate state variables, or it cannot tell degradation from plasticization
(C067; §39.2). Upstream supplies only the readout end; hydrolysis kinetics, network-to-modulus, Tg under water and
migrant, and uptake are all absent (C073, C075).

So J-B's honest products are durability forecast objects, within-family comparisons, mechanism discrimination from
measured markers, and typed refusals with measurement plans (§39.8). The acceptance endpoint is measured probe tack;
the storage modulus G′ is a screen and covariate, never acceptance (D-006). If BET-08 and BET-10 both fail and the
kinetics-owner gap (UA-07) stays open, J-B's final product is a measurement plan plus typed refusals that name their
deciding measurements, which the plan calls the honest output, not a system failure (§39.12).

### The journey register (§37.4)

| Journey (alias) | Path | Earliest run |
|---|---|---|
| J-A-01 (`J0-touch`) | PCM card + matrix card → exact recipe → latent budget → worker `PcmComposite` on fs-thermal → PROT-TOUCH-01 and -02, scored separately | Identity and recipe stages month 1; worker stage from M1, refused until worker admission |
| J-B-01 (`J0-network`) | Diol + triol + diisocyanate at a stated index → exact equivalents → gel point, sol fraction, affine/phantom plateau bracket, Rank-only beside R∅ | Stoichiometry at M0; network stages at M1 |
| J-B-02 (coating refusal) | "Won't turn sticky over time" → requirement → typed MR47 refusal + measurement plan | From the first claim crate; the refusal is the expected outcome |
| J-A-03 process stage (`J0-rise`) | Recipe + route → SRP adiabatic-core and gas balances → as-made state → foam body; an excised-foam DSC prediction sealed | M2 |

Later stages cover PCM recharge, the foam body, compression set, cycling retention, coating DMA, the coating screen,
coating exposure and tack transfer (J-A-02 to J-A-05, J-B-03 to J-B-06; §37.4).

---

## Core concepts

### Claims have three axes, and authority is a fourth thing (§6)

| Axis | Values | Question it answers |
|---|---|---|
| Origin | `Computed`, `Calibrated`, `Measured`; immutable | Where did the number come from? |
| Form | `Prior`, `Ordinal`, `AnchoredContrast`, `Absolute`, `MechanismDiscrimination`, `NoUsefulBound` | Is it a value, an ordering, a difference from a measured anchor, a preference between mechanisms, or nothing useful? |
| Permission | Operation-scoped grants: `PriorUse`, `RankGrant`, `ContrastGrant`, `ThresholdGrant`, each with its own scope and `PredictiveGuarantee` | What decision may use it? |

Grants are not ranks on a ladder: an ordering, a contrast and a threshold decision are separate inferences, each tied
to the selection policies it covers (§6.4; ADR-070). The commonest laundering in computational chemistry reads a
well-fitted computed absolute value as a measurement; separate axes make that a type error (§6.1). Colour stays
FrankenSim's: `Verified`, `Validated(regime, dataset)` and `Estimated` are used unchanged, and only the opaque
`AdmittedColor`, reached through one claim-bound handle, carries authority (§6; §7.3).

Evidence rungs label what a claim has earned (§6.5):

| Rung | Meaning | Printed as |
|---|---|---|
| ER-N | No claim: NoClaim numerics, out of domain, an unstated load-bearing input, or a refusal | "no claim" plus the code |
| ER-E0 | `Estimated`, unscored | Estimated |
| ER-E1 | `Estimated`, scored on a preregistered blind set | "Estimated, benchmark-scored on `<set>`" |
| ER-V | `Validated(regime, dataset)` through `fchem-admit` | "Validated in `<regime>` on `<dataset>`" |

### The evidence contract (§6.0)

The plan splits "what does this number mean" into separate contracts, so that no single field silently does several
jobs: record and specimen identity, the mathematical object computed, the physical observation behind it, the
empirical behaviour demonstrated, the decision it may serve, the uncertainty it shares, how it replays, and how its
evidence may be shared. Six normative rules follow:

1. **Compositional use (NL-07).** Without independent endpoint evidence, a derived claim inherits only the uses its
   load-bearing inputs justify. No composition manufactures an observation or a validation.
2. **Endpoint use (NL-70).** A frozen complete pipeline may earn its own grant for one declared endpoint, population
   and selection policy. It upgrades no component and proves no mechanism.
3. **Selection scope (NL-71).** A population score does not authorize an optimizer-selected point.
4. **Future methods (INV-CLM-71).** Today's permission ceilings are policy v1. No method family is excluded by name,
   and nothing promotes itself.
5. **Measurement origin.** Computation does not erase the physical origin of raw measurements; a fitted law stays a
   calibrated model, and its predictions are never relabelled observations.
6. **Campaign stopping.** A decision campaign may stop with unresolved cells when more evidence has too little value;
   every refusal returns a truthful evidence-action plan or says no identifying action is known.

### Refusal is an output (§29.6)

Where no verifiable model exists (tack beyond a screen, chemical compression set, years of life), the answer is a
typed refusal that names the deciding measurement or experiment set, or an irreducible-ambiguity result (§0.4 item 4). Examples: `FCHEM-DUR-SERVICE-LIFE` for any "lasts N
years" request; `FCHEM-PROT-TTS-INVALID` for time-temperature superposition on thermorheologically complex data;
`FCHEM-RUNG-OUT-OF-DOMAIN` for a candidate with groups absent from the calibration set; `FCHEM-GYM-ACHIEVED-STATE-EDIT`
for an agent that tries to set crosslink density or conversion directly. As of the R7 plan the catalogue holds 229
canonical codes (up from 218 in R5, with 6 named and 32 numeric aliases), and `robot-docs` is generated from it (§29.6).

### Nulls and foils keep the gym honest (§25.5, §28)

Every scored claim reports its strongest null arm beside it, computed through the same protocol, requirement and
budget pipeline:

| Arm | Definition |
|---|---|
| NULL-0 lookup | Nearest admitted card by material class (B2's per-slot R∅) |
| NULL-1 additive | Rule of mixtures for k, ρ, c_p with no latent plateau; Fox-only Tg |
| NULL-2 frozen scalar | Room-temperature c_p and k, static modulus |
| NULL-R rule of thumb | A sourced pack of formulator rules; it selects the undecidable within-class pairs on which chemistry must beat the predictive baseline |

Before any campaign, `task.audit` scores a fixed foil library with the task's own protocols: an aluminium block, a
glassy hard coat, a liquid PCM slab, a PSA-like gel, an ideal zero-sol network, a water bag, a near-perfect insulator,
an all-`Unstated` card and a relaxed family member of the current best. A foil that satisfies a task exposes a
specification loophole, and the task gets a new clause under a new `TaskId` (§28.1; IW-04).

### The protocol run is the atom (§22)

A protocol run is one execution of a `ProtocolCard` (a virtual standard test) on one `SpecimenRef`, starting from one
state checkpoint reached through one ordered exposure history. A virtual record and a measured record share one shape
and differ in type, so one extraction rule, one requirement and one scorecard read both, and passing a simulated trace
where a real `ObservationRef` is required is a compile error (§22.2; NL-05). The plan rejected an RL environment step
as the unit of work, because formulation choices carry no physical state between them (§22.1). Seven kernels are
closed and ratcheted: `oscillatory_sweep`, `thermal_scan`, `contact_transient`, `isothermal_hold`, `load_unload`,
`mass_tracking`, `diffusion_cell` (§23.2; INV-SUB-06).

Verdicts are tri-state: `Satisfied`, `Violated` or `Indeterminate`, with a scale-normalised margin and the flipping
unknowns (§22.3). Predictions are sealed before their measurements, and the only route to `Validated` is physical
confirmation through `fchem-admit`, which is deny-all today: fs-vvreg's preregistration hashes are caller-supplied
bindings, not proof that a prediction predates its measurement, and no authenticated registered-before witness was
found (§27.3; C145).

### Identity: state-qualified, method-keyed, recipe-native (§8, §30, §31)

A property key names its method: `Tg_DSC_mid` is not a DMA Tg (§0.4 item 13; §8; GOAL-03). Recipes are typed in
formulator units (OH number, NCO %, equivalent weight, index with water, pphp, solids, mix ratio, PCM loading), with
exact conversion receipts, one exact rational simplex per basis and datasheet ranges as intervals (§31). The design
alphabet is a catalogue of real grades. Achieved state (ν_e, w_sol, M_c, conversion, cell size, Tg) is an output or a
constraint, never an action, because editing it lets an agent choose unrealizable states (§31.3).

### Process route to achieved state (§20A)

SRP closes the gap between what an optimizer may change (water, catalyst, surfactant, capsule loading, mould, venting,
cure history) and the states it may not set. `ProcessModel` runs cure, energy, gas, rheology and vitrification
balances on a measured cure trajectory, emits conversion per group, exotherm, density, cell-size moments and the
capsules' peak-temperature exposure, and closes a mass, element, CO₂, solvent and energy ledger (§20A.1–§20A.2). A
`HypotheticalState` ("if the foam had ρ* = x") and a `ProcessPrediction` ("this recipe, made by this route, gives ρ*
in [a, b]") are different types; presenting one as the other is refused (`FCHEM-GYM-HYPOTHETICAL-AS-ROUTE`). Route
predictions stay `Estimated`, SeedPrior, until G-RUNG-40 scores a held-out route set (§1.6).

### Durability without lifetimes (§9)

| Rung | What it permits |
|---|---|
| DUR0 | Structure, hypothesis or computed screen: a mechanism hypothesis with a suggested marker or test |
| DUR1 | Measured initial or aged state at test conditions |
| DUR2 | Exposure-bounded comparison under controlled exposure recipes |
| DUR3 | Mechanism-specific acceleration in a calibrated, anchored domain, with detector power reported |
| DUR4 | Bounded service-duty reliability on at least 59 units ascertained through the full horizon (zero failures in 59 give a one-sided 95% upper bound of 0.049508) |

No rung emits a service life (NONGOAL-01), and nothing is extrapolated below the lowest tested temperature (§4.3 item
6; `FCHEM-DUR-BELOW-TESTED-T`).

---

## The bets

Every bet is a HYPOTHESIS with a falsifier and a date. An unmeasured kill criterion counts as killed (E036). As of the
R7 plan there are 46 bets and 82 kill criteria (up from 35 bets and 72 kill criteria in R5; §2; §51). These carry the thesis:

| Bet | Statement | Falsifier | Tested | If it fails |
|---|---|---|---|---|
| **BET-01** Middle-out has value | Network and mesoscale outputs beat R∅ and NULL-R on a decision-relevant ordering of crosslinked-PU formulations | A powered paired test shows no edge, or no eligible design exists by month 6 | Month 9 | KILL-RUNG-01: the rungs stay Prior/Rank tooling with no value claim |
| **BET-02** The worker airlock is affordable | Batched worker calls meet the journey budget across cold and warm start, cancellation and replay | Round trips break the budget, or the worker fails its probe | M1 | KILL-WK-03: every continuum-backed claim refuses `FCHEM-WK-NOT-ADMITTED` |
| **BET-05** Flagship data exist | One rights-cleared crosslinked-PU series and six PCM-composite DOIs with DSC and contact data exist | Both searches return zero by month 2 and the owner declines OPEN-OWN-06 | Months 2–3 | The D-003 branch: no physics crate beyond the month-6 row; network outputs stay Prior |
| **BET-07** A cheap learner competes with group contribution | Homopolymer Tg QSPR against group contribution against R∅ on a scaffold-grouped blind split | QSPR does not beat GC, or GC does not beat R∅ | Months 2–6 | Drop QSPR, or restrict GC to Rank-only |
| **BET-08** Chemistry beats the rule of thumb | Rule-undecidable within-class coating pairs exist and the screen beats the predictive baseline on them | Zero undecidable pairs, or no powered edge | M2 | J-B becomes a measurement plan plus typed refusals |
| **BET-10** G′ transfers to tack | G′ near 1 Hz at skin temperature orders probe tack on oil-exposed films | A powered paired DMA plus probe-tack test shows no ordering | By the M4 exit at the latest | G′ stays a covariate; the Rank screen view is withdrawn |
| **BET-12** Authority cannot leak | No positive colour without a receipt-backed admission bound to its claim | Any raw `Color::Validated` or `Verified` built outside `fchem-admit` | Every merge | Sev-0: withdraw affected rows, audit every consumer |
| **BET-14** The bottom-up bet | At least one SR3 or SRM slot passes per-slot admission against its cheaper null | No slot passes by the end of M4, or none ran inside its envelope | Month 24 | The molecular lanes stay campaign lanes; nothing is relabelled |
| **BET-15** The gym-integrity bet | The foil audit and null arms catch every planted specification loophole in the M1 hostile set | Any planted loophole scores a pass undetected | End of M1 | KILL-WEDGE-08: freeze optimisation and inverse-design release |
| **BET-40** Process routes predict achieved state | SRP beats a formulation-only baseline on held-out routes and formulations | No powered per-observable edge on ≥ 5 route clusters, or no eligible data | Month 12 | KILL-RUNG-40 per observable: that slot stays SeedPrior |
| **BET-42** Coupled inference decides better | One typed graph over recipe, route, state, laws and observations picks better designs and tests than per-property models at equal data and compute | G-GYM-43 shows no decision-quality gain | M4 | The graph stays a provenance view |
| **BET-49** The first coupled decision is real | For one family with actual evidence, a measured design improvement or a measured cut in the assays needed for the right decision | G-GYM-40 fails, or no eligible family exists | M4 exit | The M4 report states the engineering milestone only |

---

## How it works

```
┌──────────────────────────────────────────────────────────────────────────────┐
│ HOOD       fchem (JSON-lines robot CLI) · fchemd (job daemon, sole ledger    │
│            writer) · fchem-mcp (own workspace) · one verb registry ·         │
│            Claim Passport · typed refusals with next_actions                 │
└──────────────────────────────────────────────────────────────────────────────┘
                                       ▼
┌──────────────────────────────────────────────────────────────────────────────┐
│ BENCH      protocol cards over 7 kernels · tasks and tri-state verdicts ·    │
│            NULL-0/1/2/R · foil audit · lanes and prediction seals ·          │
│            gap ladder, then gated VOI · Study IR · receipt ledger            │
└──────────────────────────────────────────────────────────────────────────────┘
            ▼                            ▼                            ▼
┌────────────────────────┐ ┌────────────────────────────┐ ┌────────────────────┐
│ ASSAYER                │ │ LADDER                     │ │ PATINA             │
│ fchem-claim            │ │ SR1a GC/QSPR · SR1b network│ │ fchem-durability   │
│ fchem-admit, the only  │ │ SR2 meso · SRP process     │ │ DUR0–DUR4 ·        │
│ AdmissionVerifier      │ │ SR3 MD, SRM lanes (gated)  │ │ forecast objects   │
└────────────────────────┘ └────────────────────────────┘ └────────────────────┘
            ▼                                                         ▼
┌──────────────────────────────────────┐ ┌─────────────────────────────────────┐
│ ALEMBIC   elements · formula ·       │ │ STOCKROOM   matdb-format packs ·    │
│ molgraph · polymer · formulation ·   │ │ four licence tiers · quarantine ·   │
│ registry · specimen · io             │ │ sealed data/chemdb · emitter        │
└──────────────────────────────────────┘ └─────────────────────────────────────┘
                                       ▼
┌──────────────────────────────────────────────────────────────────────────────┐
│ AIRLOCK    fchem-runtime (sole Cx owner, RULE 1.1 envelopes) · fchem-wire    │
│            FCHEMWK v1 · fchem-fsim-client ──► workers/fsim-worker (Tier B:   │
│            fs-material, fs-thermal, fs-porous; fchem-laws adapters)          │
└──────────────────────────────────────────────────────────────────────────────┘
                                       ▼
┌──────────────────────────────────────────────────────────────────────────────┐
│ FOUNDATIONS  FrankenSim Tier A by exact git rev (fs-qty, fs-evidence,        │
│              fs-matdb; fs-thermochem only through fchem-thermo-bridge) ·     │
│              asupersync · frankensqlite · franken_networkx · frankenscipy    │
└──────────────────────────────────────────────────────────────────────────────┘
  TITRATION (fchem-vv, xtask): the chemistry gauntlet CG0–CG5, CGX, CGR, CGO
```

Each codename is a bounded context that maps to a fixed set of crates; no codename is a crate name (§0.5).

- **Alembic** owns what a thing *is*: content-addressed identities from elements to ordered exposure histories. It
  computes no physics.
- **Assayer** owns what a number may *mean*. `fchem-admit` holds the only `AdmissionVerifier`; an auditor can read
  all of it.
- **Stockroom** owns the data: four licence tiers (T-OPEN, T-SHAREALIKE, T-FACTS, T-QUARANTINE), quarantine, the
  corpus seal and the no-laundering lints. `data/chemdb` holds measured or reference data only.
- **Ladder** owns the physics below the continuum. Each rung fills named parameter slots of a consuming law, and
  `fchem-thermo-bridge` is the only importer of fs-thermochem, so kinetics algebra stays upstream (ADR-010).
- **Patina** owns time and degradation, and never emits a service life (MR47).
- **Bench** owns the gym. **Hood** owns the agent surface. **Airlock** owns execution. **Titration** owns
  verification: gauntlet drivers, planted defects, the `fchem-claims.json` checker and the `xtask` checks.

**The joined forward chain.** The product is recipe + process route → achieved state → measured behaviour → decision
(§1.3 item 6). A journey walks it: catalogue ingredient → exact recipe → cheapest admitted rung → typed slot claim →
FrankenSim law through the worker, or its typed refusal → protocol run → requirement verdict beside the null arms →
ledger receipt → `fchem replay` (§37.1).

**The scale ladder is indexed by consumer slots, not length scale** (§12). A rung output exists only as a value for a
named parameter of a consuming law, `SlotId = "<consumer-crate>::<law>::<parameter>"`, and earns authority per slot
by beating a cheaper null on a frozen paired test (§12.2, §12.5).

| Rung | Crate | Created | Highest honest output, months 0–12 | Path |
|---|---|---|---|---|
| SR0 identity | `fchem-elements` … `fchem-io` | M0 (`-io` at M2) | `Verified` enclosures; exact identity; typed refusals | critical |
| SR1a group contribution, QSPR | `fchem-rung-gc` | M1 | `Estimated`, SeedPrior; Rank beside R∅ after admission | critical (cheap floor) |
| SR1b network statistics | `fchem-rung-network` | M1 minimal, M2 full | `Estimated` bracket, Rank-only | critical for J-B |
| SR2 meso, cellular, composite | `fchem-rung-meso` | M2 | `Estimated` bounds, Rank, refusals | critical for J-A |
| SRP process → achieved state | `fchem-process` | M2 (0-D), M3 (1-D) | `Estimated` route predictions; ledger `Verified` checks | critical |
| Continuum | worker: fs-material, fs-thermal, fs-porous; `fchem-laws` | M1 worker, M2 laws | `Estimated` from measured spectra | critical |
| SR3 classical MD | `fchem-rung-md` | W7 pilot as a probe in M1; crate at M3 | A reference-physics receipt only | gated campaign lane |
| SRM: QM/tight-binding, CG/DPD, ML potentials, phase-field | `fchem-rung-{qm,cg,mlip,phasefield}` (reserved) | ≥ M3, each after its gate | none | gated campaign lanes |

**Why the molecular rungs are gated, not dropped** (§1.5; D-001). Bottom-up is the architecture, middle-out is the
build order, and evidence decides authority (ADR-015). Under RULE 1.1 a 30,000-atom all-atom box yields 0.046–0.46 ns
per one-hour, 8-core run, so the slots for solubility parameters, stepwise Tg and small-molecule diffusion would cost
about 1,400–14,000 runs per candidate (645 ns). For E′ at 1 Hz, compression set and two-year tack, even a week of
optimised MD (308 ns) falls short by 3.2×10⁶, 2.6×10¹¹ and 2×10¹⁴, so they fit at no envelope considered. Only a W7
united-atom liquid-density and timing check fits one run. The decisive physics for both flagships (strand density,
cellular scaling, PCM calorics, contact effusivity, sol fraction and gel statistics) uses published closed-form or
recursive models at about a microsecond per candidate.

**The worker airlock** (§41–§43). FrankenSim's L1 leaf (fs-qty, fs-evidence, fs-matdb, fs-thermochem) closes over 8
crates with no asupersync and resolves by exact git rev; fs-material's closure reaches 177 packages and carries
asupersync, so it runs in a separate, persistent, batched worker process behind the `FCHEMWK` v1 wire (FACT, C005,
C015). The worker returns traces, evidence and receipts, never a pack. It moves in-process only through RECONV
(G-WK-02), and staying on the worker indefinitely is acceptable (§43.5). `fchem-mcp` lives in its own workspace
because fastmcp_rust pins asupersync `=0.6.2`, which cannot unify with 0.7.0 (§29.1; ADR-008).

**Determinism.** Six classes, from `Exact` (integers, rationals, BLAKE3) through `Deterministic`,
`DeterministicPerIsa`, `OneHost` and `Statistical` to `Uncontrolled`; the weakest owner wins on every receipt
(§45.1; INV-SUB-12).

**Verification.** The chemistry gauntlet has 74 tier gates (CG0 exact invariants, CG1 order verification, CG2 known
answers, CG3 metamorphic relations, CG4 chaos and cancellation, CG5 determinism, CGX anti-exploitation, CGR registry
meta-gates, CGO oracle policy), with 29 live at month 2, 47 at M1, 64 at M2 and all 74 at M3. A gate counts only while
live in both directions: its planted defect fails and its honest control passes. A fooled gate is Sev-0 (§48;
KILL-VV-02).

---

## Roadmap: M0–M6 (§54)

M0–M6 are phases, never months (ADR-014, ADR-017). A phase ends on recorded gate evidence, not on a date; the date is
the latest a gate may close, and a kill whose measurement has not run by its date fires (§54; E036).

| Phase | Months | Exit gate | Crates at exit (main) | Highest honest claim at exit |
|---|---|---|---|---|
| Week 1 | week 1 | week-1 receipts | 0, plus two off-graph probes | none |
| M0 | 0–2 | G-WEDGE-00 | 12 + `xtask` | `Verified` exact arithmetic and enclosures; `Estimated` Prior; typed refusals |
| M1 | 2–6 | G-WEDGE-01 | 22 + `xtask` | Demonstrate tooling and PCM thermal handoff; Rank-only `Estimated` beside R∅ |
| M2 | 6–12 | G-WEDGE-02 | 27 | ER-E1 "Estimated, benchmark-scored" where rights-cleared sets exist; every planted service-life query refused |
| M3 | 12–18 | G-WEDGE-03 | 28 + gated lanes | MechanismDiscrimination from measured markers; DUR1 measured; the MD per-slot decision recorded |
| M4 | 18–24 | G-WEDGE-04 | 28 + graduated lanes | DUR2 comparisons; first ER-V attempts through `fchem-admit`, or the recorded no-ER-V disposition; BET-14 measured |
| M5 | 24–30 | G-WEDGE-05 | unchanged | DUR2/DUR3 checkpoint forecasts, sealed and scored |
| M6 | 30–36 | G-WEDGE-06 | unchanged | DUR4 only on ≥ 59 units through the full horizon; never a service life |

M0 and M1 exits are tooling exits and say so. From M2 on, a product exit needs every safety and refusal test plus at
least one positive, independently scored decision task or experiment-selection gain; a phase without one still exits,
recorded as a tooling exit with its value deficit (§54.0 rule 6). An implementation that refuses every query passes
only its refusal-safety suite and shows zero answerable coverage (G-PORT-100).

**Three scorecards, never merged into one number** (§54.15):

| Scorecard | Measures | Never evidence for |
|---|---|---|
| Engineering integrity | Replay where promised, numerical conformance, no silent metadata loss, resource and cancellation behaviour, crash durability | Any materials claim |
| Scientific capability | Which quantities and decisions are supported, for which materials, histories and selection policies; calibration; answerable coverage | Product value without a decision record |
| Research and product value | Candidate quality, robust manufacturability, experiments consumed, time to a useful decision, downstream regret, validated transfer to a new family or geometry | — |

The first positive scientific result is a coupled recipe-and-process decision for one family with actual evidence
(G-GYM-40, by the M4 exit). A green refusal journey is an engineering milestone and is reported only as one (§1.6;
§54.15). Beyond the flagships, ten research lanes (A01–A10: coupled inference, certified feasibility and
impossibility, manufacturing transfer, synthesis-aware creation, discovery by disagreement, qualified perception, a
visual workbench, decision economics, transferable learning, a discovery benchmark) each have an entry gate, an
acceptance gate and a kill, and at most three are active at once besides the SRM lanes (§28A).

**The binding constraint is data and owner rulings, not code** (§0.4 item 11). The owner-ruling packet
(OPEN-OWN-01…14, -40…43 and -100) goes out in week 1, and every item has a fail-closed default, so silence never
blocks work (§53). Among the defaults: RULE 1.1 binds, and chained campaigns are designed but refused (OPEN-OWN-02);
wet-lab spend is zero and the `Estimated` ceiling is accepted (OPEN-OWN-06); thresholds are bounds-only, so verdicts
are `Indeterminate` (OPEN-OWN-11); no DUR4 claim is made inside the plan (OPEN-OWN-08). The month-3 branch (D-003)
decides what is built if rights-cleared crosslinked-PU and PCM-composite data do not exist (§34.2).

---

## Who it is for

| Reader | What they get |
|---|---|
| **AI design agents** (primary users) | Explicit permissions per number, typed refusals with the cheapest next step, dry runs, idempotency keys, replay, and a CLI and MCP surface with one verb schema (§3; §6; §29) |
| **Formulators** | Recipes in OH number, NCO %, index, pphp and mix ratio; output a recipe that can be mixed; which swap moves which property, and how surely; what to measure next (§31; §26–§27; §35) |
| **Materials scientists** | Method-keyed identity ("which Tg is this?"), DMA master curves and WLF/TTS with validity tests, DSC Tg and latent heat, card generation, mechanism discrimination (§8; §9; §36) |
| **Product engineers** | Tri-state verdicts against their requirement and duty, forecasts at declared checkpoints, and an honest statement of what cannot be said and which test would say it (§25; §10; §38–§40) |
| **FrankenSim maintainers** | A pinned, read-only consumer: which revs, which crates, which upstream asks, and measured cards offered upstream (§41; §43; §32; Appendix F) |
| **Auditors and reviewers** | Every claim traceable to inputs, receipts and one admission; refused cases kept in the denominators; predictions sealed first (§0.2; §6–§7; §27–§28; §48–§50) |
| **Lab partners** | A request bundle naming the specimen, conditioning, protocol and return format (§35) |

**What it is not** (§4.2). It makes no service-life claims at any horizon. It offers no regulatory, toxicological,
REACH/RoHS or safety certification. It drives no instrument and runs no wet lab: the lab kit writes requests and
ingests results. It embeds no foreign chemistry runtime, and it is not a general-purpose electronic-structure or MD
package. It never forks or edits FrankenSim. It makes no unqualified claim about human perception: instrument endpoints
such as probe tack and contact heat flux are scored and named as such, and perception is a future qualified lane
(§28A), not banned forever.

---

## Design philosophy

1. **Bottom-up is the architecture; middle-out is the build order; evidence decides authority.** The full ladder is
   designed; molecular rungs are gated campaign lanes, not dropped (§0.4 item 2; ADR-015).
2. **Authority comes only from admission.** One verifier crate, deny-all for `Validated` until independent anchored
   measurements and an acquisition commitment exist (§7; IW-02).
3. **A typed refusal is an output**, and it names the measurement or experiment set that would decide the question,
   or returns an irreducible-ambiguity result when no available observable can (§0.4 item 4).
4. **Every claim stands beside its nulls**; a claim that does not beat them is reported so (§25).
5. **Journey-first.** The first public journeys run on every merge, a product crate missing from every journey
   receipt for 14 days freezes, and a crate created ahead of its schedule row trips a kill (§37; KILL-PORT-02). The
   plan cites FrankenSim's own history as the reason: 196 crates with 0 of 27 capabilities above L2 (E008).
6. **Consume, never fork.** FrankenSim and every sibling are read-only; every change there is an upstream ask routed
   through the owner (ADR-019, ADR-011).
7. **RULE 1.1 is machine law**: ≤ 16 GiB, ≤ 8 cores, ≤ 3,600 s per run, builds and tests included, enforced as a hard
   limit only by a qualified host class's OS boundary, whose receipt states which limit was enforced (§46.6).
8. **Pure Rust, Franken-only runtime dependencies.** External tools are offline, convention-matched oracles that
   never enter packs or observations (§47; Appendix I).
9. **No crate is named after a flagship.** Flagships are data (INV-SUB-05).
10. **A gate counts only while live in both directions** (§48).
11. **Every OPEN has a fail-closed default**, so the plan runs from week 1 without any owner answer (§53).
12. **Code wins over documents once code exists.** Until then the plan and its ADRs govern (§0.7).
13. **No ceremony.** A gate, row or document that removes no defect and serves no journey is deleted at review
    (§0.7; KILL-VV-01).
14. **Engineering gates are never evidence of materials discovery** (§54.15).

---

## How it compares

The novelty claim is measurable decision improvement from integration, not the invention of workflow provenance or
property estimation. Appendix I.4 replaces any categorical claim with a matrix whose cells are claims to check: G-CLM-90
reproduces one small shared workflow (liquid density and enthalpy of vaporization for one n-alkane at two states, from
a fixed force field) on an offline external oracle and on FrankenChemistry, then labels each row new, integrated or
already present. "?" marks a cell not yet examined, and the plan keeps it that way until checked.

| Capability | AiiDA | OpenFF Evaluator | FrankenChemistry (target) |
|---|---|---|---|
| Data and process provenance graph | yes (FACT) | ? | yes, with transformation roles (§36.8) |
| Reproducible workflow automation | yes (FACT) | workflow schemas [U] | gym studies and journeys |
| Physical property with state, uncertainty and source | ? | yes (FACT) | `ObservationRef` with method axes and `MeasurementModel` (§8.4) |
| Parameter gradients | ? | yes (FACT) | only where a rung declares a differentiable path [U] |
| Formulation, process-route and specimen-state identity | ? | `Substance` only (FACT) | §30, §31 |
| Coupled physical laws to a product-scale test | ? | ? | FrankenSim owners (§1.4) |
| Prospective sealed and archival confirmation | ? | ? | §27.3, §35 |
| Claims with operation-scoped permissions and one authority | ? | ? | §6.4, §7 |
| Model discrepancy and joint uncertainty | ? | ? | §6.7 |
| Failure-mechanism discrimination | ? | ? | §36.7 |
| Purpose-specific rights separate from admissibility | ? | ? | §33.7 |
| Native Rust execution in one closure | no (Python [U]) | no (Python [U]) | yes (§44) |

FrankenChemistry adopts the provenance-graph and property-record semantics where they fit (`ProvenanceStep`,
`ObservationRef`) and keeps a Rust implementation integrated with the suite (Appendix I.4).

Against established tools, the plan adopts specifications and formats, reimplements natively what it needs, and runs
reference codes only as offline oracles that never enter packs or observations. Six of Appendix I.1's ten families
(licences as B7 recorded them, not re-checked in the plan):

| Family | Adopted as specification or format | Offline oracle only | Rejected |
|---|---|---|---|
| Cheminformatics | Native graph, identity, rings and valence with OpenSMILES and SMARTS subsets. CTfile import is planned. | RDKit and InChI for tautomer audit | Open Babel (licence), SELFIES as primary representation |
| Molecular dynamics | OpenMM's System/Integrator split; Cx-free MD in `fchem-rung-md` | OpenMM (CPU); LAMMPS as a black-box CLI | porting LAMMPS or GROMACS |
| Force fields | OpenFF/SMIRNOFF `.offxml` SMARTS typing | OpenFF with OpenMM | OPLS3e/4, ReaxFF, COMPASS; TraPPE for shipping |
| Electronic structure | extXYZ exchange; `fchem-rung-qm` only after its gate | PySCF; xtb | ORCA everywhere, including CI |
| Thermochemistry and kinetics | Cantera's YAML mechanism schema; fs-thermochem consumed through the bridge | Cantera | rewriting fs-thermochem |
| Formulation and DOE | Scheffé mixture models, extreme vertices, D-optimal designs | BayBE, BoTorch/Ax, pyDOE3 | Design-Expert, JMP; RL/PPO formulation steps |

See the [standards inventory](docs/rigor/STANDARDS.md) for reader limits, typed refusals and planned formats.
The formula reader orders atoms by atomic number. The website uses Hill order for display. The CIAAW 2024
weight table and CODATA 2022 molar mass constant apply to the mass calculation, separately from formula identity.

The following assessment describes the suite before FrankenChemistry added its readers.

The plan also reads its own suite honestly: no suite document specified a molecule or formulation data model or a
virtual-experiment protocol model, and the suite has no molecule graph, SMILES or InChI parser, force field, MD
integrator, electronic-structure method, crystallography or polymer chain statistics, so everything molecular is new
code (§1.4, §1.5; E026, C137).

---

## How the plan was produced

The plan was written before any code, by a recorded multi-agent process (§0.6). Reviewer handles name model families:
cc is Claude, cod is Codex, agy is Gemini.

1. **Sibling study.** FrankenSim's plans, crate contracts, `data/matdb/` and pack compiler; the FrankenMining,
   FrankenAccounting and FrankenRobotics plans; asupersync; the suite READMEs, each read at a recorded commit.
2. **A neutral case file**, `MOR_CASE.md`, built before any design argument: the decision contract, a proposed loss
   function awaiting the owner's ratification, and evidence rows E001–E147.
3. **A modes-of-reasoning run** (`20261127T185330Z`): five isolated operator passes (baseline, systems and
   dependency, failure modes, Fermi budgets against RULE 1.1, statistics and calibration), normalised to 149 claims
   and audited by fresh auditors who wrote none of them, re-running benchmarks and re-fetching sources; three
   synthesised recommendations became C150–C152. Result: 152 claims in `MOR_CLAIMS.jsonl` (VERIFIED 91,
   PARTIALLY_SUPPORTED 50, HYPOTHESIS 9, REJECTED 1, DUPLICATE 1) and the report
   `MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md`.
4. **A Brenner-method squad session** on question of record Q-001 (`planning/brenner/`): seven passes (substrate,
   scale ladder, gym, representation and durability, wedge and data, verification, prior art), five cross-exams, three
   adjudications by agents who wrote neither the pass nor the attack, per-family distillations, the disagreement
   register D-001–D-015 and a meta-synthesis. All three model families reached the adopted reading of the owner's
   "complete bottom-up" request independently (§1.5).
5. **Idea wizard 30 → 5 → 15** (`planning/idea_wizard/`): thirty ideas scored, five best (journey-first spine,
   authority by admission only, formulator-native design space, lab round-trip kit, foil audit) and ten more (§0.6;
   Appendix C).
6. **Spine and drafting.** A binding drafting brief, `planning/PLAN_SPINE.md`, then parallel drafters per part.
7. **Review rounds** (§0.6.1). Each has a prompt under `planning/brenner/intake/`, the reviews and integration logs
   under `planning/reviews/`, and a frozen snapshot of the plan it produced.

| Round | Reviewers | Findings | Dispositions | Plan lines |
|---|---|---|---|---|
| R1 | agy_1, cc_1, cc_3, cod_1 | 69 | 52 adopted, 17 adapted, 0 rejected outright | 8,799 → 10,083 |
| R2 | cod_1, agy_1, cc_2 | 30 | 27 adopted, 3 adapted | 10,083 → 10,456 |
| R3 | agy_1, convergence check; verdict NOT STEADY | 7 | 6 adopted, 1 adapted | 10,456 → 10,511 |
| R3X | one external deep review commissioned by the owner, against PLAN_R2; seven integrators, then consolidation | 99 (23 scientific, 27 statistical, 14 data, 25 architecture, 10 product) | 49 applied, 10 applied with correction, 40 adopted as planned capabilities or lanes | 10,511 → 14,392 after integration; "about 14,480" after consolidation (`PLAN_R3.md` has 14,476) |
| R4 | agy_1, cc_4, convergence check; verdict NOT STEADY; plus the seven-auditor second-pass audit of R3X (`R3X_AUDIT_V1…V7.md`) | 18 + 138 (21 High in all) | 72 applied, 81 applied with correction or extension, 2 merged, 0 rejected; then two consolidators | 14,476 → 15,054 |
| R5 | agy_1, cod_1, cc_5 (one per model family), convergence confirmation; verdicts NOT STEADY, NOT STEADY, STEADY | 32 (6 High) | 8 applied, 23 applied with correction or extension, 1 merged, 0 rejected; then one consolidator | 15,054 → 15,206 |
| R6 | agy_1, cod_1, cc_6 (one per model family, each reviewing another family's integration); verdicts NOT STEADY, NOT STEADY, STEADY | 24 (6 High) | 8 applied, 16 applied with correction, 0 merged, 0 rejected; then one consolidator | 15,206 → 15,288 |
| R6X | one external deep review supplied by the owner (a GPT-family model), against PLAN_R5; six integrators (Codex on the engineering items only), each partition re-verified by content | 71 items + 8 extensions + the integration order | 74 applied, 6 applied with correction, 0 merged, 0 rejected; then one consolidator | 15,288 → 16,904 |
| R7 | cc_7, cc_8, cc_9 (Claude) and agy_1, agy_2 (Gemini): a fresh review plus the R6X entry-by-entry audit, no partition audited by its integrator's family; verdicts NOT STEADY (agy_1, agy_2, cc_7, cc_8) and STEADY (cc_9); five integrators, each re-verified by content | 55 (12 High) | 17 applied, 31 applied with correction, 2 applied in part, 5 merged, 0 rejected outright; then a Gemini consolidator and a two-part Claude cross-check of every Gemini-written hunk (no High; 3 Medium and 11 Low applied) | 16,904 → 17,114 |

The plan records its degraded steps plainly (§0.6): Agent Mail timed out, so coordination ran over ntm-inbox and bead
assignees; phases ran on hand-written marching orders, so no pipeline run id exists; every MOR pass and auditor was one
model family, independent in method but correlated in habit; and the owner's original text could not be inspected, so
"bottom-up", "expand matdb" and "cooling" are owner questions. Agreement among reviewers of different model families
is process provenance, not empirical replication (§0.6).

---

## Reading the plan

The plan is one long document; read it in parts. Its Part and § headings give the structure, Appendix K is the ID
index and Appendix A the glossary.

| To learn | Read |
|---|---|
| The thesis, the paradox of Q-001 and the highest honest claim by horizon | §1 |
| Every bet and its falsifier; goals, non-goals and anti-goals | §2, §4 |
| The 11 North-Star acceptance scenarios (NS-01 … NS-41) | §5 |
| What a number may mean, and who may say so | Part II (§6–§11), starting with §6.0 |
| The scale ladder, slots and the process rung | Part III (§12–§21), §20A |
| The gym, nulls, seals, foils and the agent surface | Part IV (§22–§29) |
| Materials data, keys, licences and the lab kit | Part V (§30–§36) |
| The flagship journeys and what each may claim, month by month | Part VI (§37–§40) |
| Workspace, crate map, runtime, worker and supply chain | Part VII (§41–§47) |
| The gauntlet, claims registry, gates, kills, risks and OPEN items | Part VIII (§48–§53) |
| Milestones, work packages and the first beads | Part IX (§54–§56) |

**Counts as of the R7 plan** (Appendix K; §44; §55; §56): 1,529 IDs in the index, among them 27 goals, 9 non-goals,
46 bets, 166 invariants, 13 no-laundering rules, 264 gates plus 2 aliases, 82 kill criteria, 85 decision records,
133 OPEN items, 36 upstream asks, 26 risks, 37 protocol cards, 194 planted defects and 229 canonical refusal codes.
Delivery holds 41 work packages and 258 beads with 694 dependency edges (`check_beads_dag.py`); the crate map holds 28 main-workspace crates.

Agents editing the plan follow `AGENTS.md`: targeted edits only, never renumber an ID, and keep the registers in step.

---

## Installation

There is no installer or release yet. [Try it](#try-it) shows how to build the staged `fchem` command from source. The
planned M1 `fchem` and `fchemd` and the M2 `fchem-mcp` do not exist yet (§44.2), and the plan does not specify a release
channel.

To build and check the partial M0 workspace (`13` M0 crates + `xtask`, plus the off-graph `probes/`
workspaces and `annex/` prototypes):

- Rust `nightly-2026-08-31`, pinned in `rust-toolchain.toml` (ADR-013).
- A root workspace with one `[patch.crates-io]` for asupersync and `--locked` builds; the worker, the MCP adapter
  and the admission-smoke harness are separate workspaces, and probes stay off the dependency graph (§44.1).
- Foundations pinned by exact git rev in `franken-stack.lock`, with FrankenChemistry-owned pinned clones under
  `.deps/` as the fallback (§41.5; §44.1; ADR-012).
- Every test and benchmark runs through rch under RULE 1.1 (§56.0 rule 5).
- CI is one command, `cargo xtask ci`, run through DSR directly and never through GitHub Actions; `main` advances only
  by a compare-and-swap after its qualification receipt, bound to the candidate commit, is verified (§47.6;
  ADR-103).

See [`docs/implementation/SR0.md`](docs/implementation/SR0.md) for runnable M0 crate examples and `cargo xtask` checks.

For changes to the calculators or notebook, run the [offline research checks](docs/delivery/BD-554/README.md)
with `python3 -IB -Werror planning/tools/check_research_suite.py` from the project root. For the website,
run `bun run test` in `web/`. After rendering the site, run `bun run test:browser` there with Chrome installed.
The browser test serves `web/out/` (or `OUT_DIR`) on loopback, checks forecast links and drives all 41 blend settings.
Run `bun run test:claims` to check the notebook and rendered site against the prior work review.
For an isolated preview, set `OUT_DIR` to a new or empty directory before `bun run build`. The build, search
indexer, checks, share-card renderer and browser test use that same preview. Set `MEDIA_DIR` to a separate
media folder to stage share images. Run `bun run stills --only=notebook` against a preview to redraw just
the two gallery images, then build into a fresh directory to pick up their new hashes.

To include the [molecular phase study](docs/delivery/BD-554/origin/README.md) in the offline checks, run
`rch exec -- "${FCHEM_QM_PYTHON:-python3}" -IB -Werror planning/tools/check_research_suite.py --with-phase`.
Use the study’s Python environment with NumPy and SciPy, with Node on PATH. This also runs the
original nitrogen and hydrogen checks, compares both forecasts byte for byte and exercises the J-A foam
calculator and [neighbour comparison](docs/delivery/FW-73/NEIGHBOUR.md). To test the offline chart separately,
run `rch exec -- node docs/delivery/FW-73/test_decision_ui.mjs` with Chrome and the website dependencies installed.

Set `FCHEM_PUBLICATION=1` for a preview that requires a Rust conflict certificate for every incompatible
weighing. With an older engine, ordinary previews label the geometric explanation separately. The release
build rejects a preview path because Wrangler publishes `web/out/`. To compare the packaged engine with
independent integer arithmetic, run `bun src/weigh-oracle.ts 100000` in `web/`. Adding `--allow-legacy`
after the count checks a pre-certificate module without qualifying it for publication.

The [purpose map](purpose-map.json) lists the workflows and remaining gaps. Native qualification still
requires the CI run above.

---

## Repository layout

### Current tree (partial M0 workspace + plan artifacts)

```
COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md     the plan: Parts 0–IX and Appendices A–K (v0.9)
AGENTS.md                                       operating rules for agents; CLAUDE.md points to it
CHANGELOG.md                                    agent-facing history of the plan, reconstructed from the planning record
LICENSE                                         MIT with the OpenAI/Anthropic rider
.gitignore                                      keeps restricted, quarantined, build and tool-state files out of git
Cargo.toml  Cargo.lock  rust-toolchain.toml     root M0 workspace (13 fchem-* crates + xtask); nightly-2026-08-31
.cargo/config.toml                              [build] jobs = 8; [env] RAYON_NUM_THREADS = "8" (RULE 1.1)
franken-stack.lock  upstream.lock               foundation pins (§41.5) and upstream pack/xtask lock
fchem-claims.json                               18 claim rows, 6 green and 12 ungated
crates/fchem-*                                  the 13 M0 crates (elements, formula, molgraph, polymer, formulation,
                                                registry, specimen, claim, admit, packs, runtime, vv, xcheck)
xtask/                                          std-only CI checks, plan compiler/scheduler, journey runner (§47.5)
registries/                                     schedule, capacity, LOC budgets, licences, non-deletion, maturity, etc.
plan/{spec,rendered}/                           structured plan registers (BD-600/601/610) and rendered tables
data/{chemdb,chemreg,journeys,vv-corpus}/       4 sealed literature packs, chemreg vocab/rekey, 3 flagship journeys, V&V seed
ledger/                                         journey receipts and CI run logs
probes/                                         w7-md-pilot, r002-tierb, r003-thermochem, r004-abinitio,
                                                r005-mlip-scout (off-graph probes, ADR-016.8, ADR-122, ADR-125)
tests/admission-smoke/                          off-graph admission harness (BD-005/006/007/010; + a-star-check/ ADR-121)
annex/                                          staged network, meso and durability kernels outside the main workspace,
                                                and the staged fchem command
docs/{adr,delivery,implementation,templates}/   ADRs, import_beads.py, owner packet, upstream asks, CI/SR0 docs, CONTRACT template
MOR_CASE.md  MOR_CLAIMS.jsonl  MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md  .mor/
planning/                                       PLAN_SPINE.md, brenner/, idea_wizard/, reviews/, beads/, tools/, changelog/
```

### Target layout (§44)

```
franken_chemistry/
├── Cargo.toml  Cargo.lock      main workspace; one [patch.crates-io] asupersync; --locked
├── rust-toolchain.toml         nightly-2026-08-31
├── .cargo/config.toml          [build] jobs = 8; [env] RAYON_NUM_THREADS = "8" (RULE 1.1)
├── franken-stack.lock          foundation pins and why (§41.5)
├── registries/                 schedule, LOC budgets, licences, lifts, enumeration ratchet, capability maturity
├── crates/fchem-*              the main-workspace crates below
├── xtask/                      std-only CI checks (§47.5)
├── data/{chemdb,chemreg,journeys}/   sealed measured/reference packs; structures; flagships as data
├── ledger/                     receipt log (M1), fsqlite index (M2+), computed namespace with sidecars
├── workers/fsim-worker/        separate workspace, Tier B: fchem-fsim-worker (bin), fchem-laws
├── adapters/mcp/               separate workspace: fchem-mcp
├── adapters/viz/               reserved, separate workspace: fchem-viz (only under OPEN-SUB-40 (b))
├── probes/                     off-graph expiring probes; never a dependency
├── tests/admission-smoke/      separate workspace: compile and single-runtime receipts
├── .deps/                      owned pinned clones of frankensim, asupersync and needed siblings; gitignored
└── annex/fchem-gymnasium/      off the default graph
```

The crates, by codename, with the phase row that creates each. The schedule is dependency-closed: 12 / 22 / 27 / 28
main-workspace crates at months 2 / 6 / 12 / 18, and a crate created ahead of its row trips KILL-PORT-02 (§44.3).

| Codename | Crate | Row | Responsibility |
|---|---|---|---|
| Alembic | `fchem-elements` | M0 | Periodic table, atomic-weight intervals, isotopes; canonical encoding and identity kinds |
| | `fchem-formula` | M0 | Formula grammar → `ElementalMatrix`; charge; hydrates |
| | `fchem-molgraph` | M0 | Molecular graph, canonical BLAKE3 identity, valence, rings, SMILES subset |
| | `fchem-polymer` | M0 | `PolymerSpec`, MWD with basis, network records, BigSMILES subset |
| | `fchem-formulation` | M0 | Exact simplex `FormulationSpec`, `ProcessRoute`, `CandidateDesign`, formulator units |
| | `fchem-registry` | M0 | Content-addressed records; `MaterialStateId` mapping |
| | `fchem-specimen` | M0 | `SpecimenRef`, `ExposureHistory`, `StateCheckpoint`, `ObservationRef` |
| | `fchem-io` | M2 | mol/SDF, CIF, XYZ/extXYZ, OPTIMADE, at a named consumer |
| Assayer | `fchem-claim` | M0 | Origin × form × permission; `SlotClaim`; `EstimatedDeclaration` |
| | `fchem-admit` | M0 | The only `AdmissionVerifier` |
| Stockroom | `fchem-packs` | M0 | Licence tiers, quarantine, no-laundering lints, corpus seal; bin `fchem-pack` |
| Ladder | `fchem-thermo-bridge` | M2 | The only importer of fs-thermochem |
| | `fchem-rung-gc` | M1 | Group contribution and QSPR screens |
| | `fchem-rung-network` | M1 | Flory–Stockmayer, Macosko–Miller, ν_e, M_c, w_sol, G = νRT |
| | `fchem-rung-meso` | M2 | Cellular scaling, composite bounds, film migration, tack screen |
| | `fchem-process` | M2 | SRP `ProcessModel` family and process ledger |
| | `fchem-rung-md` | M3 | Classical MD, force-field typing, network builder, if BET-09 passed |
| | `fchem-rung-{qm,cg,mlip,phasefield}` | ≥ M3, gated | Reserved moonshot lanes; not created before their gates |
| Patina | `fchem-durability` | M2 | Endpoint contracts, DUR adapters, forecast objects |
| Bench | `fchem-protocol` | M1 | `ProtocolCard`, stage algebra, extraction, instruments, the 7 kernels |
| | `fchem-arena` | M1 | Tasks, requirements, tri-state verdicts, scorecards, NULL-0/1/2/R |
| | `fchem-ir` | M1 | Canonical JSON study AST and schema; lowering to worker opcodes |
| | `fchem-ledger` | M1 | `ReceiptStore`; receipt log, then an fsqlite study ledger |
| | `fchem-gym` | M1 | Study admission and execution, prediction registry, gap ladder, detectors, journey harness |
| Airlock | `fchem-runtime` | M0 | Sole `Cx` constructor; envelopes; lineage charging; replay |
| | `fchem-wire` | M1 | FCHEMWK v1 frames and codecs |
| | `fchem-fsim-client` | M1 | Main side of the worker protocol: cancel → drain → finalize |
| | `fchem-fsim-worker`, `fchem-laws` | M1, M2 | Worker workspace: batched evaluation; adapters for missing laws |
| Titration | `fchem-vv` | M0 | Gauntlet drivers, planted fixtures, `fchem-claims.json`, fs-vvreg wrapper |
| | `xtask` | M0 | CI checks |
| Hood | `fchem-cli` | M1 | Bins `fchem` and `fchemd` |
| | `fchem-mcp` | M2 | MCP tools over `fchemd`'s local socket |
| (none) | `fchem-viz` | reserved, in no count | Workbench adapter, only if OPEN-SUB-40 takes option (b); by default the workbench renders offline from `fchem view export` files with no crate (ADR-042) |

The LOC TARGET for the main workspace is 133.5k–268.5k non-test lines, or 146k–295.5k with `xtask`, the worker and
MCP; LOC is a diagnostic and never blocks a correctness, security or data-integrity fix (§44.2, §44.4; ADR-118).

---

## License

MIT License with the OpenAI/Anthropic rider; see [`LICENSE`](./LICENSE). The rider is a condition of the license and
must accompany every copy and derivative work.
