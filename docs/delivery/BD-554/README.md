# Melting windows from an issued recipe

The [lab notebook](../../lab-notebook/README.md) connects these calculations to experiment protocols,
forecast tables, interactive plots and the results that changed the candidate designs.

The [pressure indicator study](../../lab-notebook/pressure/RESULTS.md) applies the melting model to
575 masked temperatures and tests a two-cell design. [Change the bath temperature](../../lab-notebook/pressure/indicator.html)
to see when the predicted signal fails.

Use this **off-graph research calculation** to compare two arrangements of the same PCM inventory.
It reads the JSON emitted by the Rust `recipe` example. All thermodynamic results are **Estimated**.
This is an independent Python reference for BD-554. It does not issue an enclosure receipt, a probability
law, a measurement or a grant. It has no dependency on a literature database.

Start with the [cooling insert decision and its limits](ROUTE_AUDIT.md). Run
`python3 -IB -Werror docs/delivery/BD-554/route_audit.py` for the four research checks,
including the paired controls, transport limits and synthetic held-family comparison.

To reproduce just the thermal and early device calculations, run
`python3 -IB -Werror docs/delivery/BD-554/check_route_physics.py` from checkout.
The [replay guide](ROUTE_PHYSICS.md) explains the synthetic inputs, independent checks
and optional private study replays.

| Question | Program |
|---|---|
| Can a dry electric film push and release a loaded pad? | [Compare the actuator models](actuation/README.md), [inspect contact and compression](actuation/compression.html) or [replay the forecasts](actuation/REPLAY.md) |
| Can we predict a phase boundary from molecular structure alone? | [From N≡N to liquid and vapor via a quantum dimer calculation](origin/README.md) |
| How much of the mixture melts and how much heat enters it? | [Inventory at one bath](../../lab-notebook/thermal-memory/extension/ACTIVITY.md#inventory-with-uncertain-pure-phases) and [heat between two baths](../../lab-notebook/thermal-memory/extension/ACTIVITY.md#heat-between-two-baths) |
| Which carbonyl should carry a carbon-13 label? | [Enumerate label sites and estimate spectral separation](isotope/README.md#screen-a-molecule) · [See the locked gas-phase tests](isotope/README.md#locked-tests) |
| Can a gas blend separate density from sound speed? | [Two routes to a common center and the measured-data challenge](gas/README.md) |
| Can mixing two crystal-rich feeds absorb heat on demand? | [Two issued recipes, 186 masked temperatures, three eutectics and a test of the solvent model](CLEARING.md) |
| Can solvent effects explain the disagreement with the fusion inputs? | [Check exchange and the common activity across three solvents](ROUTE_EXCHANGE.md) |
| Can any positive-heat crystal curve and a fixed offset per solvent explain the data? | [Check every binary row and the four-reading contradiction](ROUTE_ORDER.md) |
| Can all solvent pairs agree separately and still fail together? | [Eliminate linear energy offsets with five comparisons](ROUTE_OFFSETS.md) |
| Can the proposed warm mixtures stay homogeneous? | [Test a mass-conserving liquid split before interpreting the calorimetry](ROUTE_LIQUID_SPLIT.md) |
| What heat measurements could rule out a correction to the liquid model? | [Compare smaller panels and cancel a shared offset](ROUTE_HEAT_PANEL.md) or [test all four heats with bounded calibration](ROUTE_RECIPROCITY.md). |
| Does a donor substitution isolate the mechanism? | [Compare directional and packing controls](ROUTE_ASSOCIATION.md) |
| Do the four models reproduce known solutions? | [Check independent solutions and disabled safeguards](ROUTE_LIMITS.md) |
| Can the held scoring workflow detect a reversed ranking? | [Rehearse the two-stage release](ROUTE_HOLDOUT.md) |
| Who can release a fresh experiment? | [Generate four blank manifests](ROUTE_HANDOFF.md) |
| Can changing pitch reverse a 60 s comparison? | [Test a moving boundary with thermal lag](ROUTE_TRANSPORT.md) |
| What can local concentration fluctuations reveal? | [Invert three independent contrasts and bound curvature](ROUTE_COVARIANCE.md) |
| Where can both feeds retain crystals as the carrier split changes? | [Bound the supported region from the binary measurements](ROUTE_SUPPORT.md) |
| How much heat could a different split absorb at equilibrium? | [Interpolate three supported controls and find the mixing-enthalpy threshold](ROUTE_ALLOCATION.md) |
| Which split has the highest worst-bath heat uptake? | [Compare continuous and whole-milligram allocations](ROUTE_MAXIMIN.md) |
| Could a mixed crystal persist even when both pure solids dissolve? | [Compare five compositions and test formula-unit energies](ROUTE_COCRYSTAL.md) |
| Can the liquid lose to a distant phase split? | [List the competitors](ROUTE_PHASES.md) and [check conditional global stability](ROUTE_STABILITY.md) |
| Can a dilution measurement predict an off-axis energy? | [Integrate chemical potentials on a rectangle](ROUTE_PATHS.md) and [replay adversarial phase cases](ROUTE_CHALLENGE.md) |
| What did the two original mixing commands actually specify? | [Check both reports and split the carrier, with optional local WASM replay](CLEARING.md#replay-just-the-two-commands) |
| Do the routes reach a common state, and is it one liquid? | [Mask both temperature histories](ROUTE_HISTORY.md) and [test endpoint compatibility before predicting heat](ROUTE_ENDPOINT.md) |
| How much of a measured pulse comes from the fill? | [Integrate device and blank power through timing, calibration and work uncertainty](ROUTE_TRACE.md) |
| Can an independent temperature path recover the absolute heat sign? | [Close the cycle across separate and pooled scans, including latent steps](ROUTE_REFERENCE.md) |
| Can vapor readings resolve a heat difference before preparing the final mixture? | [Check the instrument precision](ROUTE_HEADSPACE.md) and [predict a reciprocal-temperature average](ROUTE_WINDOW.md) |
| Can repeated use of rounded measurements create a spurious effect? | [Reconstruct all 188 densities and check 2,976 pressure design scenarios](ROUTE_PRESSURE.md) |
| How large must a first-minute gain be to beat every control? | [Freeze a load, masked assignments and simultaneous comparisons](ROUTE_POWER.md) |
| Can shorter transport paths fit in the same mass and footprint? | [Compare interleaved beds with six simpler devices and a dummy](ROUTE_STACK.md) |
| What result would stop the proposed cooling experiment first? | [Screen the cold bath and freeze a separate split prediction](ROUTE_DECISION.md) |
| Does a shorter cooling time identify the transport mechanism? | [Withhold the finest pitch and compare wall, front and tracer responses](ROUTE_PITCH.md) |
| Which future observations could count as independent tests? | [Rehearse two forecast locks, exclusion checks and grouped scoring on synthetic data](ROUTE_CUSTODY.md) |
| Can a model outperform simpler rules on independent families? | [Freeze the minima and disagreement panel](ROUTE_BASELINE.md), then [score a synthetic release](ROUTE_SCORING.md) |
| Does the stack gain survive hardware mass, actuation and late closure? | [Compare matched devices across all three baths](ROUTE_COMPARISON.md) |
| Does a robust equilibrium optimum also win in the first minute? | [Test the actual milligram command against the stack and simpler devices](ROUTE_SELECTION.md) |
| Which measurement would resolve the device decision? | [Compute the observable differences](ROUTE_OBSERVABLES.md), [select a joint experiment](ROUTE_SELECTOR.md) and [replay the actual stop reason](ROUTE_NEXT.md) |
| Can two liquid feeds vary glycol content at fixed tension and density? | [Compare the five original choices or score another panel](#two-feed-surface-trial) |
| Can a blend retain a change after cooling? | [Thermal history, pressure, heat and missing pure inputs](../../lab-notebook/thermal-memory/extension/RESULTS.md) · [Run thermal.py](../../lab-notebook/thermal-memory/extension/REPLAY.md) |
| Could a weighed liquid coexist with a proposed last crystal? | [Calculate the required activity coefficient from the same batch](../../implementation/WEIGHED_ACTIVITY.md) |
| Can one melting point and fusion heat explain multiple mixtures? | [Check the temperature readings and bound the shared pure properties](ALCOHOLS.md#try-the-calculators) |
| Does a phase diagram need a different interpretation? | [Check for one minimum, unknown last crystals and changing fusion heat](ALCOHOLS.md#identify-a-liquidus-conflict) |
| Can pure crystals explain melting across different solvents? | [Test both possible last crystals and bound the stabilization a mixed crystal would need](ALCOHOLS.md#changing-the-solvent) |
| How much must the liquid free energy change if we do not know its composition? | [Bound liquid stability and test alternative crystals](ALCOHOLS.md#liquid-stability) |
| Can a weighing reverse the mixing result? | [Compare a command, a selection, counted observations and continuous tolerances](counted/README.md#can-weighing-change-whether-both-cells-enter-the-window) |
| Can a single recovered sample constrain both premixes? | [Check the joint acid balance across all supported weighings](counted/README.md#what-can-a-single-recovered-assay-establish) |
| Can both cells look clear with the wrong composition? | [Score coded readings and compare intact, opened and pooled controls](counted/README.md#can-a-clear-reading-hide-incomplete-mixing) |
| Which measurements would resolve incomplete mixing? | [Guard bands, recovery limits, delayed opening and masked tests](../../lab-notebook/thermal-memory/extension/CHALLENGE.md) · [Try the planner](../../lab-notebook/thermal-memory/extension/design.html) |
| Can both cells clear after finite contact? | [Check the whole exchange path and optimize a split](../../lab-notebook/thermal-memory/extension/CONTACT.md#calculator) · [Check whether one set of pure properties can explain both branches](../../lab-notebook/thermal-memory/extension/CONTACT.md#shared-pure-properties) |
| Can neighboring molecules predict a crystal melting point? | [One or two references, held-out structures and mixture errors](../../lab-notebook/thermal-memory/extension/CRYSTAL.md) · [Run the calculator](../../lab-notebook/thermal-memory/extension/CRYSTAL.md#run-the-calculator) |
| Which melting point is the target? | [Choose eligible neighbors and compare a report, range or matched measurement](../../rigor/ACID_COMPARISON.md#calculator) · [Compare onset and peak on one C22 grade](../../rigor/ACID_COMPARISON.md#a-direct-check-on-the-same-grade) |
| Can we predict which crystal remains in a triglyceride blend? | [Twelve mixtures, liquidus and eutectic errors, and a discriminating composition](TRIESTERS.md) |
| Can one liquid feed set three melting thresholds? | [Masked test on ten mixtures and a divided temperature reference](LIPID.md) · [Explore the temperature window](lipid_window.html) |
| What changes when a crystal transforms before melting? | [Five transitions, a masked wax test and a solvent error bound](LIPID.md#crystals-that-transform-before-melting) |
| Can two binary measurements predict wax solubility in a solvent blend? | [Fourteen ternary temperatures and a test of the mixing rule](LIPID.md#transfer-to-two-solvents) |
| Can changing the crystal model fix a solvent error? | [87 masked temperatures, liquid stability and an upper bound on possible hits](LIPID.md#one-crystal-in-five-solvents) |
| Do temperature-dependent liquid interactions improve predictions? | [11 masked heat contrasts](LIPID.md#predicting-new-solvent-contrasts), [two exposed panels](LIPID.md#rechecking-the-two-exposed-panels) and a [liquid calculation](LIPID.md#run-a-liquid-calculation) |
| How much solute dissolves at a fixed temperature? | [16 masked measurements](BATH.md), [transfer from another solvent](BATH.md#use-the-calculator) and [the heptane discrepancy](BATH.md#is-the-heptane-discrepancy-specific-to-a-model) |
| Does the solvent split into two liquids? | [57 vapor equilibria](BATH.md#the-solvents-without-the-crystal), [45 mixed concentrations](BATH.md#five-alcohols-with-isooctane) and [a phase test that the model fails](BATH.md#a-failure-hidden-by-the-concentration-score) |
| How much of each substance enters each layer? | [Masked chromatography results](BATH.md#predicting-both-liquid-layers) and [calculate from a feed or a phase composition](BATH.md#a-liquid-feed-or-one-layer-coordinate) |
| At what temperature does a liquid separate? | [71 masked cloud temperatures](BATH.md#predicting-cloud-temperatures), [which isomers must differ](BATH.md#how-much-molecular-detail-matters) and [test a temperature or two layers](BATH.md#cloud-temperatures-and-uncertain-layers) |
| Can molecular surfaces explain mixing heat and separation? | [97 mixing heats and 41 cloud temperatures](BATH.md#are-molecular-charge-surfaces-enough), [test entropy against calorimetry](BATH.md#can-a-heat-correction-alone-repair-the-split) and [try a split](BATH.md#try-a-surface-split) |
| Does accurate vapor equilibrium imply accurate mixing entropy? | [Two masked vapor comparisons](BATH.md#pressure-and-vapor-composition) and [combine heat with vapor measurements on different grids](BATH.md#entropy-from-vapor-and-heat) |
| Can the proposed liquid layers explain the measurements? | [Check both phases against heat and vapor](BATH.md#do-the-predicted-layers-explain-the-measurements) and [try phase selection](BATH.md#try-phase-selection) |
| How does mixing change heat capacity? | [26 masked liquid measurements](BATH.md#can-we-predict-the-change-in-heat-capacity-on-mixing), [what drives the splits](BATH.md#why-does-the-model-predict-a-split) and [two calculators](BATH.md#try-the-heat-capacity-calculation) |
| Can pure pressures or temperature drift explain the vapor errors? | [16 masked measurements and bounds on a liquid split](BATH.md#does-vapor-support-the-split-at-31315-k) and [three vapor checks](BATH.md#try-the-vapor-checks) |
| Can density predict how heat capacity changes with pressure? | [Two masked comparisons with 99 targets](BATH.md#can-density-predict-the-pressure-response), [54 replication targets](BATH.md#does-the-result-transfer-to-another-publication), [limits on pure corrections and 57 new contrasts](BATH.md#can-pure-liquid-errors-explain-the-misses), [rounding and shared calibration](BATH.md#could-rounding-alone-hide-the-pressure-signal), [744 measurement choices](BATH.md#what-would-make-a-new-pressure-test-informative), [which density to recover](BATH.md#which-original-density-should-we-recover-first), [local pressure slopes](BATH.md#does-pressure-affect-heat-capacity-at-a-fixed-composition), [replication targets](BATH.md#where-should-a-replication-check-for-a-systematic-offset) and [pressure calculations](BATH.md#try-the-pressure-calculations) |
| When do reference errors or a second crystal matter? | [Check sensitivity and compare ideal and UNIFAC curves](../../lab-notebook/thermal-memory/extension/TRANSFER.md#calculator) · [Results for six pairs](../../lab-notebook/thermal-memory/extension/TRANSFER.md) |
| Which solid melts last at fixed pressure? | [Use phase energies and test liquidus constraints](../../lab-notebook/thermal-memory/extension/ACIDS.md#fixed-pressure-calculator) · [Two acid failures](../../lab-notebook/thermal-memory/extension/ACIDS.md) |
| Why do two docosanoic acid records agree? | [Trace both reported ranges and compare onset with peak on the same scan](../../rigor/ACID_LINEAGE.md) |
| Can I check a calculated melting interval against a measurement? | [Match a phase, pressure and event](../../rigor/ACID_COMPARISON.md#calculate-and-compare-in-one-request) · [Withhold both mixture components from the references](../../rigor/ACID_COMPARISON.md#withhold-both-components-of-a-mixture) |
| Does pressure raise or lower a particular crystal's melting point? | [Calculate the local slope from a finite set of states](#pressure-response-of-a-finite-cell) |
| Could any shared shift explain the pressure experiments? | [Test the pressure and liquid assumptions separately](#testing-pressure-transfer) |
| What temperatures are still possible at a missing pressure point? | [Bound one unmeasured condition](#bounding-a-missing-reading) |
| How much of the pressure error comes from crystal choice? | [Allow either crystal at each pressure](#pressure-response-of-competing-crystals) |
| Which pure measurements would help most? | [Compare blends, eliminate shared melting curves and identify missing inputs](#sharing-pure-melting-curves) |
| Can the components share a crystal lattice? | [Calculate a liquidus from phase functions](../../lab-notebook/thermal-memory/extension/PARAFFINS.md#calculator) · [Two masked alkane diagrams](../../lab-notebook/thermal-memory/extension/PARAFFINS.md) |
| Can a different crystal model explain the errors? | [Fifteen binary diagrams](../../lab-notebook/thermal-memory/extension/LATTICES.md) · [Test liquid activity and predict solid compositions](../../lab-notebook/thermal-memory/extension/LATTICES.md#calculator) |
| What do liquid free energies imply about melting? | [Compute activity and a melting bracket](../../lab-notebook/thermal-memory/extension/ACTIVITY.md#calculator) · [Nine masked diacid diagrams](../../lab-notebook/thermal-memory/extension/ACTIVITY.md) |
| Which mixture leaves the most solid for distinguishing two proposed eutectics? | [Compare both primary crystal masses](#how-much-crystal-could-we-identify) |
| How much melts between two temperatures, including possible weighing extremes? | `melt_window.py` for ideal liquids |
| What is the last-solid temperature? | `liquidus.py` for one liquid |
| What are the excess energy and heat capacity of a homogeneous liquid? | `mixing.py` |
| Does a binary liquid split? How much heat is available in a nonideal melt interval? | `coexist.py split` or `coexist.py window` |
| When does melting start and finish if the crystals can mix? | [Run a binary phase diagram](#allow-mixed-crystals) |
| Which blend still absorbs heat after reuse, and does it beat a pure ingredient? | [Equilibrium and contact search](#search-a-composition-grid) with `screen.py` |
| Which blends trade heat uptake for faster recovery? | [Compare transition uptake, recharge and matched front heat](#which-blends-trade-uptake-for-recovery) |
| How fast does heat enter a layered article? | [`slab.py` and `exposure.py`](#heat-flow-over-time) |
| How well does this reproduce measured panel temperatures and fluxes? | `heat_meter.py` |
| Where does the panel model disagree with the instruments? | [Test the gypsum boards and insert separately](#what-changes-when-we-drive-the-insert-from-measured-temperatures) |
| What happens when a finite probe touches a compressed sample repeatedly? | [`cycles.py`](#finite-contact-rest-and-reuse) |
| What if some whole-batch observations occur more often? | [Run the counted example](counted/README.md) with `cycles.py blend` or use `reversible.py --empirical` |
| How do final mass and retained loading affect heat uptake? | [Run the finished article example](counted/README.md#using-the-finished-weighing) with `cycles.py blend` |
| Can the next contact use all of a recharged article's melting capacity? | [Compare a hot face and an insulated probe](#can-a-finite-probe-melt-the-recovered-inventory) on a counted Rust sample |
| Which rest times work for every counted batch on two grids? | [Test heat gain and retention together](counted/README.md#how-much-rest-does-each-batch-need) with `cycles.py blend --rest-grid-s` |
| Does transition heat still help on the third use of a published foam? | [`foam_contact.py`](#published-foam-comparisons) |
| How long should the sample rest between uses? | [Compare recovery intervals](#compare-recovery-intervals) against the unfilled foam |
| How much of the stored transition energy leaves during rest? | [Check uptake and recharge separately](#how-much-transition-energy-returns-during-rest) for each use and freezing rate |
| Does moving the same phase-change material to the front help? | [Compare layers at fixed inventory](#compare-layers-at-fixed-inventory) |
| Does pressure change that choice? | [Use measured compression inputs](#load-the-published-pu-foams) |
| Can earlier temperatures distinguish a later heat gain from a loss? | [Test a paired probe experiment](#predict-the-last-use-from-earlier-temperatures) |
| Can the right winner hide two wrong heat predictions? | [Compare both third-contact flux records with one forecast](PROBE_HEAT.md) |
| What does a sensor below the surface measure? | [`sensor.py` and `contact_replay.py`](#buried-sensor-and-real-robot-contacts) |
| Does a heated layer stay connected through its original bonds or through replacements? | [`reversible.py`](#reversible-coatings) |
| Can the skin disconnect and recover while the body keeps its original network? | [Score the same pulse across whole batches](#coating-pulse) |

## Pressure response of a finite cell

Run the [synthetic two-molecule example](../../lab-notebook/thermal-memory/extension/ACIDS.md#fixed-pressure-calculator)
with `thermal.py`. It gives about 334.94 K and 965.15 J/mol at 100,000 Pa. The liquid occupies
3.011 cm³/mol more than the crystal, so the local melting slope is positive, about 1.045 K/MPa.

For `melting` requests with `molecules_per_cell`, the solver compares partition sums at each trial
temperature. The grid brackets the search and helps check positive fusion heat throughout the range.
If endpoint bounds on the two enthalpies overlap, it subdivides the segment. An unresolved sign after
1,024 subdivisions per crystal triggers a refusal. The molar phase-function path still uses the
Gibbs–Helmholtz bounds from the supplied grid.

The solver first checks for identical excitation energies with the same liquid-to-crystal
multiplicity ratio at every level. When this holds exactly, the common terms cancel. For a
constant cell enthalpy offset Δ and multiplicity ratio r, the ratio of the partition sums is
`r exp(−Δ/kT)` with Δ in joules per cell. The fusion heat then depends only on Δ. For example,
the synthetic two-level test has Δ = 2⁻²⁰ eV and r = 27101/27100. The crossing is 299.91936 K
with a fusion heat of 0.09202 J/mol for one molecule per cell. Independent enthalpy bounds
would overlap even after extensive subdivision. The cancellation applies at the stated pressure.
The volume calculation still uses every state. This test checks the arithmetic of a finite
system and gives no convergence result for either acid.

Each `pressure_response` row corresponds to a possible last crystal. The differences below are liquid
minus that crystal, per mole of molecules.

| Field | Meaning |
|---|---|
| `fusion_enthalpy_interval_J_mol` | Difference of the ensemble means of E + PV, in J/mol. The top-level interval covers all candidate crystals. |
| `fusion_volume_interval_cm3_mol` | Difference of ensemble mean volumes in cm³/mol. States with equal E + PV retain their individual volume contributions. |
| `d_tm_d_p_interval_K_MPa` | Local derivative T ΔV / ΔH at the crossing. One MPa cm³ equals one joule. At a tie, each branch has its own slope. |

This derivative assumes fixed energy levels, volumes, counts and phase membership under an infinitesimal
pressure change. Recompute the partition sums at a different pressure. A change in the last crystal can
change the slope. The intervals describe the supplied finite system. Missing states, bulk convergence,
kinetics and experimental accuracy remain outside them. These synthetic checks provide no phase spectra
for the [two acids](../../lab-notebook/thermal-memory/extension/ACIDS.md).

## Testing pressure transfer

**Estimated, after reveal.** A shared pressure shift is a poor choice for the ethyl esters.
Even choosing a different optimal shift at each scored pressure *after* seeing all 69 changes
gives mean absolute error (MAE) of at least 0.626 K. The [existing component
forecast](../../lab-notebook/thermal-memory/extension/RESULTS.md) achieved 0.506 K.
This bound applies to the original point scores. It says nothing about a new family.

[Replay](pressure_transfer.py) uses the two exposed ThermoML microscopy panels at 0.1, 20, 40,
60 and 80 MPa. It keeps every interior composition at all five pressures and uses separate pure
microscopy series. The [original scoring rule](../../lab-notebook/thermal-memory/transfer.md)
compares each shift with the same composition at 0.1 MPa, scoring only 40, 60 and 80 MPa.
The median of the measured shifts minimizes the sum of absolute errors independently at each pressure.
The resulting floor uses the answers and cannot be used as a forecast.

| Panel | Mixture readings | Pure readings | Point MAE floor for a shared shift | Extra temperature half-width needed for a shared shift | Pairs excluding the component law |
|---|---:|---:|---:|---:|---:|
| [Alcohols](https://trc.nist.gov/ThermoML/10.1021/acs.jced.5b00330.html) | 39 × 5 | 20 | 0.587 K | 0 K | 4 of 6 |
| [Esters](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2014.09.007.html) | 23 × 5 | 15 | 0.626 K | 0.425 K | 3 of 3 |

For the interval tests, assume **all** reported expanded temperature uncertainties hold together.
The separate 95% levels give no simultaneous coverage guarantee. Hold the nominal pressures and
liquid compositions fixed. Use all five pressures. No forecast files, calibrated slopes or measured
fusion heats enter either test.

* **Common shift.** Give every composition its own arbitrary baseline and every pressure its own
  additive shift. If the same blend has intervals [L,U] at p and q, then shift(q) − shift(p) ≤
  U(q) − L(p). These differences are feasible exactly when every cycle has nonnegative total.
  Adding ε to every temperature half-width adds 2ε per edge, giving the minimum extra width above.
  Even a common straight line fits the alcohol bands for slopes about 0.21527–0.22904 K/MPa.
  All three ester pairs separately exclude even the unrestricted shared shift. The extra half-widths
  for ethyl dodecanoate with ethyl tetradecanoate, ethyl dodecanoate with ethyl hexadecanoate and
  the remaining pair are respectively 0.350, 0.225 and 0.250 K.
  Four ester readings alone reproduce the full 0.425 K requirement. In the ester ThermoML file,
  compare group 13 rows 6 and 30 with group 17 rows 3 and 27 (one-based). These are two blends
  measured at 0.1 and 80 MPa. Their allowed shift ranges are separated by 1.70 K. Removing
  any one of those four readings makes the remaining three consistent. Replicating both changes
  on independently characterized samples would test this discrepancy directly.
* **Component law.** Allow each pure melting point θᵢ(p) to move anywhere in its measured interval
  at each pressure. Under the original ideal-liquid, separate-crystal and constant fusion entropy
  assumptions, T = maxᵢ θᵢ(p)/(1 − qᵢ ln xᵢ), with qᵢ = R/ΔSᵢ shared across partners and pressures.
  Every branch must lie below the observed upper limit and at least one must reach the lower limit.
  Comparing all lower and upper limits on each θᵢ leaves an interval of qᵢ per possible last crystal.
  Intervals share a point exactly when they intersect pairwise. The [solver](thermal_pressure.py)
  excludes incompatible pairs of choices and checks whether any assignment survives. It allows
  branch switches, outward log bounds and the limiting value qᵢ = 0. Both whole families fail even
  when tested at each pressure separately, including ambient. This rules out a fix confined to the
  high-pressure slope under these assumptions. A surviving test establishes no calibration.

### Removing all pure measurements

At each pressure, [liquidus_transfer](ALCOHOLS.md#changing-the-solvent) checks only the ordering
of saturation activities with temperature. For each possible pure last crystal at a warm reading,
look for a colder liquid containing more of that species. Under ordinary fusion, activity at the
warm reading must exceed activity in that colder liquid, even if another solid was last there.
If both choices are blocked, ideal liquid and separate stable pure crystals cannot jointly explain
the observations. No particular mechanism follows.

At nominal compositions there is a conflict at all five pressures in each family. Allowing an
independent ±0.01 absolute mole fraction on each reading leaves conflicts at 0.1, 20, 40 and
60 MPa for alcohols and at 60 and 80 MPa for esters. The ±0.005 and ±0.01 checks are sensitivity
cases. Neither width was reported as a measurement uncertainty.

At 60 MPa, two three-reading checks survive even the wider composition stress. Addresses below
are ThermoML group and **one-based** row. For whichever component actually forms the last pure
crystal, the required warm-to-cold activity coefficient ratio exceeds the listed conservative
limit because γ(warm)/γ(cold) must exceed x(cold)/x(warm).

| Warm reading | Cold comparison for the first species | Cold comparison for the second species | Required ratio |
|---|---|---|---:|
| Alcohol 23/24 | 1-tetradecanol 18/4 | 1-hexadecanol 15/19 | >1.24 |
| Ester 13/20 | Ethyl dodecanoate 16/7 | Ethyl tetradecanoate 18/15 | >1.10 |

Priority measurements are the warm last-solid identities, the coexisting liquid compositions
and independent activity ratios for the identified species. Mixed crystals, metastable readings
or unmatched pressures can invalidate this interpretation. No activity coefficient was measured here.

### Run the pressure checks

Use `thermal.py` with the following synthetic example. A shift of 1 K for one composition and
3 K for the other requires 0.5 K of extra half-width per reading. Omit `pure` for the shift test
alone. To test components as well, provide one `{"species":"A","pressure_Pa":100000,
"temperature_K":[330,331]}` record in the `pure` array for each species at each pressure.
Input fractions use their shortest decimal representation. Reported conflict indices are
zero-based in `observations`. A null slope with no exclusion means the slope is unconstrained.

```sh
python3 -IB docs/delivery/BD-554/thermal.py - <<'JSON'
{"operation":"pressure_consistency","inputs":{"observations":[
 {"pair":["A","B"],"x_first":0.25,"pressure_Pa":100000,"temperature_K":[300,300]},
 {"pair":["A","B"],"x_first":0.25,"pressure_Pa":20000000,"temperature_K":[301,301]},
 {"pair":["A","B"],"x_first":0.75,"pressure_Pa":100000,"temperature_K":[310,310]},
 {"pair":["A","B"],"x_first":0.75,"pressure_Pa":20000000,"temperature_K":[313,313]}]}}
JSON
```

### Bounding a missing reading

`pressure_interval` asks what one missing mixture temperature could be under a common additive
pressure shift. Measure the same composition at a reference pressure and other compositions
linking it to the target pressure. Pass **only** the two species, fraction and pressure in
`target`. Reversing species and complementing the fraction leaves the condition unchanged.

```sh
python3 -IB docs/delivery/BD-554/thermal.py - <<'JSON'
{"operation":"pressure_interval","inputs":{
 "target":{"pair":["A","B"],"x_first":0.25,"pressure_Pa":40000000},
 "observations":[
  {"pair":["A","B"],"x_first":0.25,"pressure_Pa":100000,"temperature_K":[299,301]},
  {"pair":["A","B"],"x_first":0.75,"pressure_Pa":100000,"temperature_K":[309,311]},
  {"pair":["A","B"],"x_first":0.75,"pressure_Pa":20000000,"temperature_K":[313,315]},
  {"pair":["A","C"],"x_first":0.5,"pressure_Pa":20000000,"temperature_K":[289,291]},
  {"pair":["A","C"],"x_first":0.5,"pressure_Pa":40000000,"temperature_K":[295,297]}]}}
JSON
```

The example gives **305–315 K**. The two changes together add 10 K to 300 K at the centers.
All five bands can contribute 1 K each in either direction. For a general panel let d(p,q)
be the shortest path from p to q using the shift inequalities above. Each reference band
[L(p),U(p)] for the target blend implies [L(p) − d(q,p), U(p) + d(p,q)] at q.
Intersect all these ranges. The lower endpoint is attainable by setting the shifts at p to
d(q,p), the upper by setting them to −d(p,q), taking q as zero. The calculator rounds the
endpoints outwards and lists their supporting observation indices in `binding_rows`. It refuses
inconsistent bands, observed targets, nonpositive bounds and missing or disconnected conditions.

**After reveal.** For each pair, remove all its 40, 60 and 80 MPa measurements together,
including any readings reported with the two components in reverse order.
Keep its 0.1 and 20 MPa readings and the other pairs at all pressures. Omit every pure
temperature. The [omission replay](pressure_transfer.py) retains all 186 attempts.

| Panel | Attempts | Refused | Reported centers inside | Median interval width | Largest width |
|---|---:|---:|---:|---:|---:|
| Alcohols | 117 | 0 | 114/117 | 4.5 K | 5.8 K |
| Esters | 69 | 69 | No intervals | — | — |

The three alcohol centers outside the intervals are ThermoML group/row 23/10, 15/40 and 13/15.
All 117 reported uncertainty bands overlap, as they must because the full alcohol panel is feasible.
The remaining ester observations already contradict a shared shift in every split. These are
conditional bounds at measured pressures. The other blends supply high-pressure observations,
so this exercise cannot establish extrapolation accuracy or replace the original scores.

## Pressure response of competing crystals

**Estimated, after reveal.** Even supplying the recorded crystal leaves a mean absolute shift
error of 1.325 K for the [fatty alcohols](https://trc.nist.gov/ThermoML/10.1021/acs.jced.5b00330.html).
The [ethyl esters](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2014.09.007.html) have a more
specific discrepancy. Two measurements of the same mixture, group 13 rows 11 and 29, require
at least one crystal's melting temperature in the blend to change relative to its pure value.

### What the recorded crystal explains

The [component calculation](../../lab-notebook/thermal-memory/transfer.md) selects the crystal
whose branch melts at the higher temperature. It matches the ThermoML crystal identifier on
106/117 alcohol and 66/69 ester readings at 40, 60 and 80 MPa. Both studies report microscopy.
The identifiers are database assignments. They do not independently establish solid composition,
polymorph or the absence of mixed crystals.

Each entry is mean absolute error in K for **shift / absolute temperature**. Shifts are relative
to the same composition at 0.1 MPa. The first two rows use the original inputs. The last three
are diagnostics using information unavailable to the original forecaster.

| Information supplied | Alcohols (117) | Esters (69) |
|---|---:|---:|
| Original component slopes | 1.423 / 2.458 | 0.506 / 1.214 |
| Original shared slope | 1.019 / 2.151 | 0.693 / 1.248 |
| Force the recorded crystal at both ends | 1.325 / 3.048 | 0.481 / 1.192 |
| Supply pure temperatures at the target pressure | 1.002 / 2.049 | 0.554 / 1.288 |
| Supply both | 0.918 / 2.653 | 0.553 / 1.290 |

Forcing a branch can select a temperature where another crystal should still be present in
the model. That calculation measures sensitivity to an assignment. It cannot establish a
consistent equilibrium. In particular, it worsens the absolute error for alcohols.

### Allow an unknown liquid activity

At one fixed liquid composition let mᵢ(p) be the pure melting temperature and bᵢ(p) the
temperature where pure crystal i would equilibrate with that liquid. The last crystal
disappears at maxᵢ bᵢ. With constant fusion entropy Sᵢ, zero fusion heat capacity difference
and activity aᵢ relative to the pure liquid, the branch equation is
`Sᵢ(mᵢ − bᵢ) + R bᵢ ln aᵢ = 0`. Thus `rᵢ = bᵢ/mᵢ = 1/(1 − R ln(aᵢ)/Sᵢ)`.
If activity along that branch and Sᵢ stay fixed, rᵢ is constant. The calculator allows any
0 < rᵢ ≤ 1 independently for each species. This relaxation assumes no particular activity
model or measured fusion heat. It still assumes a stable liquid, ordinary melting and separate
pure solids. The active crystal can change.

Use `pressure_branches` for an unmeasured mixture temperature. In `linear` mode supply pure
melting intervals at two lower pressures and a mixture interval at one or both. Each pure
melting line is assumed straight, as for constant fusion volume and entropy. In `measured`
mode supply pure bands at every reference pressure and at the target. That removes the pure
extrapolation assumption. All observations must describe the same liquid composition.
For example, 0.4 of A in A/B and 0.6 of B in B/A describe the same blend. Repeated
mixture bands at a reference pressure must intersect. Supply one pure band per required
species and pressure. The replay ignores pure measurements outside the chosen calibration
and target conditions, even when checking for duplicates.

```sh
python3 -IB docs/delivery/BD-554/thermal.py - <<'JSON'
{"operation":"pressure_branches","inputs":{
 "mode":"linear","target":{"pair":["A","B"],"x_first":0.4,"pressure_Pa":3000000},
 "observations":[
  {"pair":["A","B"],"x_first":0.4,"pressure_Pa":1000000,"temperature_K":[270,270]},
  {"pair":["A","B"],"x_first":0.4,"pressure_Pa":2000000,"temperature_K":[274,274]}],
 "pure":[
  {"species":"A","pressure_Pa":1000000,"temperature_K":[300,300]},
  {"species":"A","pressure_Pa":2000000,"temperature_K":[303,303]},
  {"species":"B","pressure_Pa":1000000,"temperature_K":[300,300]},
  {"species":"B","pressure_Pa":2000000,"temperature_K":[306,306]}]}}
JSON
```

Only A can be last at 1 MPa and only B at 2 MPa. At 3 MPa B gives 274 × 312/306 ≈ 279.37 K.
Omitting the second mixture observation permits 275.4–280.8 K. Use `by_last_solid_K` for
the attainable intervals by species. The outer `temperature_K` range may include gaps.

The [solver](thermal_pressure.py) tries each assignment at the two anchors. For a fixed rᵢ,
intersect rᵢ times each pure band with the mixture upper bound and, if assigned, its lower
bound. The extrapolation is a linear combination of those same branch temperatures. Its
extremes as rᵢ varies occur at endpoints or at changes of the active limit. This preserves
the dependence of a slope on its two anchor values. With measured pure bands at the target,
each calibration upper limit instead caps rᵢ directly. Each calibration lower limit must be
reachable by some species. The smallest attainable target ceiling is the first value at which
every lower limit can be reached.

### Results on the exposed mixtures

The calculator received no mixture values at 40, 60 or 80 MPa and no crystal assignments.
One reference means a measured mixture at 0.1 MPa, two include 20 MPa. Each cell shows
**reported centers inside / bands overlapping / median outer width**. There were no refusals.

| Pure temperature inputs | References | Alcohols (117) | Esters (69) |
|---|---:|---:|---:|
| Linear extrapolation | 1 | 113 / 117 / 8.43 K | 69 / 69 / 6.25 K |
| Linear extrapolation | 2 | 113 / 117 / 6.21 K | 65 / 66 / 3.76 K |
| Measured at target | 1 | 113 / 117 / 4.58 K | 66 / 69 / 2.65 K |
| Measured at target | 2 | 113 / 117 / 4.45 K | 66 / 68 / 2.53 K |

Allowing wide bands makes overlap easier. The two-reference linear calculation misses ester
group 15 rows 26, 33 and 34. Those misses disappear with pure measurements at the target,
but group 13 row 29 then fails. The two tests use different information and assumptions.
These conditional intervals carry no simultaneous coverage guarantee.

### How much must the relative temperatures change?

Use `pressure_drift` with just `observations` and `pure` from the example, including every
pressure being checked. It consumes the measured mixture temperatures. It asks for the smallest
possible maximum absolute change in ln rᵢ per MPa. It is a diagnostic, and has no forecast target.

At pressure p let [L,U] be the mixture band and [lᵢ,uᵢ] the pure band. Each rᵢ(p) has cap
`cᵢ(p) = min(1,U(p)/lᵢ(p))`. Some crystal must attain at least `L(p)/uᵢ(p)`. For a rate limit k,
the largest simultaneous choice at p is `min_q cᵢ(q) exp(k |p−q|)` with pressures in MPa.
Its logarithm satisfies the same rate limit by the triangle inequality. Comparing these maxima
with the required lower bounds gives the least feasible k. The solver rounds logarithms and
endpoints outwards. A null limiting pressure means the mixture is already too hot for that
crystal even at rᵢ = 1.

Across all five measured pressures, zero drift survives for 39/39 alcohol and 22/23 ester
compositions **considered individually**. Different compositions can choose different pure
values within their bands. The exception is ethyl dodecanoate with ethyl tetradecanoate.
Compare group 13 rows 11 and 29 (20 and 80 MPa, one-based). At 80 MPa the mixture lower
limit exceeds the largest constant-ratio prediction by 0.460 K. For the crystal last at
80 MPa, the ratio must rise by at least 0.297% if it is ethyl dodecanoate or 0.160% if
it is ethyl tetradecanoate. Either way the minimum maximum log rate is about
2.671 × 10⁻⁵ per MPa. The 20 MPa crystal need never be identified.

This comparison assumes matched composition, nominal pressures and simultaneous reported
temperature bands. Repeat both mixture readings and the four pure points together, check
the coexisting liquid composition and identify the solid at 80 MPa. Activity variation,
changing fusion properties, mixed crystals and measurement discrepancies remain possible.
The original [pressure decision](../../lab-notebook/thermal-memory/transfer.md) stands.

## Sharing pure melting curves

**Estimated, after reveal.** A separate fit for each blend can assign different melting points
to the same pure compound at the same pressure. `pressure_panel` assigns one shared point within
each measured pure band. Supply `observations` and `pure` as for `pressure_consistency`. The output
brackets the least possible maximum change in ln r per MPa over the measured compositions.
Zero means these observations allow constant factors. A null interval means even arbitrary
pressure changes cannot work. `conflicting_rows` uses zero-based observation indices.

Set `ordered` to true to require that, within a binary, a branch temperature cannot fall as the
liquid becomes richer in that species at fixed pressure. This assumes a stable homogeneous liquid,
positive partial entropy of fusion along the branch and separate pure crystals. The concentration
derivative of the liquid chemical potential is nonnegative under stability. Dividing by that entropy
gives the slope of the equilibrium temperature. The default omits this extra constraint.

At pressure p, a branch covering lower limit L needs m(p) ≥ L. For each observation with upper
limit U at q and the same fraction (or richer in that species when ordered), it also needs

`m(p) ≥ m(q) (L/U) exp(−k |p−q|)`.

These tests suffice. At each composition and p, take the smallest of 1 and all the applicable
`(U/m(q)) exp(k |p−q|)` caps as that branch's factor. This choice respects ordering and the
logarithmic rate limit. The solver propagates lower bounds on shared pure values, trying both
branches when needed. It relaxes exponential constraints outwards for exclusions and independently
recomputes a sufficient rate for its feasible pure values. In `upper_witness`, `covers_lower_bound`
names one branch that reaches each L. Another branch may be hotter. A search that exhausts its
budget refuses.

| Exposed mixtures | Minimum log rate per MPa | With composition ordering |
|---|---:|---:|
| [Alcohols](https://trc.nist.gov/ThermoML/10.1021/acs.jced.5b00330.html), 195 readings | 0 | 0 |
| [Ethyl esters](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2014.09.007.html), 115 readings | 0.0000267073 | 0.0000479072 |

Even ethyl dodecanoate with ethyl hexadecanoate, where each trace passed separately, needs
0.0000214497 per MPa when sharing pure points. ThermoML group 15 rows 17, 20, 31 and 34 suffice.

### Six readings remove the pure inputs

`pressure_contrast` takes only `observations`. At one pressure, a colder mixture richer in B
rules out B as the last crystal of a warmer A+B mixture when the temperature bands are disjoint.
The warmer mixture must reach its lower limit on A. Compare that limit with the upper limit
for the same composition at a second pressure. Repeat in the opposite direction with A+C.

For example, these synthetic data force A at 1 MPa in A+B and at 3 MPa in A+C.

```sh
python3 -IB docs/delivery/BD-554/thermal.py - <<'JSON'
{"operation":"pressure_contrast","inputs":{"observations":[
 {"pair":["A","B"],"x_first":0.8,"pressure_Pa":1000000,"temperature_K":[270,270]},
 {"pair":["A","B"],"x_first":0.7,"pressure_Pa":1000000,"temperature_K":[245,245]},
 {"pair":["A","B"],"x_first":0.8,"pressure_Pa":3000000,"temperature_K":[270,270]},
 {"pair":["A","C"],"x_first":0.8,"pressure_Pa":3000000,"temperature_K":[297,297]},
 {"pair":["A","C"],"x_first":0.7,"pressure_Pa":3000000,"temperature_K":[245,245]},
 {"pair":["A","C"],"x_first":0.8,"pressure_Pa":1000000,"temperature_K":[270,270]}]}}
JSON
```

The two lower-to-upper ratios multiply to 1.1. The pure ratio cancels, so k must reach at
least ln(1.1)/4 per MPa. The full studies give 0 conflicts in 1,997 opposing comparisons for
alcohols and 19 in 1,463 for esters. These comparisons share readings. A null result cannot
establish consistency.

The strongest contrast involves **ethyl tetradecanoate**. Each entry below gives the ThermoML
group and one-based row. The CLI instead indexes the input array from zero.

| Pressure | Forced last | Rules out the partner | Upper limit at the other pressure |
|---|---|---|---|
| 20 MPa | 18/7 | 18/5 | 18/19 |
| 80 MPa | 13/29 | 13/30 | 13/11 |

The product F = L(18/7) L(13/29) / [U(18/19) U(13/11)] is about 1.00576542. One factor
must change by a multiplicative ratio of at least √F, about 1.00288. The implied lower bound
ln(F)/120 matches the ordered joint result to the solver precision. No recorded crystal labels
or pure temperatures enter this comparison. Removing any of the six leaves no direct contrast
in that subset. With the measured pure bands, even the five rows excluding 13/30 suffice.

Widening every band by e on each side can erase the contrast by losing either forced
assignment or bringing the product down to one. The first threshold is half the smaller
forcing gap. For the product threshold, divide the difference of the two products by the sum
of the four endpoints. The smaller threshold is about **0.413 K** here. This is necessary for
zero drift and does not guarantee a joint fit. Recheck the two compositions at both pressures,
the two colder neighbors and the actual last crystals. Composition mismatch, nonideal phases,
thermal history and measurement errors can also explain the conflict.

### Recovering a missing reading

Use `pressure_projection` with the same `observations` and `target` as `pressure_interval`.
Leave out `pure` or supply a subset of pure measurements for the target species. The calculator
first checks joint feasibility with ordered, constant factors. Each forced branch gives lower
bounds on m(p)/m(q). Multiply along pressure paths to combine measurements from different
blends. A richer composition caps a branch at the target. A leaner one supplies a floor if that
branch was last. An uncertain last crystal requires taking the lower of the two possible floors.
The reported range is an outer bound. The refusal fields `uncapped_species` and `missing_lower`
distinguish a missing upper limit from an unresolved lower limit.

Repeat the [same omissions](#bounding-a-missing-reading), withholding all three high pressures
together for each pair. Try no pure points first. For an unsupported query, try subsets of
the two species' pure points at 0.1, 20 and the target MPa, smallest first. Break ties by pressure
then species, without scoring the answer. The minimum applies to this rule and input menu only.

| Alcohol comparison | Intervals | Centers inside | Median width |
|---|---:|---:|---:|
| Ordered branches, no pure inputs | 54/117 | 54/54 | 6.66 K |
| Shared shift on those same queries | 54/54 | 53/54 | 4.40 K |
| Ordered branches with targeted recovery | 117/117 | 115/117 | 6.57 K |
| Shared shift on all queries | 117/117 | 114/117 | 4.50 K |

All 63 unsupported queries include 1-dodecanol. Its pure target temperature alone recovers
33. A further 12 need two pure readings, nine need three and nine need four. The procedure
reuses just eight distinct readings for 1-dodecanol and 1-tetradecanol at 0.1, 40, 60 and
80 MPa. The two center misses are group 19 rows 13 and 15. All uncertainty bands overlap,
as expected from the feasible full panel. The extra center coverage comes with wider intervals.
All 69 ester queries refuse because the remaining mixtures already contradict constant ordered
branches. These are conditional calculations at pressures observed in other blends, with nominal
fractions and simultaneous temperature bands. They provide no independent extrapolation test.

## Run

Python 3.10+ suffices for ideal point estimates, ideal weighing ranges, mixing and ideal equilibrium screening.
Heat flow, coexistence and the full test suite also use NumPy and SciPy.

Run the offline research checks from the project root before accepting changes to the calculators or notebook.
Use Python 3.11+, NumPy, SciPy, Git and `b3sum` with the full project history. Set `BUILD_SSD` to a volume with
a writable `scratch/` directory for the Git fixtures. The runner limits numerical libraries to one thread and
runs four test files at a time. Use `-j 1` for serial execution or `--junit NEW_DIRECTORY` for per-file reports.
It fails on an empty group, a skipped test or a failing test.

```sh
python3 -IB -Werror planning/tools/check_research_suite.py
```

This includes the literature reader, the evidence and forecast history checks, and the individual commands
below. The CLI regressions use the public archive and illustrative protocols.

To rerun original comparisons as well, add one `--replay STUDY=DIR` per study. Use directories outside
the repository. The surface replay uses `inputs/` and `src/`. The others use `quarantine/`. To repeat the
melting-point study and the two acid checks with existing archives, run

```sh
python3 -IB -Werror planning/tools/check_research_suite.py \
  --replay "crystal=${CRYSTAL_DIR:?}" --replay "acid=${ACID_DIR:?}" --replay "acid-sources=$ACID_DIR"
```

| Study | Inputs and comparison |
|---|---|
| `contact` | Supply [the 270 robot trials](../../lab-notebook/contact/precontact.md) under `quarantine/robot_study/test/`. The replay checks the file set, refits the 30 calibration contacts, then requires the frozen forecast digest and every archived score for the other 240 contacts. |
| `surface` | [Four forecast hashes](../../lab-notebook/surface/REPLAY.md). Supply the original `inputs/` and `src/` directories. The score tables are excluded. |
| `crystal` | [Frozen melting predictions, WebBook and Bradley panels, mixtures and controls](../../lab-notebook/thermal-memory/extension/CRYSTAL.md#replay) |
| `acid`, `acid-sources` | [Equilibrium diagnostic and separate C22 source check](../../lab-notebook/thermal-memory/extension/ACIDS.md#replay), both require `pdftotext` |
| `acid-lineage` | [C22 source files and overlap controls](../../rigor/ACID_LINEAGE.md#replay). Checks both range midpoints and the sensitivity of the original decision. |
| `acid-endpoints` | [C22 calorimetry](../../rigor/ACID_LINEAGE.md#replay). Checks the two studies and ten printed traces, including four cooling histories. Requires `pdftotext` and the reviewed transcription. |
| `acid-heat` | [Can inert dilution explain the integrated heats?](../../rigor/ACID_LINEAGE.md#can-inert-dilution-explain-the-integrated-heats) Uses the same two calorimetry studies and transcription. |
| `acid-comparison` | [Reference placement and endpoint ambiguity](../../rigor/ACID_COMPARISON.md#replay). Includes the failed adjacent-pair forecast, all refusals and the unchanged original misses. |
| `acid-calorimetry` | [Two further calorimetry studies](../../rigor/ACID_COMPARISON.md#replay). Checks the locked estimates against two peak panels and a separate onset panel. Requires `pdftotext`. |
| `acid-contrast` | [C4 activity contrast](../../rigor/ACID_CONTRAST.md#replay). Needs the ThermoML study, UNIFAC and three WebBook pages. The [WebBook reader](../../lab-notebook/thermal-memory/extension/webbook_snapshot.py) permits only the specified delivery token differences. |
| `acid-crystal` | [C6 crystal and four even-chain controls](../../rigor/ACID_CRYSTAL.md#reproduce). Runs `--controls` on five pinned COD files. The independent Gemmi calculation remains a separate test. |
| `diacid` | [Nine binary diagrams](../../lab-notebook/thermal-memory/extension/ACTIVITY.md#replay). Supply the original `quarantine/` and `isolated/` directories. Checks the frozen prediction, all 139 rows, failed eutectics and the subsequent experiment design. |
| `triester` | [Two triglycerides with acids and alcohols](TRIESTERS.md#replay). Supply the five files under `quarantine/`. Recomputes the masked forecasts, eight comparisons and separate diagnostics. |
| `triester-hold` | [One common bath](TRIESTERS.md#one-common-bath). Same five inputs. Checks 990 candidate feeds, the earlier 26.58% proposal and the phase assignments at 91 reported compositions. |
| `triester-readout` | [Solid mass assay](TRIESTERS.md#solid-mass-assay). Same five inputs. Checks the exact 290.10 K proposal and whether a 2% cutoff separates readings at two assumed assay errors. |
| `triester-assay` | [Interpreting repeat readings](TRIESTERS.md#interpreting-repeat-readings). Same five inputs plus two synthetic readings. Checks the compatible pure cards and required activity coefficient. |
| `alcohol` | [Five alcohol eutectics](ALCOHOLS.md#replay). Checks all 62 records, six comparisons and shared pure properties. Successful replay reproduces a failed prediction. |
| `alcohol-stability` | [Liquid stability](ALCOHOLS.md#liquid-stability). Same five files plus two calorimetry articles and two WebBook tables. Checks the post-reveal energy bounds on all 62 rows. |
| `alcohol-forms` | [Competing crystals](ALCOHOLS.md#competing-crystals). Same inputs as `alcohol-stability`. Checks the solid transition cycle and the 27 mixtures containing tetradecanol. |
| `alcohol-groups` | [Can UNIFAC explain the readings?](ALCOHOLS.md#can-unifac-explain-the-readings) Same inputs. Checks all 62 rows at both widths under two choices of pure properties. |
| `alcohol-events` | [85 masked temperatures](ALCOHOLS.md#the-other-85-temperatures). Same five files as `alcohol`. Checks locked curves and controls, with and without pure endpoints. |
| `alcohol-branches` | [Unassigned crystals](ALCOHOLS.md#identify-a-liquidus-conflict). Same five files. Checks all branch switches, matched events and three-reading heat bounds after reveal. |
| `alcohol-transfer` | [Changing the solvent](ALCOHOLS.md#changing-the-solvent). Same five files. Tests the 85 readings with two liquid models, with and without pure endpoints. |
| `lattice-transfer` | [Crystal assignments](ALCOHOLS.md#does-identifying-the-crystal-matter-for-acids). Use the [lattice workspace](../../lab-notebook/thermal-memory/extension/LATTICES.md#replay) with its original `isolated/` and `quarantine/`. Tests 346 interior rows. |
| `thermal` | [Eight source files and 116 CLI comparisons](../../lab-notebook/thermal-memory/extension/REPLAY.md#replay-eight-quarantined-source-files) |
| `pressure-transfer` | [Pressure consistency](#testing-pressure-transfer). Same workspace as `thermal`. Reads only the two pinned pressure files. |
| `pressure-missing` | [Missing readings](#bounding-a-missing-reading). Same two files as `pressure-transfer`. Runs `pressure_transfer.py --missing`. |
| `pressure-branches` | [Competing crystals](#pressure-response-of-competing-crystals). Use the `thermal` workspace including the 2019 and 2014 pure-property sources. Runs `pressure_transfer.py --branches`. |
| `pressure-joint` | [Shared melting curves and missing inputs](#sharing-pure-melting-curves). Uses the two pinned pressure files. Runs `pressure_transfer.py --joint`. |
| `clearing`, `clearing-transfer` | [Mixing insert and separate transfer test](CLEARING.md#replay). Reproduce the masked forecasts, including both successes and failures. |
| `clearing-order`, `clearing-offsets` | [Branch order](ROUTE_ORDER.md) and [simultaneous solvent tests](ROUTE_OFFSETS.md). Use the same clearing workspace. Both analyses follow reveal. |
| `clearing-exchange`, `clearing-reciprocity`, `clearing-stability`, `clearing-heat-panel` | [Exchange](ROUTE_EXCHANGE.md), [paired branches](ROUTE_RECIPROCITY.md), [liquid split](ROUTE_LIQUID_SPLIT.md) and [heat panels](ROUTE_HEAT_PANEL.md). Same exposed clearing study. |
| `density-pressure` | [Paired pressure and density sensitivity](ROUTE_PRESSURE.md). Same two archives as `density-curvature`. |
| `lipid` | [Monoterpenes and two transfer studies](LIPID.md#replay). Checks the frozen forecasts, dose search, all 121 temperatures and four eutectics. |
| `lipid-window` | [Divided reference](LIPID.md#divided-reference). Same workspace as `lipid`. Runs the post-reveal contrast and bath tests. |
| `lipid-physics` | [Pure transition paths](LIPID.md#crystals-that-transform-before-melting). Same inputs as `lipid`. |
| `wax`, `wax-contrast` | [Wax transfer](LIPID.md#replay-the-wax-study). Frozen comparison and separate post-reveal solvent analysis. |
| `wax-bath`, `wax-ternary`, `wax-weights` | [Same-temperature contrast](LIPID.md#a-test-at-a-single-temperature), ternary transfer and post-reveal uncertainty check. Same inputs as `wax`. |
| `wax-order` | [Test binary insertion with arbitrary positive fusion heat](LIPID.md#can-a-different-pure-crystal-model-rescue-insertion). Same inputs as `wax`. |
| `solute`, `solute-order` | [Naphthalene in five solvents](LIPID.md#replay-the-five-solvents). Reproduce both locked forecasts, three controls and the separate post-reveal order test. |
| `solute-heat` | [Transfer heat](LIPID.md#does-the-liquid-model-transfer-heat-correctly). Check the nine paired contrasts from 18 crystal-referenced solution heats. |
| `transfer`, `transfer-recheck`, `transfer-order` | [Temperature-dependent liquid interactions](LIPID.md#replay-the-temperature-dependent-calculations). Replay the masked contrasts, exposed comparisons and crystal heat limits separately. |
| `transfer-anchor` | [Pure measurement constraints](LIPID.md#what-does-the-pure-measurement-rule-out). Same files. Check both directions of monotone fusion heat with and without the reported uncertainty bands. |
| `bath`, `bath-audit`, `bath-compare`, `bath-direct` | [Isothermal solubility](BATH.md#replay). Reproduce the printed SDS 59 panel, audit electronic numbering and compare the Cui and Dyshin studies. Requires `pdftotext`. |
| `blend-score`, `blend-plateau`, `blend-saturation`, `blend-challenge`, `blend-carrier` | [Mixed solvents](BATH.md#replay-the-solvent-blends). Compare Hongo pressures and plateau constraints, Dyshin saturation, the Shayanfar forecasts and solvent stability. Saturation and carrier need `pdftotext`. |
| `ties-score`, `ties-diagnostic`, `ties-consistency`, `ties-transfer` | [Liquid layers](BATH.md#replay-the-liquid-layers). Score two masked forecasts, reconstruct feeds, test simultaneous equilibrium and transfer the model to methanol saturation. |
| `ties-uncertainty`, `cloud-score`, `cloud-shape` | [Vary both layers](BATH.md#replay-the-liquid-layers) and [replay cloud temperatures and shared isomer limits](BATH.md#replay-the-cloud-temperatures). |
| `cavity-score`, `cavity-diagnostic` | [Charge surfaces](BATH.md#replay-the-charge-surfaces), mixing enthalpy and phase stability with independent heat intervals. |
| `vapor-score`, `vapor-replication`, `vapor-entropy`, `vapor-chords` | [Isothermal vapor experiments](BATH.md#replay-the-vapor-experiments), paired entropy bounds and composition sensitivity. The replication needs `pdftotext`. |
| `vapor-equilibrium` | [Phase selection and lever rule](BATH.md#replay-the-vapor-experiments). Both vapor sources and all five heat panels, with SciPy and `pdftotext`. |
| `capacity-score`, `capacity-diagnostic` | [Heat capacity, phase motion and pure reference checks](BATH.md#replay-the-heat-capacity-experiment) with the calorimetry and LVPP archives, NumPy and SciPy. |
| `phase-score`, `phase-diagnostic` | [313.15 K vapor forecast and phase constraints](BATH.md#replay-the-31315-k-vapor-test) with the Avoseh thesis, NumPy, SciPy and `pdftotext`. |
| `density-score`, `density-second-score`, `density-replication`, `density-diagnostic` | [Pressure transfer of heat capacity](BATH.md#replay-the-pressure-calculations) with ThermoML. The diagnostic also needs the phase replay inputs and dependencies. |
| `density-affine`, `density-curvature`, `density-resolution`, `density-screen`, `density-calibration`, `density-recheck` | [Pressure corrections, contrasts, shared readings, rounding, measurement choices and local pressure slopes](BATH.md#replay-the-pressure-calculations). The first uses both earlier pressure archives. The remaining five use two more 1-butanol studies. |
| `density-coordinates` | [Check conflicting 1-butanol fractions and excess volumes](BATH.md#which-composition-was-prepared) using the 1-hexene study and the Valladolid dissertation. |
| `acoustic` | [Three trials including the removal of withheld properties](../../lab-notebook/acoustic/REPLAY.md) |
| `liquid-response` | [Mixture forecasts, previous system and inverse check](../../lab-notebook/liquid-response/REPLAY.md) |
| `ternary-response` | [Composition, thermal and size transfers](../../lab-notebook/ternary-response/RESULTS.md) |

The runner never requests downloads. The three mixture replays create fresh private scratch directories.
Each requested replay runs serially after the public tests, with a five-minute limit. A failure makes the
command fail. The separate `source-replays.xml` under `--junit` records study names and outcomes and omits
private paths and child output. Use the linked commands in private scratch for detailed diagnostics.
Reproduction checks the calculation on previously exposed data. It cannot establish blinding or validate a model.
The `acid` comparison preserves Boolean flags separately from numeric counts. The `acid-sources`,
`acid-lineage`, `acid-endpoints`, `acid-heat`, `acid-comparison`, `acid-calorimetry`, `acid-contrast`, `acid-crystal`
and `diacid` comparisons
check full report hashes in addition to source and scoring conditions. The hashes record post-reveal
replays, including the diacid experiment design.
They confer no prediction priority.

To run individual calculator tests, set numerical thread counts to one.

```sh
export OMP_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
D=docs/delivery/BD-554
python3 -I -B "$D/test_research_cli.py"
python3 -I -B "$D/test_melt.py"
python3 -I -B "$D/test_thermal.py"
python3 -I -B "$D/test_thermal_crystal.py"
python3 -I -B "$D/test_thermal_equilibrium.py"
python3 -I -B "$D/test_thermal_pressure.py"
python3 -I -B "$D/test_thermal_panel.py"
python3 -I -B "$D/test_lipid_trial.py"
python3 -I -B "$D/test_lipid_physics.py"
python3 -I -B "$D/test_thermal_phase_curve.py"
python3 -I -B "$D/test_thermal_lattices.py"
python3 -I -B "$D/test_thermal_activity.py"
python3 -I -B "$D/test_thermal_witness.py"
python3 -I -B "$D/test_coexist.py"
python3 -I -B "$D/test_screen.py"
python3 -I -B "$D/test_slab.py"
python3 -I -B "$D/test_cycles.py"
python3 -I -B "$D/test_foam_contact.py"
python3 -I -B "$D/test_reversible.py"
python3 -I -B "$D/test_joint.py"
python3 -I -B "$D/test_liquid_response.py"
python3 -I -B "$D/test_ternary_response.py"
python3 -I -B "$D/test_probe_study.py"
python3 -I -B "$D/test_probe_offsets.py"
python3 -I -B "$D/test_probe_replay.py"
python3 -I -B "$D/test_probe_segments.py"
python3 -I -B "$D/test_probe_challenge.py"
python3 -I -B "$D/test_probe_heat.py"
```

The [Rust property logs for dd4e6d2](properties_dd4e6d2.jsonl) record 1,000 cases each for counted
feed and finished articles, a varying mass basis, a coating, a solvent and catalyst command, and
weighed article identity. Each row includes the seed and input digests. These tests cover the
listed examples. They provide no physical observations or probability law for a new blend.

For a new blend, use a directory on the build SSD and choose a fresh output path for each report.
For example, with an existing `blend.toml` using `fchem.recipe.v1` and `entry_basis = "mass_g"`

```sh
run_dir=$(mktemp -d "$BUILD_SSD/scratch/melt.XXXXXXXX")
cargo run --locked -p fchem-formulation --example recipe -- blend.toml > "$run_dir/feed.json"
python3 -I -B "$D/melt_window.py" "$run_dir/feed.json" cards.json 299.15 303.15
cargo run --locked -p fchem-formulation --example recipe -- weighed blend.toml weighing.toml > "$run_dir/weighed.json"
python3 -I -B "$D/melt_window.py" "$run_dir/feed.json" cards.json 299.15 303.15 --weighed "$run_dir/weighed.json"
```

You can also start from `fchem`. Give `coexist.py window`, `exposure.py blend`, `cycles.py blend` or
`reversible.py --feed` the full JSON from `fchem formulate recipe`. Where a command offers `--weighed`
or `--empirical`, use `fchem formulate weighed` with the matching selection. Keep counts on
`--empirical`. The separate `--sample` input is an unweighted collection and cannot stand in for counts.

For example, run this synthetic window from the repository root with the staged `fchem` on your path.
The last two commands show how to use the same report with the historical ideal-liquid reader.

```sh
D=docs/delivery/BD-554
run_dir=$(mktemp -d "$BUILD_SSD/scratch/window.XXXXXXXX")
fchem formulate recipe docs/lab-notebook/melting/variant.toml --format json > "$run_dir/response.json"
python3 -IB "$D/coexist.py" window "$run_dir/response.json" "$D/counted/synthetic-cards.json" 282 334
python3 -IB "$D/issued.py" recipe "$run_dir/response.json" > "$run_dir/feed.json"
python3 -IB "$D/melt_window.py" "$run_dir/feed.json" "$D/counted/synthetic-cards.json" 282 334
```

[`issued.py`](issued.py) checks the staged response and command before passing the payload to the
thermal reader. It also accepts `weighed`, `empirical` or `recharge` in place of `recipe`. Use `-` for
up to 16 MiB on stdin. This checks consistency with the CLI contract. It cannot authenticate the
input files or establish physical validity. The original example programs still emit direct records.

Omit an optional input such as `--weighed`, `--sample` or `--activity` to use the default. If supplied, the
path must point to a JSON object with unique keys and finite numbers. An empty path or a file containing
only `null` causes a refusal. A field inside an object can still be null where the protocol allows it.

Use only intact, nonreacting, nonvolatile molecular ingredients with positive mass. Supply trusted compiler
reports. Before running a route, the reader rebuilds the gram totals and fractions for the feed
and each package from the commanded slots. It checks the recorded members and totals even if
the final operation pools all packages. A weighing must also agree with those groups and the
shared calibration. Regenerate inconsistent reports from the original recipe and balance record.
These checks cannot authenticate JSON or establish the applicability of the supplied pure properties.

* With no packages or route, assume one liquid. A single explicit mix of every slot works too.
* To model physically isolated cells, use one complete `premix` per package, such as
  `ops = ["premix A1+A2", "premix B1+B2"]` with the respective slots in packages A and B.
  To pool the material, append `"mix A:B"`. A missing or repeated input fails. Isolation, no migration
  and perfect mixing within each cell are assumptions. The compiler does not establish that seals work.
* Key `cards.json` by each slot's **ingredient.id**, including the prefix. Repeated identities
  in a mixed cell share a single chemical potential. Example of the shape with synthetic values

```json
{
  "replace-with-first-ingredient-id": {"g_mol": 100, "tm_K": 330, "fusion_J_mol": 20000},
  "replace-with-second-ingredient-id": {"g_mol": 140, "tm_K": 345, "fusion_J_mol": 32000}
}
```

`delta_cp_J_mol_K` optionally gives constant liquid minus solid heat capacity. Default zero.
The command and optional selected point report liquid mass fraction and enthalpy relative to an all-solid
reference at each temperature. `window_J_g` is the difference per gram of **entire feed**. Excludes solid
sensible heating, container mass and heat loss. A negative difference is possible for negative ΔCp.
An endpoint right on a eutectic or pure melt requires a phase fraction and the program refuses there.

## Reversible coatings

Run the synthetic example, then inspect the first interface cell and the uniform control.

```sh
python3 -IB "$D/reversible.py" "$D/reversible.json" |
  jq '.command | [.layered, .pooled_control][] | .cases[] |
      [.ineffective, .layers.interface.events_by_cell[0], .layers.body.min_index]'
```

The two bifunctional and tetrafunctional precursor inventories are split between a 22 g skin and an
88 g body over 0.1 m². The synthetic example gives three interface crossings at zero loss. Its pooled
control stays above threshold. Both use the same mass, geometry, boundary temperatures and contacts.
The example contains illustrative rate constants. Substituting a different chemical system requires
its own rates, functionality, thermal properties and equivalent masses.

For an issued recipe, omit `illustrative_g` from your study JSON. Use the two `ingredient.id` strings as
precursor IDs in A, B order. Each layer lists the corresponding two slot names, also in A, B order.
The first layer faces the front plate. Use an intact premix per layer, or a single homogeneous feed.
The model assumes all dispensed mass stays in the film. It refuses volatile feeds, incomplete premixes
and a final mix presented as separate layers.

```sh
python3 -IB "$D/reversible.py" study.json --feed feed.json
python3 -IB "$D/reversible.py" study.json --feed feed.json --weighed weighed.json
python3 -IB "$D/reversible.py" study.json --feed feed.json --sample joint.json
```

* `--weighed` takes a Rust support report including normalization, without a selected balance point.
  For each layer, two complete batches attain the low and high A/B mass ratios. At fixed calibration
  use opposing indication endpoints, then test the four calibration corners because the ratio is
  monotone or constant in offset divided by scale. Other indications stay at their midpoints.
  Each witness uses one shared calibration. These scenarios bound the mass ratio only.
* `--sample` uses the same sourced joint reports as `coexist.py`. The command stays separate from each
  draw. Each batch sets both the thickness and site concentrations. No probability law is inferred.
  Report identities are compared as provided. Their authenticity requires separate evidence.

Each precursor has a fixed number of sites per molecule and an equivalent mass in grams per mole of
sites. Each channel consumes one A and one B site. For extent `z_i` in mol/kg and total extent `z`,
the rate is `kf_i (a-z)(b-z) - kr_i z_i`. Use natural logs of Arrhenius prefactors in kg/(mol s)
and 1/s, and activation energies in kJ/mol. The model assumes elementary reversible channels with
constant prefactors, so the association heat is `Ef - Er` kJ/mol. The initial unreacted mixture ages
isothermally for `age_s`. The heat ledger starts after aging. During the run, reaction heat and
finite-volume conduction evolve together. No species cross the layer boundary.

The implicit solver uses analytic derivatives for both aging and the thermal program.
Each association rate responds to every channel consuming the same sites. The heat
equation uses those same derivatives, including their temperature dependence.
Both rate and derivative evaluations count toward the 50,000 limit per solve.

Plate rows give elapsed seconds, front K and rear K with linear interpolation. Contact resistances
use m² K/W. A null rear resistance insulates that side. At each knot, compare the sum of channel
extents with `equilibrium_total_mol_kg` at the same local temperature. The equilibrium comparison
leaves the evolving chemistry untouched. Every `ineffective` fraction removes that share of bonds
independently for branching only. This sensitivity leaves heat and reaction rates unchanged.

The reported index is `(1-loss) z sqrt((fA-1)(fB-1)/(a b))`. A value above one supports a gel in the
ideal random tree model. The layer gel mass fraction averages local gel fractions by mass. It cannot
establish connectivity across interfaces, tack, detachment, healing or mechanical strength.
Read `initially_above` alongside each local event list. Times start at the first plate knot. The solver
refines bracketed changes on its adaptive steps and the `probe_s` grid. Tangencies or shorter excursions
can escape detection. Repeat with smaller steps and more cells for critical comparisons.

### What survives bond exchange

Set `track_from_knot` to the zero-based plate row at which to start tracking bonds. It defaults to zero,
immediately after aging. Changing the reference leaves the reaction, conduction and heat ledger unchanged.
For each channel and cell, `surviving_mol_kg` starts at the reference extent and decays by
`exp(−∫ kr_i(T(t)) dt)`. Three-point Gauss quadrature uses the local temperature on every solver and probe
subinterval. A re-formed bond counts toward current connectivity only. This treats the first dissociation
as irreversible for tracking, even if the same partners later recombine.

```sh
python3 -IB "$D/reversible.py" "$D/reversible.json" |
  jq '.command.layered.cases[0].layers | map_values({
    first_cell_loss_s: .first_survivor_loss_interval_s_by_cell[0],
    current: .network_at_knots[2], surviving: .surviving_network_at_knots[2]})'
```

In the synthetic example the body stays above the branching threshold. At 2,952 s its current network has
about 0.301 mol of effective strands per kg. Restricting the calculation to unbroken bonds gives zero
effective strands. Individual bonds can still survive. These are local random-tree estimates. They do
not measure mechanical memory, stress relaxation, exchange between neighboring chains or peel force.

* `network_at_knots` uses all current bonds. `surviving_network_at_knots` uses just the reference bonds
  that have never broken. Entries before the reference are null for the latter. Both apply the same
  independent ineffective-bond fraction. The calculation assumes equivalent sites and random mixing
  within a cell, without loops or preferential bond lifetimes by network position.
* In each precursor family the number of paths to the infinite cluster is binomial given the site
  probability from the branching equations. A molecule with `m ≥ 3` such paths contributes one junction,
  `m/2` effective strands and `(m−2)/2` phantom strands. Layer averages use local mass weights.
  `min_cell_strand_mol_kg` reports the weakest cell. `min_cell_strand_ratio_to_reference` takes the minimum
  **after** dividing each cell by its own reference count. It is null before the reference and whenever
  any denominator is zero. Current counts can grow beyond the reference.
* `first_survivor_loss_interval_s_by_cell` gives the two adjacent numerical sample times around the
  first loss in the unbroken network. These are elapsed program seconds. A null interval with
  `above_at_reference` true means no loss during observation. With false, there was no initial network
  to lose. These intervals describe the numerical grid and carry no experimental uncertainty estimate.

### Coating pulse

Apply the [coating notebook](../../lab-notebook/coating-mechanics/RESULTS.md) decision rule
to a [synthetic film and plate program](pulse-study.json) with [explicit thresholds](pulse.json).
The front plate reaches 380 K and the back reaches 280 K. Both return to 298.15 K in 10 seconds.

```sh
D=docs/delivery/BD-554
python3 -IB "$D/reversible.py" "$D/pulse-study.json" --pulse "$D/pulse.json" --refine-by 2 |
  jq '{base: .pulse.first_shared_knot, fine: .refinement.refined.pulse.first_shared_knot,
       both: .refinement.joint.first_shared_knot,
       last: .refinement.joint.observations[-1].cases[0].command.layered}'
```

**The 10-cell result disappears at 20 cells.** Only the base grid finds a common recovery at
knot 6 (36,160 s). At zero loss the finer grid still has skin strands at 150 s. The weakest cell
alone would have suggested complete interruption. The same failure appears with 30 and 40 cells.

With `--refine-by 2`, `3` or `4`, the solver multiplies each layer's cell count and divides the
maximum time step and probe interval by that factor. It checks both grids against the combined
24-solve and 48,000-probe-interval limits before starting. Each grid may contain up to 48 cells.
`refinement.refined` contains the second run. `refinement.joint` lists changed conditions and requires
matching successes on **both** grids, including the same draw for each occurrence counted.
Agreement on two grids does not establish convergence. For example, ending the hold at 180 s and
shifting all later knots by 30 s gives a common result on 10 and 20 cells that fails on 30 cells.

The zero-based `interrupt_knot` must follow `track_from_knot` (default 0) and leave at least one
later observation. Both named layers must have strands in every cell at the reference. Every skin
cell must have zero strands at interruption. At each later knot, compare each cell with its own
reference. The example requires at least 50% current skin strands and at least 10% original body
strands in the weakest cells. Setting both minima to zero still requires positive strands throughout
both layers. A missing reference ratio stays null and cannot pass.

Every observation reports the command and each intact draw separately for every ineffective fraction.
`layered_only` means the layered film passes and its matched pooled control fails at that knot.
`first_shared_knot` requires one observation that works across the command, all draws and all losses.
Null means none of the sampled knots met that rule. Only `--empirical` supplies occurrence counts.
Its `empirical_fraction` excludes the command and counts whole draws separately at each loss and time.
Neither the observations nor the weights establish a population probability, strength, adhesion or tack.

#### Compare hold times

Supply absolute end times in seconds from program start. Each candidate changes only the duration of
the constant-temperature segment ending at `interrupt_knot`. Both plates must be steady during that
segment. The ramp down and all later observations move together.

```sh
python3 -IB "$D/reversible.py" "$D/pulse-study.json" --pulse "$D/pulse.json" --refine-by 2 \
  --hold-ends-s 150 180 200 |
  jq '{earliest, results: [.candidates[] | .refinement.joint | {interrupt_s, first_shared_knot}]}'
```

Only 180 s meets the joint rule here, at 36,190 s from program start. With `--refine-by 4`, none of
these three programs passes on both grids. These are illustrative settings, with no measured material
response implied.

* `candidates` retains each complete run, including any refinement and unsuccessful controls. Only
  the requested end times are run. The top-level `protocol` is the input template.
* `earliest` selects the first common observation in elapsed seconds for each comparison. Equal times
  favor the shorter hold. The search never combines passing conditions from different knots or programs.
* List 1–12 strictly increasing end times. All candidate runs together share the same solve and interval
  limits as a single study. A program must still fit in 86,400 s. Invalid requests return a typed refusal
  before integration.

#### Test the same decision on more grids

Use `--refine-by 2,3,4` to require the same observation on 10, 20, 30 and 40 cells. The factors apply
to the original grid. Supply distinct increasing integers from 2 through 4. In Python pass
`refine_by=[2, 3, 4]`. The solver checks total work first. Three holds × four grids × two layouts
use the full 24 solves before any additional weighing draws. The 48-cell and 48,000-interval limits
still apply. With two draws plus the command, one hold on four grids uses all 24 solves.

```sh
D=docs/delivery/BD-554
python3 -IB "$D/reversible.py" "$D/pulse-study.json" --pulse "$D/pulse.json" \
  --refine-by 2,3,4 --hold-ends-s 150 180 200 |
  jq '{earliest, last: [.candidates[] | .refinement.joint |
       {interrupt_s, cases: [.observations[-1].cases[] | {ineffective, film: .command.layered}]}]}'
```

A paired search with several hold times and grids runs in up to three processes.
For a single plate program the CLI uses two processes when the refined and base grids together
need at least six columns, counting both layouts for the command and each intact draw.
Add `--serial` to keep the calculation in one process and avoid extra worker startup and memory.
The Python function runs in one process by default. Each layout, batch and grid reuses its
identical preparation and the plate intervals before the variable hold. The full kinetic and
grid work limits still apply to every candidate. The report order is independent of worker timing.

With several factors, `refinement.levels[]` retains each `factor` and full `refined` run.
`refinement.joint` compares them with the base at each knot. In each paired case, `failures` lists
the factors and conditions that failed, with 1 denoting the base. An empty `changed` list can mean
all grids failed alike. `min_skin_recovery` and `min_body_retention` take the minimum across grids
for one layout, batch, loss and knot. A missing ratio makes that minimum null. Each control must
fail separately for a layered-only pass. One factor still gives the original two-grid report.

**Synthetic example, Estimated.** None of the three holds meets the common rule here. At 180 s
on 40 cells the skin still has strands at zero ineffective bonds. At 7% ineffective bonds the
weakest body cell retains only 8.24% at the last observation. These are separate scenarios.

#### Inspect a pulse offline

Add `--pulse-html` to print a self-contained page instead of JSON. Choose a batch, loss, pulse end
and observation to compare the layered and pooled histories. The overall decision always covers
every batch and loss. If a different case prevents a shared pass, use the button to jump to a
failing case at the same time. The page includes the entire downloadable report, including any supplied
sample labels and masses. Keep sensitive runs private. A refusal still emits JSON and exits 2.

One follow-up calculation changes only the assumed thermal resistance at the interface, including
in the pooled control. From the repository root, with `D` set as above, write a fresh example to scratch.

```sh
work=$(mktemp -d "${BUILD_SSD:?}/scratch/coating.XXXXXXXX")
jq '.layers[1].resistance_before = 0.001' "$D/pulse-study.json" > "$work/contact.json"
python3 -IB "$D/reversible.py" "$work/contact.json" --pulse "$D/pulse.json" \
  --refine-by 2,3,4 --hold-ends-s 150 180 200 --pulse-html > "$work/pulse.html"
```

The 0.001 m² K/W assumption is one fifth of the film's bulk thermal resistance. With the original
masses, the 180 and 200 s settings meet the rule at the last observation. The earlier one finishes
at 36,190 s. Changing the body mesh from 8 to 10 cells and repeating on 12, 24, 36 and 48 total
cells gives the same choices. **Moving 1 g from skin B to skin A defeats the 180 s choice.** Even
with the added resistance the skin retains strands at zero loss on all four original grids.
The resistance was chosen after inspecting the first failures. No suitable physical interface,
manufacturing tolerance, adhesion, tack or strength has been demonstrated.

#### Locate the cells that changed the decision

Add `--pulse-cells` to the JSON or HTML command. In the page, choose the grid and layout under
**Through the film**. The table uses cell centres measured from the front plate, including the
thickness of any layers outside the two being scored. It shows temperature and strand counts at
interruption, then the fraction at the chosen observation relative to each cell's own reference.
The skin includes replacement strands. The body includes only unbroken strands.

```sh
python3 -IB "$D/reversible.py" "$D/pulse-study.json" --pulse "$D/pulse.json" \
  --refine-by 2,3,4 --hold-ends-s 180 --pulse-cells --pulse-html > "$work/through-film.html"
```

At 180 s in the original 40-cell calculation, only the skin cell centred at 187.5 µm retains strands
at zero loss. Its estimated temperature is 361.24 K. Select 7% loss and the last observation. The
first body cell, at 212.5 µm, retains 8.24% of its reference strands. These depths locate the two
numerical failures on this grid. They do not establish a physical transition depth.

For JSON use `cell_depth_um` and `knots[].temperature_K` on the chosen layout. Add each layer's
`first_cell` to the zero-based local index. The local arrays `strand_mol_kg_by_cell` and
`strand_ratio_to_reference_by_cell` appear in the skin's `network_at_knots` and the body's
`surviving_network_at_knots`. Before tracking starts, surviving rows are null. A ratio is null
before the reference or when the reference cell has no strands. No additional solve is needed.

### Conditional frozen shear

An optional `dry_response` object maps requested layer names to cards. Each card needs these fields.

| Fields | Meaning |
|---|---|
| `precursors`, `mass_fraction_A` | The two complete precursor records in study order and the dry A mass fraction. All feed mass must remain in the layer. |
| `origin`, `phase`, `method`, `source` | Require `measured`, `homogeneous_dry`, the Tg method and the measurement source. |
| `tg_K`, `conversion_A`, `margin_K` | Measured [low, high] Tg, covered [low, high] A conversion, and a positive temperature margin. |
| `dry_kg_m3`, `density_source` | Independently specified dry reference density and its source. Identify assumptions explicitly. |

At each knot, every cell in the layer must lie within the declared chemical conversion range before
thinning and strictly above the upper Tg plus margin. Each weighing and pooled control is checked again.
An unmatched card or failed thermal premise returns `FCHEM-RUNG-PLATEAU-PREMISE` in
`frozen_shear_at_knots` while preserving the network. Malformed input fails the study. With no card
the shear field is absent. The program checks declarations and cannot authenticate the measurements.

Conditional on those premises, the two local shear scales in Pa are the current strand and phantom
amounts times dry density times RT (§15.2–3). They assume frozen topology on the observation timescale.
These **Estimated** values omit entanglement, frequency dependence, multiphase response and interfaces.
They cannot establish a film modulus, tensile strength or tack. Use a matched temperature and frequency
sweep on the prepared material to test the assumptions.

## What changes with weighing uncertainty

The support is a box of net readings with one shared positive scale and one shared additive offset.
For each of `weighed.min` and `weighed.max`, append the **array elements** of `recipe_args` as individual
arguments to the same Rust `recipe weighed` invocation. Pass the resulting JSON back via `--weighed`.
The tool checks its exact rational balance and returns `selected` for that point. A point report does
not request optimization. These witnesses describe possible weighings, without assigning likelihoods.

For a whole-article checkpoint, both replay commands include `--article-reading` at the lower
supported indication. The same scale and offset apply to the feed and the final weighing.
This calculation still reports heat per gram of dispensed feed. For a finished article, the
[contact model](counted/README.md#using-the-finished-weighing) uses each slot's retained mass.

For constant fusion heat the ideal liquid saturation is
`s_i = exp[ΔH_i/R (1/Tm_i − 1/T)]`. For constant ΔCp integrate the same differential relation with
`ΔH_i(T) = ΔH_i(Tm_i) + ΔCp_i (T − Tm_i)`. The liquid inventory satisfies
`L = Σ min(n_i, s_i L)` in moles. Below the eutectic the stable solution is zero.
Otherwise the point solver removes supersaturated species from the fully dissolved set until the
remaining liquid closes. Each pure solid competes with one homogeneous ideal liquid.

The separate optimizer enumerates consistent solid sets at both endpoints. In a region with residual
crystals S, `L = Σ(i outside S) n_i / (1 − Σ(i in S) s_i)`. At fixed temperatures each region and
its enthalpy are linear in component inventories. With `u = offset / scale`, normalize the vector
`reading_i + u` by its total, carrying both the reciprocal total and the scaled offset through one
linear program. The same realization drives **both temperatures and every cell**. A phase boundary can
cut through the interior of the weighing box. Original box corners alone can miss a maximum.

Within a cell, repeated slots for one species enter only through their sum. Moving each reading the
same fraction of the way from its lower to its upper limit realizes every possible sum. Each slot
still gets its own copy of the common offset. Different cells keep separate inventories.

The optimizer holds the numerical saturation and fusion values fixed and uses rational arithmetic
on those coefficients and the balance bounds. It excludes a region only when an inequality fails
even on a larger box, or when a nonnegative sum of inequalities would force a nonnegative quantity
below zero. For both extrema it checks feasible weights and matching dual bounds against the original
inequalities. An unresolved region withholds the entire range. The limits are ten components summed
across cells, 4096 paired regions and 50,000 simplex pivots shared across the search.

`window_J_g` gives the model extremum. `replay_J_g` comes from the point solver using the supplied
`recipe_args`. Interior readings may be shortened for replay, so the last digits can differ.
The tool checks the reconstructed mass fractions and heat before returning either witness.
Saturation, replay and display still use floating point. These estimates do not enclose property
or model error. The model excludes solid solutions, compound crystals, hysteresis and kinetics.

## How much crystal could we identify?

The original [adipic–sebacic test](../../lab-notebook/thermal-memory/extension/ACTIVITY.md) chooses the
midpoint between proposed eutectic compositions to maximize separation in mole fraction. If an assay
needs enough crystal to identify, we can instead maximize the smaller residual solid mass. These
estimates take the limit from just above **each diagram's own eutectic temperature**.

| Adipic mole fraction | Adipic mass fraction | Adipic crystal under the two models | Sebacic crystal under the abstract's diagram |
|---:|---:|---:|---:|
| 0.45545 | 0.37670 | 8.03–9.78% | 13.04% |
| 0.46937 | 0.38993 | 9.98–11.69% | 9.98% |

Masses are percentages of the whole sample. At the second feed the ideal and group models predict
last-crystal temperatures of 397.98 K and 399.91 K respectively. These are post-reveal calculations.
Neither composition has an independent equilibrium phase assay here. Recoverable crystal mass,
the detection threshold and how far above the transition a sample can be held remain unknown.

By [mass balance on a tie line](https://www.princeton.edu/~maelabs/mae324/09/09mae_27.htm),
let L and H be the nearest proposed **mass** fractions of adipic acid in the two eutectic liquids,
L < H. For feed fraction w with absolute error at most e, the limiting lower bounds are
(w − e − L)/(1 − L) for pure adipic crystal and (H − w − e)/H for pure sebacic crystal.
One rises as the other falls. Their intersection maximizes the smaller bound. If H − L ≤ 2e,
weighing uncertainty alone prevents a guaranteed contrast. The table uses e = 0 and nominal molar
masses. The spread of model switches is not an experimental uncertainty interval.

The low-switch range covers the ideal and original UNIFAC calculations. The high switch uses the
[Wang and Hu abstract](https://trc.nist.gov/ThermoML/10.1021/acs.jced.6b00628.html) at face value.
The [Garkushin diagram on p. 116](https://butlerov.com/files/reports/2015/vol42/6/115/115-116.pdf#page=2)
labels the sebacic branch on the low-adipic side. The markers bracketing the proposed feeds are near
30 and 46.3 mass percent adipic acid, outside the disputed interval of about 32.23–43.32 mass percent.
The study reports seven compositions and heating at 8 K/min. Interpolating the drawn curve cannot
supply an independently measured solid identity.

For the separate C8/C10 discrepancy, [ThermoML data block 29](https://trc.nist.gov/ThermoML/10.1021/acs.jced.6b00628.json)
labels the structured entry a direct DTA eutectic temperature and lists liquid and both crystals.
Its uncertainty is compiler-evaluated. The abstract mentions both measurement and correlation
without attributing the individual value to either. Blocks 30 and 31 are separate liquidus series.
The original paper's table and method notes are still needed to resolve the discrepancy.

To run the comparison using the [private archive](../../lab-notebook/thermal-memory/extension/ACTIVITY.md#replay),
set `DIACID_DIR` to its absolute path. Use `--mass-fraction-error 0.005` for a half percentage point of
weighing uncertainty, or `--audit` to include all the original scores.

```sh
design="$PWD/docs/delivery/BD-554/diacid_design.py"
(cd "${DIACID_DIR:?}" && python3 -IB -Werror "$design")
```

The standalone `eutectic_contrast` operation takes two disjoint ranges of first-species **liquid mole
fraction** at the proposed eutectics. Supply the absolute feed **mass fraction** error if known.
Optional `target_x_first` evaluates another feed. If its error band reaches a proposed eutectic,
the `target` field reports a refusal while a separating `maximin` feed remains available.
To reproduce the comparison, pipe this request to
`python3 -IB docs/delivery/BD-554/thermal.py -`.

```json
{"operation":"eutectic_contrast","inputs":{
  "pair":["adipic","sebacic"],"pressure_Pa":100000,
  "molar_mass_g_mol":{"adipic":146.142,"sebacic":202.25},
  "low_x_first":[0.3824541600403919,0.3969065726117478],"high_x_first":[0.514,0.514],
  "mass_fraction_error":0,"target_x_first":0.4554532863058739
}}
```

## Test a nonideal liquid separately

`liquidus.py` predicts the **last** crystal to disappear on equilibrium heating. It also accepts a
composition without a recipe. Example input for `python3 -I -B "$D/liquidus.py" input.json`

```json
{"x":[0.2,0.8],"tm_K":[330,345],"fusion_J_mol":[20000,32000],"bracket_K":[200,400]}
```

Optional `activity` in that JSON supplies original UNIFAC. Give `counts` as one subgroup-count object per
component in order, `subgroups` as a map from subgroup name to `[main_group_name, R, Q]`, and
`interaction_K` as nested maps from main group to every other main group, in **both** directions.
Use string group names. For the recipe command, pass `--activity groups.json` with the same three fields
and `bracket_K`, but key `counts` by ingredient ID. The group assignment and rights to use
[the interaction parameters](https://www.ddbst.com/published-parameters-unifac.html) are the caller's
responsibility. No parameter table is bundled.

The solver zeros the largest solid driving force `ln(x_i γ_i) + ΔH_i/R (1/T − 1/Tm_i)` by bisection.
Use a bracket with one transition and no liquid demixing. The solver does not verify global stability.
Values are conditional on the pure crystals and constant fusion heats. The optional `last_solid`
comparison leaves ideal window heat unchanged. A nonideal heat curve also needs phase partitioning
and mixing enthalpy. Never infer useful cooling, recharge or cycle life from the last-solid temperature.

For solids that transform on heating, use [`thermal.py` with `transition_liquidus`](LIPID.md#run-the-crystal-calculation).
It passes the full stable-crystal contribution into the same solver. Earlier trials pin the bytes of `liquidus.py`.

## Account for nonideal mixing

Use the same JSON for `python3 -I -B "$D/mixing.py" liquid.json` and
`python3 -I -B "$D/coexist.py" split liquid.json`. This synthetic symmetric example separates into
two liquids. Give the two directions zero interaction instead for a homogeneous control.

```json
{
  "x": [0.35, 0.65],
  "temperature_K": 300,
  "activity": {
    "model": "original",
    "counts": [{"u": 1}, {"v": 1}],
    "subgroups": {"u": ["A", 1, 2], "v": ["B", 1, 2]},
    "interaction_K": {"A": {"B": 600}, "B": {"A": 600}}
  }
}
```

Use a consistent group decomposition and parameter family. For `"model": "dortmund"` use
[modified UNIFAC groups](https://www.ddbst.com/PublishedParametersUNIFACDO.html) and replace each
directed scalar with `[A, B, C]` in K, dimensionless and inverse K. The interaction factor is
`exp(−A/T − B − CT)`. A missing pair refuses. These are empirical interactions and omit pressure dependence.

For the specified homogeneous phase, `mixing.py` returns molar excess G, H and Cp. The surface sums in
the residual free energy have temperature derivatives determined by the weighted mean and variance
of `A − C T²`. Subtract each pure-component reference at the same temperature. This implements
`Hᴱ = Gᴱ − T ∂Gᴱ/∂T` and `Cpᴱ = ∂Hᴱ/∂T` at fixed composition. Cp here excludes changes in phase amounts.
The `split` command minimizes free energy at the supplied binary feed, with only liquids allowed.

## Two-feed surface trial

From the repository root run `python3 -IB docs/delivery/BD-554/surface_trial.py compare`. This uses only
public files. It repeats the [ranking rule](../../lab-notebook/surface/PROTOCOL.md) on all 161 paths for
each of five forecasts, then attaches the archived outcomes. They selected four distinct paths. All missed.
The revised feed pair came from a later search over 4,967 pairs using the revealed data.

The revised calculation keeps linear, cubic and residual-corrected estimates separate from the
uncalibrated model, which misses both requirements. Across the 41 ratios, the outer limits of the three
interpolators leave room for only **±0.346 mN/m** and **±1.000 kg/m³** of additional opposing error
at different points. A spread can increase by twice the per-point error. These are approximate
sensitivity limits. The historical worst interpolation error, 1.42 mN/m, exceeds the tension margin.
The lowest tension estimate is at 55% feed B and the highest density estimate at 72.5%. Both fall
between the planned quarter points. The extra readings test the estimates at those two ratios only.

### Score a separately held panel

Keep plans, observations and results outside Git. The full historical forecast supplies the actual
control compositions. The public forecast omits them. A custodian chooses the study ID, seed, source
and quality limits before seeing observations. This example illustrates the input format. Its limits
do not specify instrument performance.

```json
{"study":"illustrative","seed":"example","source":"illustrative limits","extend_grid":true,
 "mass_closure_g":0.02,"component_error_g":0.02,"mass_change_g":0.02,"temperature_error_K":0.1}
```

Save this as `settings.json` in a fresh private directory. Set `FORECAST` to the complete original
`forecast.json`. From the repository root, with `PANEL` pointing to the private directory, run

```sh
cmd="$PWD/docs/delivery/BD-554/surface_trial.py"
cd "${PANEL:?}"
python3 -IB "$cmd" plan settings.json "${FORECAST:?}" > plan.json
python3 -IB "$cmd" sheet settings.json "$FORECAST" > blank.json
```

Keep the plan and its `commitment` separately before acquiring data. Use a fresh, private seed for
each study. A change in settings, source forecast or design changes the sample codes. The blank
sheet omits the assignment key. Someone with the settings and forecast can reconstruct it.
The five revised mass fractions, independent direct midpoint and four original compositions for each
of the two Butler routes take three independently identified batches apiece, 42 in all. Setting
`extend_grid` adds six batches, scored separately. The original interior controls are the archived
compositions near each line. Replacing them by linearly interpolated points would change the experiment.

Fill a copy of the sheet in the assigned order. Set `origin` to `illustrative` or `reported`, record the
source and a distinct batch identifier per row. Each pair is [reading, positive absolute uncertainty]
in the indicated units. Include component masses on the 100 g basis, specimen masses and temperatures
before and after the observation, equilibrium Wilhelmy-plate tension and density at 298.15 K.
Use the separately retained digest as `COMMITMENT` when running

```sh
python3 -IB "$cmd" score settings.json "$FORECAST" "${COMMITMENT:?}" observations.json
```

The calculator reconstructs the plan from the original inputs and code. A changed commitment, missing
row or reused batch ID stops scoring. It checks component targets, total mass against both 100 g and
the starting mass, mass drift and both temperatures over the supplied bounds. A quality failure keeps
the observation visible and leaves the affected comparison unresolved.

Every tension must lie in 28–32 mN/m and the extreme point means must differ by at most 2 mN/m.
For the revised path, density means must also span at most 10 kg/m³. The direct midpoint is a separate
comparison. The calculation reports whether all, none or some combinations inside the uncertainty boxes
meet the limits. It assumes no statistical independence and does not divide away shared errors.
`exact_worst_margins` preserves signed rational distances to the limits when rounded displays
coincide. A negative distance rules out a robust pass. The data can still be inconclusive.
These are conditional screens. The digest cannot prove blinding, instrument calibration or batch
independence. A result gives no evidence about an unsampled interval, dynamic wetting or printing.

## Liquid response

Use [liquid_response.py](liquid_response.py) for density, acoustic delay, impedance and sodium
D-line refractive index of one homogeneous liquid. This [example](liquid_response.json) has synthetic
inputs. [Measured-system results and limits](../../lab-notebook/liquid-response/RESULTS.md)
cover 15 publications. All estimates are off-graph and carry no grant.

```sh
D=docs/delivery/BD-554
python3 -IB "$D/liquid_response.py" "$D/liquid_response.json"
```

Use the same pressure, temperature and measurement protocol for all inputs to a state. Supply stable
chemical identifiers, molecular mass in kg/mol and density `rho` in kg/m³. The optional speed `c`
in m/s and index `n` must be present throughout if used. Set frequency_MHz when known. Provide all
mole fractions in `x`, including zero fractions. A binary sample's `x` is the mole fraction of its
**first** identifier. Supply only interior samples. The pure cards define the two endpoints.

- Use `interpolation="reduced"` for a sparse curve. One measured binary point fixes a constant
  departure coefficient after dividing by x(1−x). Additional points allow asymmetric response.
  The default `linear` interpolates the actual molar departures between controls and the pure limits.
- Try `interpolation="volume_reduced"` for components of very different molar volume. Divide
  the departure per ideal volume by the product of the ideal volume fractions and interpolate in
  volume fraction. The input fractions remain **mole fractions**. Use the original pure volumes
  to define the coordinate even when transferring the fitted departures to another temperature.
- For each active pair supply an experimental curve. The default `rule="kohler"` projects onto
  the pair at its normalized mole ratio. Use `muggianu` as an alternative or `additive` with
  `pairs=[]` for the pure-only reference. A missing active pair otherwise causes a refusal.
- A `target` object with `temperature_K` and new pure `components` tests a temperature change.
  It holds the molar departures fixed, with unchanged identities, masses, pressure and frequency.
  This approximation must be checked for the particular temperature interval.

The model cannot infer phase stability, reactions, uncertainty bounds or safety. The 10 mm delay
is a one-way calculation at the reported speed. It ignores attenuation and dispersion.

### Ternary and acoustic corrections

These [three prediction tests](../../lab-notebook/ternary-response/RESULTS.md) compare corrections on
published mixtures. Both commands below use synthetic inputs and produce Estimated outputs.

```sh
D=docs/delivery/BD-554
python3 -IB "$D/ternary_response.py" "$D/ternary_response.json"
python3 -IB "$D/acoustic_transfer.py" "$D/acoustic_transfer.json"
```

[Ternary response](ternary_response.py) takes a complete three-component `reference`, all three
binary curves, a requested composition `x` and one or three measured `anchors`. Supply their
`observed` fields in the pure-card units. One point fixes a constant reduced ternary departure.
Three non-collinear points fit an affine one. The product of all three mole fractions forces the
correction to zero on each edge. An optional `target` must contain a complete state including its
own binary curves. This transfers only the ternary correction. Negative weights indicate extrapolation.
`weight_l1` measures amplification of molar residual errors and gives no confidence interval.

[Acoustic transfer](acoustic_transfer.py) takes the ordinary liquid input with a required `target`
and sound speeds throughout. It updates the pure-volume-weighted speed at the new temperature and
holds the ratio of modeled to volume-weighted speed fixed at each composition. Volume and refraction
departures remain fixed. Both the speed ratio and volume coordinate are optional modeling choices.
On acetic acid and water the volume coordinate missed six speed targets out of thirty.

## Allow mixed crystals

Run a phase diagram directly from pure-component cards. Each fraction is the mole fraction of the
**first** ingredient in each pair. For the same model on an issued recipe, pass its pair file to
`coexist.py window`, `exposure.py blend` or `cycles.py blend`. No recipe is required for the diagram.

```sh
D=docs/delivery/BD-554
C="$D/counted"
python3 -IB "$D/coexist.py" diagram "$C/synthetic-cards.json" "$C/regular.json" 270 345 0 .1 .25 .5 .75 .9 1
python3 -IB "$D/coexist.py" window "$C/recipe.json" "$C/synthetic-cards.json" 270 345 --activity "$C/regular.json"
python3 -IB "$D/cycles.py" blend "$C/recipe.json" "$C/synthetic-cards.json" "$C/article.json" \
  "$C/protocol.json" --activity "$C/regular.json" --freeze-shift-K 4 \
  --relaxation docs/lab-notebook/cooling-rate/rates.json --empirical "$C/observations.json"
```

In the first [illustrative pair](counted/regular.json) at equal moles, melting starts at 293.78 K and
finishes at 300.94 K. The jump at onset is 123.45 J/g. Each diagram gives `solidus_K`, `liquidus_K` and
`onset_jump_J_g`. A continuous onset has zero jump. A null means the boundary lies outside the requested
window. For a recipe, see `transitions_in_window` on the command and each joint selection. The phase
lists give mole shares and compositions. The liquid fraction and available heat use mass.

The regular model adds RT Σ xᵢ ln(xᵢ) + Ω x₁x₂ to each phase's pure molar Gibbs energies.
The enthalpy contribution is Ω x₁x₂ for temperature-independent Ω. The [solver](regular.py) finds
supporting lines for the stable compositions of both phases, including a common tangent between
two solid solutions. See [MIT's notes on miscibility gaps](https://ocw.mit.edu/courses/10-626-electrochemical-energy-systems-spring-2014/44f585f1fafca125ca338f3d72560a08_MIT10_626S14_S11lec38.pdf).
It tracks where the crystal-only and liquid-only states lose stability. The heating chart inserts
both boundaries and represents an invariant heat jump at one temperature. The remaining curve uses
the requested grid. An endpoint with an unknown phase fraction refuses.

The [phase-curve calculator](../../lab-notebook/thermal-memory/extension/LATTICES.md#calculator)
uses the same supporting lines to compare competing lattices. Near a pure endpoint the minor
fraction m can still affect which crystal wins even when 1 − m rounds to one. The solver uses
`log1p(-m)` and evaluates the mixing energy at the computed composition. The
[numerical tests](test_thermal_lattices.py) include a liquid with 10 mol% A and two lattices
with identical pure functions. Raising one mixing penalty from 25,000 J/mol by one part in
10¹² must leave the cheaper lattice among the candidates. Multiple candidates can remain
unresolved. Fractions below the representable range still require higher precision.

Supply a nonempty source and one explicit pair per distinct binary, keyed by ingredient IDs in either
order. Both `solid_J_mol` and `liquid_J_mol` are required, even for zero. Zero means ideal mixing in
that phase. Omitting the activity file keeps the original pure-crystal model. A single active ingredient
in a compartment follows its pure melting curve. A ternary compartment, a nonconvex regular liquid,
an unresolved narrow interval or insufficient fusion heat to exclude re-entry is outside this solver.
It also omits polymorphs, distinct compounds and nucleation kinetics. All outputs remain **Estimated**.

**Why it matters for cooling.** On the five synthetic batch selections above, using the indicated
interaction energies changes mean front heat transfer from 13.816 to 11.900 kJ/m² on first contact
and from 8.800 to 11.765 kJ/m² on second contact. All five selections give this direction of change
at the original resolution and with 2× and 4× as many cells in both bodies and correspondingly
smaller time and temperature steps. These are sensitivity cases. Selecting a model requires phase
and calorimetry data for the actual blends.

**Can mixed crystals explain the [polyol miss](../../lab-notebook/pressure/RESULTS.md)?**
With an ideal liquid, a supporting line of the stable solids cannot exceed the pure solid values at
either end. Below the pure-crystal eutectic the liquid curve lies above that line everywhere. Solid
mixing alone therefore cannot explain an earlier onset under these assumptions.

In a post-reveal check we used the original pure inputs and swept solid Ω over 0, 3, 8, 14, 24 and
34 kJ/mol, and liquid Ω over −3, 0 and 3 kJ/mol. At 27.5 mol% erythritol, none of the six ideal-liquid
cases started melting below 84.92 °C. Holding solid Ω at 14 kJ/mol and changing liquid Ω from 0 to
−3 kJ/mol moved the estimated onset from 85.18 to 79.10 °C. The last-solid MAE across the same 15
[published figure markers](https://doi.org/10.1016/j.solmat.2017.08.005) worsened from 1.38 to
3.25 K. These trial parameters have no measured support. Independent liquid activity and solid
composition measurements would distinguish the hypotheses.

## Compare two arrangements of the same material

[two_cell.toml](two_cell.toml) is an illustrative 100 g feed. The cooler package combines decanoic and
dodecanoic acids. The warmer package adds octadecanoic acid to a different ratio of the same two acids.
Compile it as above. As a control, compile a separate copy with `"mix A:B"` appended to `ops`.
Use each resulting feed report in both windows. Supply your own pure cards and activity file keyed by
ingredient ID. Omit `--activity` to cross-check the ideal calculation.

```sh
python3 -I -B "$D/coexist.py" window feed.json cards.json 292.15 294.15 --activity groups.json
python3 -I -B "$D/coexist.py" window feed.json cards.json 300.15 302.15 --activity groups.json
```

Here `groups.json` is the activity object with an explicit model and `counts` mapped by ingredient ID.
Each saturated straight-chain acid with n carbons has one CH3, n−2 CH2 and one COOH. The two cells
share the same pure cards. Temperatures and recipes are design choices. No DSC evidence for these blends
is supplied. Compare the integrated heat in each window by measuring the separated and pooled blends
with matching scan histories. A transition shifted by even half a kelvin can change the ranking.

[two_cell_shifted.toml](two_cell_shifted.toml) tests a different allocation and a larger fraction of
dodecanoic acid in the warm package. Evaluate the same two windows with both endpoints moved together
by −0.5, −0.25, 0, +0.25 and +0.5 K. For a sensitive control, move 0.025 g from B_dodecanoic to B_decanoic
while holding the package mass fixed. When crystals of both other ingredients remain, all dodecanoic
acid in B is liquid. Its amount then sets the liquid inventory through the equilibrium mole fraction.
This is a testable modeling assumption. [Kant et al., Table 2](https://doi.org/10.1016/j.egyr.2016.10.002)
report experiments on the same three acids at other compositions. [Zhou et al., Tables 2 and 6](https://www.mdpi.com/1996-1944/19/2/356)
calculate this system but test a different ternary mixture containing myristic acid. Neither example
establishes novelty or performance. See the [calorimetry check](#ternary-calorimetry-check) before
using a calculated chart to rank materials.

For each cell the liquid free energy per mole relative to pure crystals is
`RT Σ xᵢ(ln xᵢ − ln sᵢ) + Gᴱ`. Its enthalpy on the same basis is `Σ xᵢ ΔHᵢ(T) + Hᴱ`.
The solver minimizes free energy subject to component conservation, using a lower convex chain for
binaries and linear programming for ternaries. The two endpoint assemblies are solved separately.
Liquid vertices on the same finely divided surface can appear as adjacent entries in `phases`.
Count them as numerical weights. They do not establish physically distinct liquids.

Two starting grids refine around competitive phases. A mismatch over 0.05 J/g in enthalpy,
0.0005 in liquid mass fraction or 0.001 J/mol in free energy refuses. The code also checks whether
alternative phase amounts on the supporting plane could change the answer appreciably. These checks
can miss narrow phase regions. No global error bound, solid solutions, compound crystals, heat transfer,
crystallization delay, or evidence of stable cycling is provided. At most eight cells with one to three
distinct components each. The mass denominator excludes shell, carrier and foam.

To replay joint weighings, pass `--sample sample.json` with a nonempty `source`, `origin` equal to
`illustrative` or `batch_record`, a `weighing_record_blake3` and a `reports` array of 1–64 complete
`recipe weighed` reports. Use `--balance-point SCALE OFFSET_G ROW_SOURCE` and one
`--feed-reading SLOT INDICATED_G` per slot in each invocation. Give every row a distinct source.
All reports must describe the same weighing support and recipe. The sample mean and range summarize
only these rows. Use independently sourced joint samples for empirical comparisons. Synthetic stresses
and optimized extremes cannot establish population frequencies or measurement uncertainty.

## Search a composition grid

Run `python3 -I -B "$D/screen.py" search.json`. This synthetic example uses 100 mass parts.
The second component varies from 5 through 80 parts. The first takes the balance.

```json
{
  "components": ["a", "b"],
  "scenarios": [{
    "a": {"g_mol": 100, "tm_K": 330, "fusion_J_mol": 20000},
    "b": {"g_mol": 140, "tm_K": 345, "fusion_J_mol": 32000}
  }],
  "window_K": [303, 320],
  "parts": 100,
  "bounds": [[5, 80]],
  "tolerance_parts": 1,
  "shifts_K": [-0.5, 0, 0.5]
}
```

For a ternary add a third key and a second inclusive integer interval. Each scenario is a complete
card map. For tolerance `d` the screen checks **every integer offset** from −d through d, jointly
for all minor components. Total mass stays fixed. Each shift moves both endpoints together.
The earlier three-point sample can miss a minimum for d > 1. In the [interior regression](test_screen.py)
1, 11 and 21 parts give a minimum of 4.28 J/g, while 6 parts gives just 2.20 J/g.

The default objective maximizes the minimum equilibrium J/g of active material. List the phase models
with repeated `--activity` options. Use `ideal` for separate pure crystals and an ideal liquid (the default),
or supply [regular pair parameters](#allow-mixed-crystals) for a binary. Each requested model runs
against every card map and shift. Indices start at zero in input order. A tie goes to the lexicographically
first commanded minor vector. A failed case stops the comparison. This finite search establishes
neither a probability nor a continuous bound. Check the chosen command separately with calorimetry.

### Select for repeated contact

This example uses **invented properties** for two ingredient IDs from the counted example. The search
considers one uniform premix in the same fixed article geometry, at the same loading, for all commands.
It also tries each ingredient alone. The output is an estimate with no recipe or measurement identity.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
D=docs/delivery/BD-554
C="$D/counted"
python3 -IB -Werror "$D/screen.py" "$C/screen.json" --activity ideal --activity "$C/regular.json" \
  --contact "$C/article.json" "$C/protocol.json" --freeze-shift-K 0 --freeze-shift-K 4 \
  --relaxation docs/lab-notebook/cooling-rate/rates.json --include-instant
```

The [input](counted/screen.json) spans 13 commands from 2 through 14 minor parts out of 50, with ±1 part
dispensing tolerance. The [protocol](counted/protocol.json) uses two 300 s contacts with 1,800 s rest.
Each use scores the cumulative heat entering the front face minus that of a matched sensible-only
article. Each simulation preserves its own thermal and phase history between uses. The score is the
**smallest** increment across all uses, compositions, cards, temperatures, models, freezing shifts
and requested rate assumptions. The screen chooses the command with the largest such score.

- `limiting_contact` identifies one complete history and its weakest use (numbered from 1).
  `limiting_parts` at the top level refers to the separate equilibrium minimum for the selected command.
- `equilibrium_choice` selects on equilibrium heat alone. When both models are requested,
  `ideal_choice` selects on ideal heat alone. Both alternatives are then scored under every requested stress.
- `pure_controls` holds exact single-component references at the same loading, with no minor dosing error.
  `margin_over_controls_J_m2` subtracts the larger of zero and the best pure score from the selected
  blend score. This is a difference of minima. The two limiting cases can differ.
- `minimum_paired_margin_J_m2` compares heat transfers on the **same use** under the same conditions.
  See [the paired search](#does-the-blend-beat-the-controls-under-the-same-conditions) for an example
  where the two margins have opposite signs.
- With no relaxation file, only instantaneous transitions run. With a file, the default score uses
  the supplied rates. Add `--include-instant` to test both. A zero-capacity chart contributes zero gain.
  An unresolved final observation, ambiguous endpoint or decreasing transition chart stops the search.
  The last case needs a heat-capacity model for the individual phases.

**Result.** Keep the first ingredient alone for this simulated duty. In the [saved run](../../lab-notebook/cooling-rate/screen.json),
the ideal and two-model equilibrium choices both use 36 + 14 parts. At 37 + 13 actual parts, with ideal
mixing, 4 K freezing shift and instantaneous response, the excess uptake falls from 11.366 kJ/m² on use 1
to effectively zero on use 2. With finite rates alone its minimum is 2.99 J/m². Switching to 48 + 2
parts reduces the two-model equilibrium minimum from 172.07 to 171.43 J/g but improves repeat use.
The neat first ingredient still wins. The second alone gives zero increment.

| Grid factor | Best blend (48 + 2) | Equilibrium choice (36 + 14) | Pure first ingredient |
|---:|---:|---:|---:|
| 1 | 6,021.6 | < 0.001 | 6,266.4 |
| 2 | 6,048.4 | < 0.001 | 6,291.5 |
| 3 | 6,055.9 | < 0.001 | 6,297.4 |
| 4, fixed commands only | 6,059.1 | < 0.001 | 6,300.1 |

All entries are minimum incremental J/m². Multiply article and probe cell counts by the grid factor
and divide `grid_K`, `step_s` and `rest_step_s` by it. The full fourfold grid exceeded the work cap.
That row checks only `bounds` of `[[2,2]]` and `[[14,14]]` with the same tolerance. The search covers
no variation in conductivity, retained loading or conditioning history outside the stated inputs.
Measured melting and freezing curves and matched repeated contacts would test this ranking.

### Does the blend beat the controls under the same conditions?

In the synthetic example below, both temperatures can shift down by 5 K. The pure first ingredient
then has a melting point above the hot probe temperature. Its minimum extra uptake is zero. A blend
that performs well in the colder test can still lose to that ingredient at the original temperatures.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
D=docs/delivery/BD-554
C="$D/counted"
python3 -IB -Werror "$D/screen.py" "$C/screen.json" --contact "$C/article.json" "$C/protocol.json" \
  --shift-K 0 --shift-K -5 --freeze-shift-K 0 --freeze-shift-K 4 \
  --relaxation docs/lab-notebook/cooling-rate/rates.json --include-instant
```

| Command in mass parts | Smallest gain over sensible (J/m²) | Smallest paired margin (J/m²) |
|---|---:|---:|
| 45 + 5, original objective | 3,605 | −2,661 |
| 48 + 2, `paired_choice` | 1,505 | +327 |

The first command can dispense 44 + 6 within tolerance. At the original temperatures, with a
4 K freezing shift and finite rates, that blend takes up 4,344 J/m² more than the pure first
ingredient on the first contact and 2,661 J/m² less on the second. The paired search chooses
48 + 2. Adding a +5 K scenario to this ideal-liquid example eliminates its advantage too.
Keeping the original two settings and adding `--activity ideal --activity "$C/regular.json"`
also changes the answer. The best paired margin falls to −251 J/m² on the original grid.

For each actual blend, subtract the largest front heat transfer among the sensible control
and **every** pure ingredient at the same card scenario, temperature shift, freezing shift,
rate assumption and use. Each article carries its own history. Minimize over uses, scenarios,
mixture models and dispensing offsets before choosing the command with the largest minimum.
`limiting_pair` identifies the control and includes both histories through every use. A tie with
the sensible control gives `control: "sensible"` and a null component. The original objective
remains at the top level. Give shifts once, either as `shifts_K` in the input or by repeating
`--shift-K` including zero. Check both pure controls and the proposed blend at each temperature
with the same loading and conditioning before drawing a physical conclusion.

### Choose one blend across two grids

Add `--refine-by 2` to the two-temperature command above. Each grid evaluates every candidate,
its dosing offsets and all controls. For each command the search keeps the lower score across
both grids, then selects the largest of these lower scores. This allows a compromise that wins
neither individual search. The two grids sample numerical sensitivity only.

- `refinement.fine` contains the separate refined search. Factors 2, 3 and 4 multiply the probe and
  article cell counts and divide both time steps and the transition chart spacing.
- `refinement.gain_choice` compares against sensible heat. `refinement.paired_choice` also includes
  the pure controls. Each gives one command, its `minimum_on_both_J_m2`, the limiting grid factor
  and both sets of witnesses. The 48 + 2 ideal blend still wins the paired comparison at +321 J/m².
- `refinement.paired_sign_changes` lists every command whose minimum paired margin is positive on
  just one grid. For example, the [coarse-grid regression](test_screen.py) starts with two article
  cells, a 1,200 s rest, a 4 K freezing shift and finite rates at the original temperatures. For
  48 + 2 with ±1 part dispensing tolerance the margin changes from +161 to −41 J/m². Exact dosing
  misses this reversal.

Both grids share the work limit. Asking for both phase models on both grids in the two-temperature
example exceeds it. A narrower command range can test a specific choice, but cannot recover the
global optimum of the original search.

### Where did the extra heat go?

Add `--refine-by 2 --explain-pair` to the [two-temperature example](#does-the-blend-beat-the-controls-under-the-same-conditions).
Read `refinement.paired_choice.fine.limiting_pair.sessions`. The 48 + 2 command dispensed 47 + 3
in this limiting case. Both articles started at 295.15 K, with a fresh 307.15 K probe on each use,
a 4 K freezing shift, finite rates and a 1,800 s rest. Here is the **second** 300 s contact.

| Estimated heat per area (J/m²) | Blend | Pure first ingredient | Difference |
|---|---:|---:|---:|
| Entering the front | 14,705.1 | 14,384.2 | +320.9 |
| Sensible storage | 6,649.6 | 6,307.1 | +342.5 |
| Transition uptake | 8,055.5 | 8,077.1 | −21.6 |
| Leaving the rear | 0 | 0 | 0 |

The blend absorbed more heat at the front even though it took up **less** transition energy.
During the first rest it released 60.3% of the transition energy stored at unloading. The pure
control released 94.6%. Each article carried its own remaining inventory into the second use.

Each session in `limiting_pair` gives the same three quantities for `article` and `reference`.
In `limiting_contact` the comparison is always with `sensible_control`. The JSON input equivalent
is `"explain_pair": true` inside `contact`. This option reuses the existing solves.

- `initial_touch` lists requested samples in the first 10 s, excluding zero. The 1 s sample is
  unresolved here. Only samples that clear the cell-scale check include the two face temperatures
  and front flux. An empty list means there were no samples in that interval.
- `sustained_absorption` checks front heat against sensible storage, net chart uptake and rear export.
  Sensible storage is aggregate. The chart can include excess heat capacity as well as melting.
- `recharge` checks the rest balance and inventory carried to the next use. The fraction is net
  release divided by inventory at unloading, or null when that denominator is unresolved.

These synthetic point estimates provide neither measurement intervals nor crystallization onset or
exhaustion times. Test the interpretation with matched contact fluxes and calorimetry through the
same temperature and rest history.

### Which blends trade uptake for recovery?

Add `--phase-frontier --refine-by 2` to the [two-temperature example](#does-the-blend-beat-the-controls-under-the-same-conditions).
The screen reuses each simulated contact and rest. These three commands stand out among the 13 tested
under ideal mixing. Improving one of the three columns costs something in another column.

| Command | Minimum front margin over matched controls (J/m²) | Minimum net transition uptake (J/m²) | Minimum release between uses |
|---|---:|---:|---:|
| 48 + 2 | +321 | 1,863 | 60.3% |
| 47 + 3 | −565 | 3,294 | 50.9% |
| 46 + 4 | −1,601 | 4,487 | 41.3% |

Read `refinement.phase_frontier.commands` for all commands across **both** grids. The top-level
`phase_frontier` and `refinement.fine.phase_frontier` give the two separate searches. The same command
must tolerate every dispensing offset. Each column has its own limiting case. For 48 + 2, the smallest
front margin occurs on the fine grid with 47 + 3 dispensed. The smallest transition uptake occurs on
the original grid with 49 + 1 dispensed and both temperatures shifted down by 5 K.

- `margin_limit` compares both articles on the same use. `transition_limit` keeps all four heat terms
  for the weakest net transition uptake across every contact.
- `recharge_limit` gives inventory at unloading and after rest. Negative release means inventory grew
  during rest. Only rests followed by another use count. At least two contacts are required.
- `nondominated_parts` lists commands with three defined minima for which no other complete command
  matches or exceeds all three and improves at least one. Exact ties stay. Any unresolved unloading
  denominator makes the minimum recharge null. Those commands remain in `commands` and are flagged
  in `unresolved_recharge_parts`.

These are finite, synthetic comparisons. The search assigns no probability to dispensing offsets
and sets no product thresholds. In JSON, set `"phase_frontier": true` inside `contact`.

### Can the same blend meet both targets?

As an illustrative experiment, require 3,000 J/m² of net transition uptake on **every** use and
release of at least half the stored transition energy before the next use. Either target enables
the comparison above. From the repository root, run

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
D=docs/delivery/BD-554
C="$D/counted"
python3 -IB -Werror "$D/screen.py" "$C/screen.json" --contact "$C/article.json" "$C/protocol.json" \
  --shift-K 0 --shift-K -5 --freeze-shift-K 0 --freeze-shift-K 4 \
  --relaxation docs/lab-notebook/cooling-rate/rates.json --include-instant --refine-by 2 \
  --minimum-transition-J-m2 3000 --recharge-fraction 0.50
```

In `refinement.phase_frontier.selection`, only 47 + 3 appears in `matching_parts`. Its minimum
paired margin is −565 J/m², so `positive_margin_parts` is empty. Change the release target to
0.51. The refined grid alone still finds 47 + 3 (51.002% minimum release). The original grid
gives 50.935%. No command meets both targets on both grids and `best_matching_parts` and
`best_matching_margin_J_m2` are null.

The filter checks every command against the supplied inclusive targets before choosing the largest
minimum paired margin. A tie goes to the first minor-component vector in ascending order. The
top-level choices remain unconstrained. Supply `minimum_transition_J_m2` and/or `recharge_fraction`
inside `contact` in JSON. Requesting a recharge target, even zero, requires a resolved inventory at
each unloading followed by reuse. If the screen refuses, inspect the table with `--phase-frontier`
alone and measure stored energy at unloading and after rest.

## Heat flow over time

Run `python3 -I -B "$D/slab.py" column.json` for a stack of one-dimensional layers. This example starts
on an isothermal melting plateau with all the material solid. The hot face is held 4 K above melting.

```json
{
  "layers": [{
    "name": "slab", "thickness_m": 0.1, "cells": 400, "k_W_mK": 0.035,
    "rho_kg_m3": 50, "cp_J_kgK": 1500, "initial_K": 300,
    "melt": [[300, 0], [300, 60]], "initial_J_g": 0
  }],
  "forcing": [[0, 304, 300], [300, 304, 300]], "step_s": 0.125
}
```

Each forcing row gives seconds, front K and rear K. Temperatures vary linearly between rows.
Omit `rear_resistance` for insulation. Set it to zero for imposed rear temperature. Positive resistances
are in m² K/W. A layer's `resistance_before` is at its front and defaults to zero. The first such
resistance describes contact with the hot plate. Each layer has constant density, conductivity and
sensible specific heat. There is no lateral loss, convection within the material, expansion or damage.

Supply a nondecreasing `melt` chart of [K, cumulative transition J/g of layer] beginning at zero J/g.
Use repeated temperatures for an isothermal jump. Exclude the sensible baseline already in `cp_J_kgK`.
An optional `freeze` chart must have the same capacity and lie at lower or equal temperatures for a
given transition heat. At each step the solver retains the old transition inventory wherever the two
branches allow it. Supply `initial_J_g` whenever the temperature alone leaves several possible states.
This rate-independent approximation has no nucleation or finite growth kinetics. Without charts
the material exchanges only sensible heat.

Backward Euler acts on cell energies. Each Newton step inverts the enthalpy graph and solves a
tridiagonal system. Failed steps are bisected. At each requested time and for each layer, positive
front flux enters and positive rear flux leaves. Cumulative front minus rear heat equals the
sensible change plus transition change, up to the reported residual. `inventory_J_m2` includes the
initial transition energy. `transition_J_m2` measures the change. The balance is checked to
1e-5 J/m² plus 1e-7 times the sum of absolute ledger entries. Refine time, space and chart spacing
separately for critical comparisons. See the §38.1 GF-11 and GF-54 checks in `test_slab.py`.
Sensible energy is aggregated across phases. There are no uncertainty intervals or sustained
absorption grants.

### Compare arrangements of the same feed

Use the `two_cell_shifted.toml` recipe with the matching pure cards. Save the following as
`exposure.json`. The values are illustrative. The neat blend supplies the transition curve.
The loading, carrier and composite transport parameters are assumptions.

```json
{
  "initial_K": 295.15, "hot_K": 307.15, "times_s": [0, 10, 60, 120, 180, 240, 300, 900],
  "thickness_m": 0.01, "cells": 60, "step_s": 0.5, "grid_K": 0.05,
  "k_W_mK": 0.035, "rho_kg_m3": 50, "cp_J_kgK": 1500, "resistance_before": 0.01,
  "active_mass_fraction": 0.15, "front_to_back": ["B", "A"]
}
```

```sh
python3 -I -B "$D/exposure.py" blend feed.json cards.json exposure.json
```

For `--weighed weighed.json` use a report with one complete balance point. The same scale and offset
apply to every reading. `front_to_back` lists each isolated package once. Each layer gets its actual
fraction of the thickness at uniform density and active loading. The article uses exactly `cells`
grid cells, at least one per layer. A tie in allocating cells is resolved by layer name, so reversing
the stack preserves each layer's grid. Layer contact is perfect.
Omit the list to distribute the isolated compartments evenly. For the pooled control, also add
the final `mix A:B` operation to the recipe and issue a fresh report. A route alone cannot establish
that compartments remain isolated in a physical product.

The ideal calculation inserts the first melt at the temperature where the saturation mole fractions
sum to one. The first component to run out sets the size of that jump. Other changes are linearly
interpolated on the requested temperature grid. For regular pairs see [mixed crystals](#allow-mixed-crystals).
With UNIFAC `--activity groups.json`, the same format as
`coexist.py window`, the program samples the nonideal phase calculation instead. This can smear
jumps or miss narrow intervals. Decreasing excess heat needs a separate heat-capacity model.
The blend chart starts at the initial equilibrium state and covers only the additional transition
energy up to the hot face. The reported incremental front heat compares an otherwise identical
sensible control. It need not equal the transition heat because the two temperature fields differ.

### Start with a partially recharged article

Run `python3 -I -B "$D/exposure.py" recharge coupled.json heating.json`. Use a trusted
`fchem.weighed-article-coupled-recharge.v1` or `fchem.weighed-article-finite-bath-recharge.v1`
report for a single weighing. Keep the geometry, time, conductivity, contact,
hot temperature and sensible capacity fields from the previous example. Remove `initial_K`,
`rho_kg_m3`, `active_mass_fraction`, `front_to_back` and `grid_K`. Add the expected
`recipe_blake3`, `weighing_record_blake3`, `capsule_id`, face `area_m2`, a `heating_source`
for the heating properties and a `melt_fraction` chart such as `[[330, 0], [335, 1]]` for a
330 K onset. This shape and the constant heating heat capacity require independent support
over the full heating range. The recharge model may cover a colder range only.

The selected article mass fixes density. The final stage fixes starting temperature. Each
class contributes its crystallized fraction times its share of **melting** capacity. The program
recomputes the retained core and checks the next-melt totals and mass basis. It applies this
recovery factor once. The two scenarios use the low and high melting enthalpies for the same
selected weighing. They are conditional simulations, with no general enclosure or population
interpretation. The remaining material stays uncrystallized during heating. Neither the paired
rest observation nor the crystallization energy fraction supplies the melting inventory.

### Which listed rest covers the next use?

Can the pad take in **22 W/m² for 1,200 s** without requiring a source above **305 K**?
In the synthetic overnight example, stored heat alone rules this out after the first hour.
After eight hours the recovered melting inventory suffices. These are the two reported times.
The model leaves the exact crossing time open. If the bath itself warms up, see the
[finite receiver example](../../implementation/FINITE_BATH_RECHARGE.md#what-can-the-pad-absorb-after-the-receiver-warms-up).
A synthetic 300 J/K receiver rules the same request out even after eight hours.

Run from the repository root with the staged `fchem` binary on the path, Python with NumPy and SciPy,
and Bun. Choose fresh output filenames.

```sh
D=docs/delivery/BD-554
fchem --args annex/fchem-cli/examples/cases/pad-overnight.args > overnight.json
python3 -IB "$D/exposure.py" duty overnight.json "$D/counted/overnight-use.json" 22 --flux-step 1 > use.json
python3 -IB "$D/exposure.py" duty overnight.json "$D/counted/overnight-use.json" 22 --flux-step 1 --check use.json
```

The [heating input](counted/overnight-use.json) describes the same whole 97.7 g article with separately
declared heating properties. `hot_K` limits the adjustable source. The last `times_s` entry is the
duration. The calculation uses analytic bounds, so `cells`, `step_s` and intermediate times do not choose
a mesh. They remain part of the input for replay. Supply 2 to 32 increasing temperatures from the exact
melting onset, with nondecreasing cumulative fractions from 0 to 1. Fractions interpolate linearly.
For a vertical transition use the temperature-driven `recharge` calculation below.

Read `stages[].cover_all` for the requested load. One excluded article rules out common service. Every
article must be sufficient to establish it. Counts report how many share each result. Each stage starts
a separate heating experiment at that article's computed uniform temperature. The original class shares
determine its available melting energy. The solver applies that inventory once. It never pools the heat
of several articles. The comparison assumes a uniform pad with insulated sides and back, one contact,
equilibrium uptake, no flow and no further freezing. [The heat bounds](../../../web/CALCULATOR.md#next-use-after-a-bath)
cover the retained melting range conditional on these histories. Cooling integration error and physical
model error are outside those bounds.

Use `first_not_excluded` and `first_sufficient` together. Only their agreement at a reported time
establishes `earliest_established`. A later warmer bath can reverse a decision. `--check` recomputes
the result and checks the whole answer, including every stage, controller setting and the SHA-256
of the parsed recharge payload. This detects changed inputs and answers. It does not authenticate a
report. Either the report or the answer can come from standard input as `-`.

For the [two weighed articles](../../implementation/RECIPE_COUPLED_RECHARGE.md#recharge-a-counted-sample-of-weighed-articles)
use their own heating document. Test a 50 W/m² request on a controller with 1 W/m² steps.

```sh
python3 -IB "$D/exposure.py" duty coupled-counted.json "$D/counted/reheat.json" 50 --flux-step 1
```

| Elapsed bath time | All sufficient through | Unresolved | At least one excluded from |
|---|---:|---:|---:|
| 60 s | 27 W/m² | none | 28 W/m² |
| 120 s | 28 W/m² | 29 W/m² | 30 W/m² |

The first stage needs exactly 23 steps down. For the second, 21 steps are necessary and 22 suffice.
The minimum remains `null` while 29 W/m² is open. The controller accepts positive decimals, up to 12 digits
on either side of the point, with at most 10¹² whole steps to the request. Only positive settings count.
Omit `--flux-step` for a sufficient lower load when one is needed, with no assertion of minimality.
Use `stages[].observations` to see why each article passed or failed. These are conditional estimates.
To check the model, measure the initial temperature profile, recovered heating curve, conductivity
and contact resistance after the same rest, then log the applied flux and both face temperatures.

### Would measuring melting heat more precisely settle the duty?

Use `--scan-targets` at the flux you care about. For the counted example, every melting heat
from 180 to 200 J/g of core still leaves **29 W/m² after 120 s unresolved**. The 50 g article
sets both limits. Even an exact value for this scan alone would leave a heat-transfer question.
Measure the contact and temperature profile or test that duty directly.

```sh
D=docs/delivery/BD-554
fchem --args docs/examples/counted-pad.args > coupled-counted.json
python3 -IB "$D/exposure.py" duty coupled-counted.json "$D/counted/reheat.json" 29 --scan-targets --flux-step 1
```

A warmer finite receiver changes which measurements would help. Run the
[finite receiver example](../../implementation/FINITE_BATH_RECHARGE.md#what-can-the-pad-absorb-after-the-receiver-warms-up)
at 300 J/K and again at 500 J/K. Save the two responses as `receiver300.json` and `receiver500.json`.
Use a fresh path for the saved answer.

```sh
python3 -IB "$D/exposure.py" duty receiver300.json "$D/counted/overnight-use.json" 19 --scan-targets --flux-step 1
python3 -IB "$D/exposure.py" duty receiver500.json "$D/counted/overnight-use.json" 22 --scan-targets --flux-step 1 > targets.json
python3 -IB "$D/exposure.py" duty receiver500.json "$D/counted/overnight-use.json" 22 --scan-targets --flux-step 1 --check targets.json
```

At **8 h**, these are the included hundredths of a J/g of core on the retained 190 to 210 scan.

| Receiver | Requested flux | Excluded | Unresolved | Sufficient |
|---|---:|---:|---:|---:|
| 300 J/K | 19 W/m² | none | 190.00–193.02 | 193.03–210.00 |
| 500 J/K | 22 W/m² | 190.00–200.89 | 200.90–210.00 | none |

For example, at 500 J/K a new interval of 198–200 would exclude the requested duty in this
model. An interval of 200–201 crosses the cutoff. A reading reported as 200.89 with uncertainty
extending past the cutoff would also leave the question open. Compare the **entire** measurement
interval with the exact fractions in `stages[].scan_targets`. The lower end is included.
`hi_inclusive` governs the upper end. A null band is empty. A null `at_hundredths` on a nonempty
band means no multiple of 0.01 lies inside it.

This calculation changes only the full melting heat on the original scan. It holds the cooling
exotherm, computed recovery, mass, temperature and shape of the heating curve fixed. A joint
selection stays at its one chosen point. Each observation reports the required **recovered joules**
in `heat_targets`. A null threshold means no finite heat reaches that test. The
[conversion to J/g of core](../../../web/CALCULATOR.md#melting-scan-thresholds) uses the same scan for
all articles. `necessary_set_by` and `sufficient_set_by` list the limiting labels, including ties.
The main result and controller limits still use the full retained interval. These synthetic
comparisons do not qualify a material, establish a heating law or add a measurement.

### Can a finite probe melt the recovered inventory?

The [counted Rust example](../../implementation/RECIPE_COUPLED_RECHARGE.md#recharge-a-counted-sample-of-weighed-articles)
produces two synthetic articles weighing 50 g and 75 g, with counts 1 and 3. Save its JSON output as
`coupled-counted.json`, or substitute `-` for the report path to read up to 16 MiB of JSON from stdin.
Both commands also take a single weighed article. If you use `fchem meso foam-coupled-recharge`,
pass its complete JSON response directly. The reader checks the CLI envelope before checking the
article, stages and energy balances. Both `recharge` and `duty` also accept histories with
`--contact-stage`. The `receiver` record reports each isolated bath's temperature and signed energy
change. At the selected end of contact that receiver is detached. The next heating probe starts
separately at `hot_K`. The counted sample uses a separate receiver history for each article.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
D=docs/delivery/BD-554
C="$D/counted"
python3 -IB "$D/exposure.py" recharge coupled-counted.json "$C/reheat.json"
python3 -IB "$D/exposure.py" recharge coupled-counted.json "$C/reheat.json" --probe "$C/probe.json"
```

The [heating example](counted/reheat.json) assumes a 0.1 m² pad, 10 mm thick, with constant heating
properties and a linear melting ramp from 330 to 335 K. The two articles start at the end of their own
bath histories. Their recovered shares of full melting capacity are 17.07% and 16.66%. The volume
is the same, so the masses imply different densities. The fixed face stays at 340 K. With
`--probe`, only the **initial** probe temperature is 340 K. Both outer faces are insulated.
`resistance_before` applies once at the probe–pad interface. The [probe](counted/probe.json) covers
the pad and has no heat supply. There is no compression model in this contact.

| Heat source | Mean gain over sensible control at 1,200 s (J/m²) | Recovered inventory melted in 50 g pad | In 75 g pad |
|---|---:|---:|---:|
| Fixed face | 3,806 / 4,229 | 100% / 100% | 100% / 100% |
| 2 mm probe | 2,447 / 2,694 | 100% / 100% | 68.69% / 67.94% |
| 3 mm probe | 3,454 / 3,837 | 100% / 100% | 100% / 100% |

The two values in each cell use the low and high melting enthalpies respectively. For the third
row change `thickness_m` to 0.003 and `cells` to 18 in a copy of the probe file. Doubling both
cell counts and halving the time step changed each mean gain by less than 0.25 J/m².

**Longer contact makes little difference for the 75 g pad with the 2 mm probe.** The calculated
equilibrium fractions are 68.90% and 68.19%. The probe must supply both the sensible energy to
reach 335 K and the recovered transition energy. Dividing this sum per area by the probe's
volumetric heat capacity and its 5 K temperature drop gives 2.797 and 2.823 mm respectively.
These are equilibrium requirements under the assumed model. They do not specify a finite contact time.

Read `observations[].report.scenarios[].equilibrium` for that balance. The thickness is `null` if
the probe starts too cold or there is no recovered inventory. The history reports cumulative heat
entering the article at the interface. The probe's mean temperature drop times its areal heat capacity
gives the same transfer. For the melted fraction divide the article layer's `transition_J_m2` by
`full_transition_J_m2` when positive. The heating chart uses only recovered inventory and assumes
that same curve for any local cooling.

`scenario_means` weights the simulated histories by occurrence count. For `incremental_front_J_g_finished`
the calculation converts each article's heat gain to J/g **before** weighting. A count never multiplies
solver work. The two melting cases share one sensible control per article. All labels together may use
300,000 nominal steps, 40 million cell steps and 10,000 output times across these solves. Inconsistent
samples refuse as a whole. These are **Estimated** results. The example needs independent heating curves,
thermal properties, probe calibration and matched contact measurements to test its predictions.

### How much of the melting window does contact reach?

Use the named bath stages from the counted example above. Omit `--after-stage` for the final bath.
Selecting an earlier stage changes the starting temperature and the recovered inventory together.
The reader still checks the complete history, including the later stages and the unrecharged part
of the reference capacity. Each contact is a separate alternative starting from the selected bath.

```sh
python3 -IB "$D/exposure.py" recharge coupled-counted.json "$C/reheat.json" \
  --after-stage cooled --probe "$C/probe.json" --window-margin-K 1 --window-targets 0.9 0.9 |
  jq '.observations[] | [.source, .report.recovered_fraction, .report.scenarios[].operating_window]'
```

The two example targets are illustrative. `meets_melt` compares the fraction of the normalized chart
at the hottest resolved **pad face** minus the specified margin against the first target.
`meets_recovery` compares the recovered share of full melting capacity against the second. It uses the
original class melting shares, even when their crystallization heat shares differ. Omit
`--window-targets` to see the fractions alone. A target inside an isothermal jump gives `null` if
temperature cannot decide it. This calculation has no measured crystallization onset or service verdict.

The probe starts at 340 K. For the 75 g article, the hottest pad face is only 335.65–335.66 K,
at 28 s on the example grid. After subtracting 1 K, the chart gives about 93% at both endpoints.
Only 16.66% of the original inventory had recovered, and about 68% of **that** melts by 1,200 s.
Those three fractions answer different questions.

With a margin supplied, `operating_window` tracks every accepted step, including subdivisions.
The hottest temperature can fall between output times. `peak_transition_J_m2` is the greatest
stored transition energy in the whole pad. `first_full_interval_s` brackets the first step ending
with the entire recovered inventory melted. It is null without recovery or without a full melt.
These are discrete diagnostics. Use `--refine-by` to check resolution. At each positive requested time,
`article_face_K` and `opposing_face_K` differ by contact resistance times `front_W_m2`.
The stored initial state has no mesh-independent instantaneous flux.

### Which tested rest is long enough?

Try two explicit example targets, 90% of the melting chart and 15% recovery, together with
a final front heat gain **above** 2,000 J/m² compared with the sensible control.

```sh
python3 -IB "$D/exposure.py" recharge coupled-counted.json "$C/reheat.json" \
  --probe "$C/probe.json" --window-margin-K 1 --window-targets 0.9 0.15 \
  --select-rest-above-J-m2 2000 --refine-by 2 |
  jq '{earliest_tested, stages: [.stages[] | {label, elapsed_s, meets_targets}]}'
```

The lowest gain across the two pads, both melting endpoints and both grids is 847 J/m² after the
60 s adiabatic stage and 2,359 J/m² after the 120 s cooled stage. Only the latter meets all three
targets together. Add `--support "$C/support.json"` and neither stage qualifies. The backing
changes the heat transfer enough to reverse the choice.

The search checks each recorded bath endpoint in chronological order. It never interpolates a rest
time or assumes that a longer rest always works better. Each stage must satisfy the targets for
**every** article, DSC endpoint and requested resolution. Counts cannot hide a miss. Both fraction
tests include equality. The heat gain must strictly exceed the floor. A definite miss gives
`meets_targets: false`. With no miss, an unresolved chart jump gives `null`. Inspect
`stages[].grids[].cases[]` for the individual checks and end energies. A null `earliest_tested`
means no shared passing stage was demonstrated. Rerun a label with `--after-stage` in place of
`--select-rest-above-J-m2` for full histories. All stages share the work limits above.

These are conditional model comparisons on synthetic data. The targets confer no authority and
the selected label gives no guarantee about intermediate times, untested articles or other protocols.

### How much heat passes through the backing?

Add `--support "$C/support.json"` to any recharge command. The [example backing](counted/support.json)
holds 294 K behind a 0.005 m² K/W contact resistance. A positive `rear_J_m2` leaves the pad.
A negative value means the support has supplied heat. The unpowered probe still has an insulated
outer face. Its `equilibrium` field is null because the two bodies can exchange heat with the support.

The following are count-weighted energies at 1,200 s for the final bath and lower melting endpoint,
in **J/m²**. The control has identical transport and boundary conditions with no phase change.

| Heat source with backing | Entering front | Stored sensible | Stored transition | Leaving rear | Front gain over control |
|---|---:|---:|---:|---:|---:|
| Fixed face | 227,721 | 22,497 | 571 | 204,653 | 516 |
| 2 mm probe | 157,298 | 10,989 | 0 | 146,309 | −9 |

About 90% of the fixed-face input passes through to the backing. The total front heat is a poor
substitute for PCM uptake. With the probe, some near-surface melting occurs early, yet none remains at
1,200 s on this reversible chart. Doubling resolution changed the two final gains to 517 and −9 J/m²
when rounded. The small sign difference in the probe case carries no experimental significance.
The model uses one constant heat capacity for the pad. It cannot split sensible heat by phase.

### From a foam reaction to the next contact

Save the JSON output of the [synthetic reaction example](../../implementation/RECIPE_COUPLED_RECHARGE.md#carry-a-foam-reaction-into-recharge)
as `reaction.json`. Use the same pad and probe as above. This pad comes from a recipe, so bind its
capsule slot in place of a weighing record. In Bash or Zsh with `jq`, run the following from the repository root.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
D=docs/delivery/BD-554
C="$D/counted"
python3 -IB "$D/exposure.py" recharge reaction.json \
  <(jq 'del(.weighing_record_blake3) + {capsule_slot:"mpcm"}' "$C/reheat.json") --probe "$C/probe.json"
```

The recipe generates 3.96081 g of CO₂ and loses half. The resulting 162.348 g pad contains 12.75 g of
core. The final bath leaves it at 295.079 K with 17.37% of full melting capacity recovered. The contact
model uses its own assumed heating capacity of 1.5 J/(g K). The 10 J/(g K) selected for cooling applies
only to the original bath calculation.

**A cold equilibrium can hide brief melting at the surface.** In this synthetic example the 2 mm
probe leaves 67 and 71 J/m² in the transition at 60 s at the two melting endpoints. By 300 s both
are zero. The insulated pair equilibrates at 328.406 K, below the 330 K onset. Omit `--probe` to
hold the face at 340 K. At 1,200 s the pad then stores all 3,987 and 4,208 J/m² of recovered
transition energy. The transient assumes a reversible heating curve, including on local cooling.
Measurements on the actual pad would be needed to assess hysteresis and kinetics.

**Check the early readings with `--refine-by 4`.** At 10 s the example grid reports zero stored
transition energy. With four times the cells in each body and one quarter the step it gives
20.4 and 21.5 J/m². A separate check through 300 s with 384 pad cells, 192 probe cells and
a 0.0625 s step gives 21.9 and 23.1 J/m² at 10 s, 69.9 and 73.7 J/m² at 60 s and zero at
300 s. An early zero on the example grid alone is poor evidence for absence of melting.

For a [joint melting segment](../../implementation/RECIPE_COUPLED_RECHARGE.md#select-a-point-on-a-joint-melting-segment),
replace `reaction.json` with the segment report in the command above and add `--refine-by 2`.
The replay checks both endpoints and recomputes all three selected inputs at the same rational
coordinate. It also checks the heat bounds over the entire segment. For example, an upper bound
of 2,360 J covers the midpoint but misses the 2,430 J endpoint. For a bound per gram, multiplying
by the positive final mass reduces the check to the sign of a quadratic. Checking its endpoints
and any interior extremum needs no sampling grid. The replay also checks that both reported
inner values are attainable and that the residual gap agrees with the bounds.
The output retains `joint_segment` and `selected_realization.melting_segment`.
Both heating scenarios use the same selected heat. In the synthetic midpoint example the final
bath restores 17.37% of 2,358.75 J. The base and refined grids give 0 and 19.3 J/m² of stored
transition energy at 10 s, then 68.5 and 68.7 J/m² at 60 s. This comparison tests resolution
sensitivity at one point. It says nothing about the likelihood of that point in a physical batch.

The optional `--refine-by` accepts 2, 3 or 4 with any `recharge` input and either heat source.
The base fields stay unchanged. `refinement.report` contains the second run. For each article and
melting endpoint, `refinement.differences[].scenarios[]` gives the largest absolute changes in stored
transition energy and incremental heat gain over the requested times. `transition_changes` lists
the times where only one grid found positive stored transition energy. Both grids share the
counted work and output limits above. Agreement does not certify numerical accuracy.

The reader checks the commanded masses, gas loss, core and shell fractions, both thermal inventories
and the cooling stages. It carries the selected allocation in `reaction`. A `--point` or
`--physical-point` report can supply the same composition, but the allocation stays `null`.
These **Estimated** histories describe one selected realization. They imply no weighing, population
law, physical enclosure or validation.

### Replay the published panel experiment

Download the original `Dataset.txt` from [Fantucci, Goia, Perino and Serra (2018), version 1](https://data.mendeley.com/datasets/ygxk82g498/1)
(CC BY 4.0). Keep it outside Git. Run `python3 -I -B "$D/heat_meter.py" /path/to/Dataset.txt`.
The program checks the file digest. It passes only time and plate temperatures to the solver,
with nominal properties taken from the workbook. Two repeats of the imposed history precede the
scored cycle. The original run froze predictions before reading numerical sensor and flux outcomes.
Replays use public historical data. Floating-point or serialization differences can change the
reported forecast digest. If it differs from the frozen digest, the replay reports numerical errors
and sets both `meets_both` and `passing_cases` to null.

| Test, 260 times each | Sensible core MAE (K) | Branch model core MAE (K) | Reduction | Both criteria |
|---|---:|---:|---:|---|
| RT28HC, 12 K | 1.949 | 0.860 | 55.9% | yes |
| RT28HC, 6 K | 1.172 | 1.063 | 9.3% | no |
| SP26E, 12 K | 1.333 | 1.077 | 19.2% | no |
| SP26E, 6 K | 0.957 | 0.873 | 8.7% | no |

Only one test met both preselected criteria of at most 1 K mean absolute core error and at least
25% improvement over the matched sensible control. The pooled 0.968 K error conceals three misses.
The output includes two interface temperatures, absolute flux magnitudes on both faces, peak core
error, bias, a common-branch comparison and mesh sensitivity. These correlated samples come from
two panel materials. This test cannot validate foam transport, blend thermodynamics or a useful life.

For a retrospective sensitivity test, append `--relaxation panel-rates.json` to the command above.
Use a single object such as `{"melt_s":30,"freeze_s":600,"source":"Illustrative sensitivity case"}`.
This changes the core in the branch and refined models only. The replay suppresses frozen pass
marks even if the chosen times yield the same forecast bytes. Applying these same illustrative times
to all four panels changed pooled core MAE from 0.968 to 0.963 K (refined 0.969 to 0.964 K).
Upper-face flux magnitude MAE changed from 7.981 to 7.976 W/m² and lower-face MAE from 7.935 to
7.981 W/m². The 12 K wax case accounts for most of the core change. This mixed result on previously
seen data gives no basis for adopting those times as material parameters.

**Post-reveal check.** Could a different initial phase fraction alone explain the mean temperature
offset? For a one-dimensional column with constant conductivities and no lateral loss or heat source,
integrate the heat equation over duration τ. In the thermal resistance coordinate the deviation of
mean temperature from the line between the mean plate temperatures is the integral of the local
change in stored heat against a kernel of magnitude at most R/4, divided by τ. Here R is total
resistance per unit area. At the symmetric panel's center that line is the average of the two plates.
If temperatures stay within the plate extrema, a generous limit on the absolute mean difference is
`R × (areal sensible capacity × temperature span + full areal transition energy) / (4τ)`.
This allows even complete phase conversion and requires no periodic return to the starting inventory.

`posthoc_storage` uses trapezoidal time averages over the recorded span. For SP26E at 6 K the
observed difference was 0.792 K and the conditional limit 0.548 K. For RT28HC at 6 K they were
0.574 K and 0.551 K. These are model diagnostics. The smaller excess especially needs measurement
uncertainties. Check sensor offsets and positions, plate contact, lateral losses and nominal
properties before adjusting phase kinetics. The original predictions and success criteria are unchanged.

### Could a constant sensor offset explain the panel history?

**For RT28HC at 12 K, no single offset satisfies the nominal storage limits.** This was
the one case that met both original accuracy targets. The following retrospective check
uses the same [Fantucci et al. data](https://data.mendeley.com/datasets/ygxk82g498/1) (CC BY 4.0).
It leaves the frozen forecasts, the scores and the whole-run diagnostic above unchanged.

```sh
python3 -IB "$D/heat_meter.py" /path/to/Dataset.txt --storage-windows
```

Read `posthoc_windows.cases`. Each row uses all 33,670 nonempty intervals between the 260
recorded times. Corrections **add** to core temperature. Intervals with shared samples are
correlated. Counts describe the history and carry no statistical significance on their own.

| Test | Intervals exceeding the limit at zero correction | Allowable constant correction (K) | Nominal limit (K s) | Minimum possible limit with any constant correction (K s) |
|---|---:|---:|---:|---:|
| RT28HC, 12 K | 3,954 | none | 89,458 | 101,763 |
| RT28HC, 6 K | 6,351 | +0.521 to +0.954 | 77,586 | 64,209 |
| SP26E, 12 K | 680 | +0.117 to +0.835 | 100,826 | 76,376 |
| SP26E, 6 K | 8,135 | +0.339 to +1.216 | 85,065 | 49,688 |

For RT28HC at 12 K, samples 102–165 require at least +1.033 K. Samples 167–229 allow at
most +0.463 K (zero-based indices). Thus both this case's `interval_K` and the four-test
`shared_interval_K` are null. The other three intervals are necessary conditions only.

**Calculation.** Retain the one-dimensional assumptions above, symmetric resistance widths,
perfect interfaces and a core sensor at the resistance midpoint. At resistance coordinate
`s` from the front plate the midpoint weight is `min(s, R−s)/2`. Multiply each layer's
full areal storage span by its mean weight and sum to get the limit B in K s. Use the
**whole** plate temperature range even on short intervals, since earlier heating can affect
the starting state. Assume linear interpolation between recorded temperatures.

Let S accumulate the integral of plate average minus core temperature. Over an interval
of duration Δt a constant correction b must satisfy `|ΔS − b Δt| ≤ B`. Intersect those
closed intervals in b. The `lower` and `upper` entries identify the two limiting windows.

To check the smallest possible B, plot S against time. Subtracting a straight line of
slope b leaves the vertical distance between a point and a chord spanning it unchanged.
That distance is a lower bound on the range of `S − b t`, which equals the largest
absolute corrected integral over all windows. `minimum_budget` reports a three-point
bound (`knots`, `witness_K_s`) and the actual range (`attained_K_s`) at the chord's slope
(`correction_K`). For a straight line the range is zero and no triple is needed.

For RT28HC at 12 K, samples 32, 100 and 166 give 101,763 K s even after allowing the
best offset (+0.745 K). The minimum increase in the midpoint-weighted limit is about
**13.8%**. This discrepancy cannot be assigned to latent heat
alone. Check synchronized readings, calibration, sensor depth, actual layer properties,
plate contact and edge losses before changing the phase model.

### What changes when we drive the insert from measured temperatures?

**Core error falls in all four runs, but the sensible control does better in three.**
The [Fantucci et al. workbook](https://data.mendeley.com/datasets/ygxk82g498/1) (v1, CC BY 4.0)
locates two temperature sensors where the gypsum meets the polycarbonate skins. Use those
temperatures as boundary conditions for the two skins and their PCM core. Drive each gypsum
board separately between its measured plate and interface temperatures.

```sh
python3 -IB "$D/heat_meter.py" /path/to/Dataset.txt --interfaces --storage-windows
```

`--interfaces` adds `posthoc_interfaces`. The optional `--storage-windows` adds the earlier
whole-stack comparison. The split calculation retains the two preceding cycles, sampling times,
material properties and primary and finer grids. It consumes two formerly withheld channels.
Only core temperature and both plate fluxes remain outcomes. It cannot earn a frozen pass.

All entries are mean absolute errors over 260 samples per run, including startup.
The last two columns compare flux **magnitudes** at the plates in W/m².

| Test | Whole stack core (K) | Insert core (K) | Sensible insert (K) | Finer insert (K) | Upper flux | Lower flux |
|---|---:|---:|---:|---:|---:|---:|
| RT28HC-12K | 0.860 | 0.181 | 0.227 | 0.182 | 15.625 | 9.706 |
| RT28HC-6K | 1.063 | 0.349 | 0.173 | 0.349 | 12.254 | 8.714 |
| SP26E-12K | 1.077 | 0.316 | 0.294 | 0.317 | 11.438 | 9.862 |
| SP26E-6K | 0.873 | 0.203 | 0.116 | 0.203 | 14.862 | 13.913 |
| Pooled | 0.968 | 0.262 | 0.202 | 0.263 | 13.545 | 10.549 |

Two cautions matter for interpretation.

- The original whole-stack flux errors were 7.981 and 7.935 W/m². They **increase** with
  the measured interfaces. The board and insert solutions also disagree on heat passing
  through their common surfaces by 32.03 and 30.45 W/m² on average in absolute value.
  These are discrepancies between two predictions. No instrument measured that internal flux.
- Check `insert_storage` with the measured interface temperature envelope and the two skins
  included. For RT28HC at 12 K, adding 0.051 to 0.083 K to the core now fits the necessary
  bounds. For SP26E at 12 K, one interval requires at least +0.173 K while another permits
  at most −0.188 K. This conflict persists without any gypsum parameters. The peak absolute
  core error in that run is 2.864 K.

### Could a different gypsum conductivity reconcile the fluxes?

**Seven of eight board histories fail a necessary storage check**, even allowing each
board in each run its own constant conductivity, flux offset and choice of meter sign.
Only the upper board in SP26E at 12 K retains a possibility. Its implied range under these
assumptions is about 0.2065–0.2190 W/(m K) with positive flux outward. This range excludes
the nominal 0.19. It gives no independent calibration of the meter or the material.

Read `cases.<test>.board_balance.upper` and `.lower` under `posthoc_interfaces`. Flux is
positive inward when it enters a board from its plate. For a uniform board of thickness L
with constant conductivity k, integrate the one-dimensional heat equation across depth.
The difference between inward plate flux and `k × (plate − interface temperature) / L`
is the rate of change of stored heat weighted by `1 − depth/L`. Over any interval its
absolute integral cannot exceed **half** the areal heat capacity times the temperature
span. Use the extrema of both boundary histories and the initial temperature, continuous
linear interpolation, perfect contact, no internal heat source and no lateral exchange.

For three times, subtract the line joining the first and last cumulative values from the
middle one. This removes any constant flux offset. Call the resulting differences in
integrated temperature drop and reported flux X and Y. As in the earlier minimum-budget
calculation, each triple requires `|Y − signed_k × X/L| ≤ storage_limit_J_m2`. Positive
signed conductivity means the meter reads positive inward, negative means outward.
The calculation uses whole seconds and hundredths from the original table to preserve
exact zeros. It reports indices starting at zero.

- In five histories `zero_drop_conflict` identifies a triple with X = 0 and excessive
  |Y|. For example, the upper RT28HC 12 K board at indices 92, 141 and 243 requires
  260,975 J/m² against a limit of 117,769 J/m², regardless of k.
- Two other histories have incompatible `lower` and `upper` requirements. An empty
  `remaining_polarities` rules out both signs under these assumptions.

**How large is the mismatch?** The lower board in the SP26E 6 K run would need at
least 271.1 kJ/m² of weighted storage against an allowance of 20.2 kJ/m². Check this
channel first in a gypsum-only experiment. Its contradiction is the largest relative
to the allowance, even with free conductivity, polarity and constant flux offset.

| Test | Upper required / allowed | Lower required / allowed |
|---|---:|---:|
| RT28HC-12K | 3.53 | 7.05 |
| RT28HC-6K | 2.39 | 4.52 |
| SP26E-12K | 0.45 | 1.38 |
| SP26E-6K | 4.76 | 13.42 |

These ratios use the readings as printed. A ratio below one only clears this necessary
storage condition. In `least_storage`, subtract `flux_offset_W_m2` and the product of
`signed_conductance_W_m2K` and the plate-to-interface drop from reported flux. The
range of the cumulative trapezoidal integral gives `minimum_J_m2`. Divide by the
nominal limit to get `multiple_of_limit` (null for zero allowance). The minimizing
parameters include zero conductance as a limit and have no calibration authority.

To check that no other parameters can lower the result, use the two triples in
`witness_knots`. For differences (X₁, Y₁) and (X₂, Y₂) defined above, any choice of
conductance needs at least `|X₁ Y₂ − X₂ Y₁| / (|X₁| + |X₂|)` by the triangle inequality.
The bound equals the attained range on all eight boards. A single triple suffices
when X vanishes, and a zero range needs none. The calculation uses rational arithmetic
until reporting. If the bounds have not met after 64 trials, `least_storage` is null.

**Could rounding alone explain these conflicts?** The same seven histories still fail
when each boundary temperature may differ by 0.005 K and every flux by 0.005 W/m².
These half increments test the resolution of the table. Actual instrument uncertainty
may be larger. `board_balance.<face>.rounding.excluded` is true only if the contradiction
survives the extra allowances. False leaves the question open.

For a recorded span D seconds, an error bounded by e can move any integrated
point-to-chord difference by at most `e × D/2`. For left and right durations u and v,
the change is at most `2e × uv/(u+v)`. Use 0.01 K for the difference of two temperatures,
0.005 W/m² for flux and widen the board temperature span by 0.01 K. First bound the
conductance k/L using the largest temperature departure from the first-to-last chord.
Divide the absolute flux departure plus the enlarged storage and flux allowances by
the absolute temperature departure minus its allowance. If that denominator is
nonpositive the result is inconclusive. Otherwise round the conductance bound up and
add its product with the temperature allowance to the budget for *every* triple.
For the upper RT28HC 12 K board this raises the allowance to 132,911 J/m², still
below 260,975 J/m². Inspect `rounding.relaxed` for the limiting triples.

The higher-precision workbook gives the same seven conflicts. Solving directly for
the narrowest possible cumulative range there gives 13.40 for the lower SP26E 6 K
board. These are different exports of the same observations.

Measurement uncertainty, timing errors, sensor placement and time averaging can all matter. Before
adjusting PCM kinetics, measure a gypsum-only control of known thickness and heat capacity
with synchronized temperatures on both faces and independently signed plate fluxes.
For the SP26E insert, independently check the core sensor depth and both skin temperatures.

## Ternary calorimetry check

**Both ideal predictions missed the targets.** [Kant et al., Tables 2 and 3](https://pure.tue.nl/ws/portalfiles/portal/106457116/1_s2.0_S235248471630049X_main.pdf#page=4)
report differential scanning calorimetry at 2 K/min on 43 commercial fatty-acid mixtures.
CLS contains decanoic, dodecanoic and octadecanoic acids. CPS replaces dodecanoic with hexadecanoic.
The study, approximate range and some peak-count information were known. A search excerpt exposed
CLS-361, so its values are excluded from the primary comparison. The other numerical endpoints
were masked by the analyst until the forecasts were frozen. This was a retrospective test.

For each composition use the three weight percentages as grams in one homogeneous 100 g sample.
Use the first temperature from `exposure.py:first_melt` between 260 and 370 K for the predicted onset.
Subtract the equilibrium heat at 260 K from that at 370 K and divide by 100 g for total fusion heat.
Compare with the first onset and the **sum** of reported peak areas. A missing second peak contributes
zero. The illustrative pure cards predated the test. Heat capacity changes were set to zero.
No mixture data were fitted. The controls use the lowest pure melting point and the unweighted
mean of the three pure fusion heats per gram.

| Family | Rows | Onset MAE / control (K) | Heat MAE / control (J/g) | Within both limits |
|---|---:|---:|---:|---:|
| CLS excluding CLS-361 | 21 | 4.22 / 15.16 | 42.68 / 48.16 | 0 |
| CPS | 21 | 7.27 / 11.54 | 52.70 / 60.63 | 0 |

Each family had to improve on each control by at least 25% and reach mean absolute errors of at
most 2 K and 20 J/g. All 42 heat predictions were high. Only five came within 20 J/g. Including
the exposed row gives pooled errors of 5.68 K and 46.69 J/g. The ideal equilibrium model predicts
one common first-melt temperature per family while all three crystals are present. Even a 5% melted
heat threshold fell inside that first jump for every row. It cannot rank those onsets.

After seeing the results, substituting the study's own pure onsets and fusion heats from Table 1
reduced the 42-row errors from 5.75 to 3.27 K and from 47.69 to 32.15 J/g. Heat was still high
on 40 rows. This diagnostic cannot distinguish missing phase behavior from a mismatch between
equilibrium enthalpy and measured peak areas. Measure both heating and cooling curves for the actual
lots, separating scan-rate effects and thermal history, before trusting a predicted reuse advantage.

## Finite contact, rest and reuse

`cycles.py` uses the same solver as `slab.py`. The hot side is a finite sensible body. At each contact,
a freshly conditioned probe touches the **same** article. Between contacts the probe is removed and
the article exchanges heat with its surroundings. Each material cell retains its grams, temperature,
transition inventory and total energy across changes in thickness. Sensible and transition changes
are relative to the start of each stage.

For a sweep over surface resistances, [contact_sweep.py](contact_sweep.py) groups columns with the
same material profile and phase laws. The tridiagonal systems share a solve, with zero coupling between
columns. Every column has its own error test, fluxes, temperatures and phase inventory. If the stopping
iterations disagree or a step needs damping, each column retries from its own last accepted state with
`slab.py`. A subdivision in one column does not insert a time step into another. The screen can also
reuse a sensible-only control when the entire article, grid and protocol are identical. Each requested
history still counts against the work limit.

For a blend, reuse `exposure.json` above. Here `hot_K` is the probe's uniform starting temperature,
`resistance_before` describes the probe contact and `initial_K` is also the return ambient. Save this
illustrative protocol as `protocol.json`.

```json
{
  "source": "Illustrative finite contact, constant area, assumed loaded conductivity and fixed surface resistances",
  "probe": {"cells": 24, "thickness_m": 0.002, "k_W_mK": 0.4, "rho_kg_m3": 1000, "cp_J_kgK": 3500},
  "probe_back_resistance": null, "contact_rear_resistance": null,
  "ambient_K": 295.15, "rest_s": 1800, "rest_step_s": 3,
  "rest_front_resistance": 0.1, "rest_rear_resistance": 0.1,
  "cycles": 3, "strain": 0.25, "pressure_Pa": 4000,
  "loaded_k_W_mK": {"A": 0.042, "B": 0.042}, "cell_size_m": 0.0006
}
```

```sh
python3 -IB "$D/cycles.py" blend feed.json cards.json exposure.json protocol.json --freeze-shift-K 4
```

- List the **loaded** conductivity of every layer. For a homogeneous or evenly dispersed blend the
  key is `article`. Compression at fixed area reduces thickness by the factor `1-strain` and increases
  density by its reciprocal. Supply either one strain or an object with a strain for each layer,
  using exactly the same keys as `loaded_k_W_mK`. Values must lie in [0, 1). In `cycles.py`, pressure
  identifies the condition and the caller supplies strain and transport. Mechanical work, lateral
  expansion, leakage and contact area changes are omitted.
- A null resistance means insulation. Other values are area resistances in m² K/W. The probe back
  can exchange heat with a reservoir at `hot_K`, the article rear with `ambient_K`. Rest uses ambient
  on both faces. The output omits instantaneous contact flux at time zero. At positive times compare the two
  face temperatures on either side of the resistance. The cell-scale flag warns when the sensible
  diffusion length does not exceed the declared loaded cell size, or time is at most 1 s. Clearing
  it confers no validity. No perception or comfort prediction.
- The blend starts on the equilibrium heating branch at the initial temperature. `--freeze-shift-K`
  translates the same chart down by that many kelvin on cooling. Zero is reversible. A positive shift
  can leave energy trapped after the article returns to ambient. The shift is a sensitivity assumption,
  with no fitted kinetics or new DSC evidence. The chart covers only the heating window. Remaining
  chart capacity is the difference between the chart top and current inventory. Some of that capacity
  may be unreachable with a finite probe.
- Optional `--activity` and `--weighed` work as for `exposure.py`. In place of `--weighed`,
  `--sample sample.json` accepts the complete `coexist.py` sample format. Each selection drives a
  separate history. The terminal front-heat minima and maxima identify actual rows, including
  potentially different rows on later cycles. These are sample statistics only.
- For independent melting and freezing curves run `python3 -IB "$D/cycles.py" stack stack.json`.
  Supply `layers` as in `slab.py`, `hot_K`, `times_s`, `step_s` and `protocol` as above with
  `contact_resistance` added inside `protocol`. Use zero resistance before the first free layer
  and reserve the name `probe`. Free layer thicknesses and conductivities apply during rest.

For every session, `front_J_m2` is heat crossing **into the article** from the probe, equal to
probe supply minus its sensible change. It also equals article sensible plus transition change
plus rear heat within numerical tolerance. Follow `after_rest.inventory_J_m2` into the next
session's starting state. The matched sensible control undergoes its own full history.

### Finite transition times

Give a layer in `slab.py` or `cycles.py stack` an optional `relaxation` object. With `cycles.py blend`
use `--relaxation rates.json` keyed by the actual layer names. An evenly dispersed article uses

```json
{"article":{"melt_s":30,"freeze_s":600,"source":"Illustrative sensitivity case, no kinetic fit"}}
```

For isolated layers provide one entry per layer with transition heat in the chosen temperature window.
The freezing shift specifies **where** the cooling branch lies. The two time constants specify **how fast**
the transition inventory approaches each branch. Zero seconds recovers instantaneous response for that
direction. Omit the option for the original calculation.

For a step of duration Δt, a branch with time constant τ moves the fraction
`a = 1 − exp(−Δt/τ)` of the distance from the last accepted inventory q to its target Q at the
new local temperature. The solver inverts the sum of sensible enthalpy and `a Q(T)` after subtracting
`(1 − a) q` from the new specific enthalpy. This couples the transition to heat flow within the step,
including at isothermal jumps. Below the melting inventory use the heating branch, above the freezing
inventory use the cooling branch, and between them keep q. Energy transferred into latent storage
can cool an insulated sample even after the probe is removed. The rate law is exact at fixed
temperature for a single first-order process. During a ramp check convergence by reducing both time steps.
This approximation omits explicit nucleation, size distributions, ageing and leakage.

Each rate run reports a separate `instant_control_front_J_m2` with the same heating and cooling charts.
`rate_effect_front_J_m2` subtracts that control from the finite-rate result. Both controls start from the
same preparation and keep their own histories. With `--sample`, `paired_totals` sums each complete weighing
across contacts before taking extrema, retaining the witnesses. These are finite-sample comparisons.

### Published foam comparisons

Use Python 3.11+ with NumPy, SciPy and `b3sum` on PATH. The simulation calls the
[FW-50 reader](../FW-50/inspect_anchors.py) directly. Run from the repository root.

```sh
D=docs/delivery/BD-554
python3 -IB "$D/foam_contact.py" PW05 "$D/foam_contact.json"
python3 -IB "$D/foam_contact.py" PW1 "$D/foam_contact.json"
```

The example uses the local CC BY 4.0 packs. The output includes attribution, source claims, methods,
units and uncertainty fields for the foam and its unfilled comparison material. The reader checks
the seals, pack contents, rights records and journey bindings. By default the model uses the reported
bulk density, conductivity and specific heat at zero strain. The imposed probe, contact resistance,
pressure, cell size, preparation and time constants are assumptions.

* **PW05 and PW1**, compared with P05 and P1 respectively, use the fresh samples in Tables 3–5 of
  [Sobolciak et al. (2021)](https://doi.org/10.3390/polym13121987). The paraffin DSC peak temperatures
  approximate sharp transitions. The measured crystallization heat differs from the melting heat.
  The simulation uses one melting budget per gram of composite to conserve energy and reports the
  difference separately. It excludes leakage checkpoints and the higher-temperature polymer transition.
  The example restricts temperatures to 295–340 K to isolate the paraffin transition. Treat constant
  transport and use of finite-scan peaks throughout that window as modeling assumptions.
* **PUF-PCM5.0**, compared with PUF, uses the heating scan from
  [Gama et al. (2018)](https://doi.org/10.3390/ma11101896). The [PU example](foam_pu.json) uses
  303.15 K for the probe, 293.15 K ambient and a 2 K shift for the illustrative cooling branch.
  The model integrates a triangular excess heat capacity through onset, peak and end.
  Only the heating branch has tabulated temperatures. The measured energy already includes the loading.

The three comparisons answer different questions. `incremental_front_J_m2` isolates transition storage
at the same transport properties. `rate_effect_front_J_m2` isolates kinetic delay. `minus_foil_front_J_m2`
compares two actual formulations with different densities and transport. All three are **Estimated**.

With the supplied PW05 example, the front heat difference from P05 over each 300 s contact is
+2.54, −0.44 and −1.08 kJ/m². Doubling both grids and halving both time steps gives +2.54, −0.45
and −1.08 kJ/m². Changing only the rest from 300 to 1,800 s gives +2.54, +2.27 and +2.27 kJ/m².
The reversal depends on the assumed recovery time. A cooling and reheating experiment at the specified
rest times and a matched contact measurement are needed to test this prediction.

### Compare recovery intervals

Run this [sample protocol](foam_contact.json) on the published PW05 and P05 inputs.
All heat transfers are **Estimated**. The study supplies the material properties. The contact schedules,
recovery times, kinetic parameters and performance targets are assumptions.

```sh
D=docs/delivery/BD-554
python3 -IB "$D/foam_contact.py" PW05 "$D/foam_contact.json" \
  --rest-grid-s 60 120 300 450 600 900 1200 1800 --freeze-grid-s 60 600 1200 --retain-fraction 0.9
```

Each grid replaces the corresponding value in the base test. Omitting the freezing grid keeps the supplied
freezing time. The solver starts fresh for each pair of rest and freezing time, then carries each sample
through the requested uses. It checks **all** tested rests because the difference between two recovering
materials can change sign more than once.

- `--minimum-gain-J-m2` requires a strictly larger cumulative heat uptake advantage than the given threshold
  on every contact, by default greater than zero. The comparator is the unfilled foam. The separate field
  `incremental_front_J_m2` compares the filled foam with its own transition disabled.
- `--retain-fraction` requires at least this fraction of the filled sample's own first-use heat uptake
  on each use under the same assumptions. The default is zero. This ratio concerns total front heat,
  including sensible heat. It does not measure the fraction recrystallized.
- `shortest_for_gain_alone_s` checks the first condition. `shortest_sampled_rest_s` requires both.
  A null value means no sampled interval satisfied the corresponding conditions.

**The 60 s result reverses on use four.** In the [three-use run](../../lab-notebook/cooling-rate/recovery.json),
both foams absorb much less heat after a short rest. PW05 still beats P05 at 60 s but drops to 54.6% of
first-use heat in its weakest case. After observing this, we added the illustrative 90% target.
The shortest sampled interval meeting both conditions was 1,200 s. A separate
[ten-use run](../../lab-notebook/cooling-rate/recovery-ten.json) tests the two shortest intervals and
the two around the later sign change. With the 60 s rest and 1,200 s freezing time, the gain falls from
+2,151 J/m² on use three to −231 J/m² on use four.

| Rest (s) | Minimum gain over P05, 3 uses (J/m²) | Minimum fraction of first, 3 uses | Minimum gain, 10 uses (J/m²) |
|---:|---:|---:|---:|
| 60 | +2,144 | 54.6% | −1,225 |
| 120 | −163 | 68.4% | −2,017 |
| 300 | −1,666 | 83.2% | — |
| 450 | −1,379 | 86.9% | — |
| 600 | −894 | 89.0% | — |
| 900 | −23 | 91.9% | −113 |
| 1,200 | +622 | 94.0% | +585 |
| 1,800 | +1,438 | 96.5% | — |

For the ten-use run change `protocol.cycles` to 10 and pass `--rest-grid-s 60 120 900 1200`. Dashes
indicate untested combinations. For the [finer ten-use run](../../lab-notebook/cooling-rate/recovery-fine.json)
test only 1,200 s, double both cell counts and halve both time steps. The minimum gain changes from
+585 to +587 J/m² and the minimum fraction stays near 93.8%. Finer three-use checks at 60, 120, 900
and 1,200 s preserve all four signs. These are discrete sensitivity checks. Neither the minimum continuous
rest nor long-term service performance follows. A useful bench comparison would measure both samples
on contacts three and four after 60 s rests, and repeat through contact ten after 1,200 s rests.

### How much transition energy returns during rest?

**PW05 retained 94% of first-use heat uptake after 1,200 s of rest, while the weakest rest
released only 61% of the transition energy stored at unloading.** The two percentages answer
different questions. Repeat the comparison with two extra illustrative requirements.

```sh
export OMP_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
D=docs/delivery/BD-554
python3 -IB "$D/foam_contact.py" PW05 "$D/foam_contact.json" \
  --rest-grid-s 60 120 300 450 600 900 1200 1800 2400 3600 \
  --freeze-grid-s 60 600 1200 --retain-fraction .9 \
  --minimum-transition-J-m2 7000 --recharge-fraction .9
```

- `--minimum-transition-J-m2` requires at least the specified **net increase** in stored transition
  energy during each contact, including the last. The front heat also includes sensible storage
  and rear export. Either can change independently of the transition.
- `--recharge-fraction` compares the net transition energy released during each **intervening** rest
  with the inventory at the start of that rest, including energy carried over from earlier uses.
  Each fraction must reach the stated minimum. A negative value means uptake continued during rest.
  The last rest is reported for inspection and has no subsequent use to qualify.

| Rest (s) | Weakest contact uptake relative to first | Least transition uptake (J/m²) | Least fraction released | All targets |
|---:|---:|---:|---:|:---|
| 1,200 | 94.0% | 7,189 | 61.5% | No |
| 1,800 | 96.5% | 7,995 | 76.6% | No |
| 2,400 | 98.0% | 8,439 | 85.8% | No |
| 3,600 | 99.3% | 8,850 | 94.8% | Yes |

Each column takes its own minimum over three uses or two intervening rests and all three assumed
freezing times. At 1,200 s the slowest model limits transition uptake on use three and release after
use two. For each schedule, see `phase.transition_limit`, `phase.recharge_limit` and each history's
`phase_by_use`. The solver checks front heat against the sum of sensible storage, transition storage
and rear export during contact and again during rest. Only the three controls independent of freezing
time share results across rates at the same rest. The filled sample gets a fresh history for each pair.

For ten uses, set `protocol.cycles` to 10 and select `--rest-grid-s 2400 3600`. Only 3,600 s still
passes. Repeating 3,600 s alone with twice the article and probe cells and half both time steps
gives 94.77% minimum release, compared with 94.78% on the original grid. These are **Estimated**
responses on sampled schedules with assumed kinetics. The fractions describe the energy chart.
Determining crystallized mass and the actual recovery time needs cooling calorimetry and repeated
contact tests on the same specimens.

Both options work independently in this search and the [counted blend](counted/README.md#check-transition-uptake-and-recharge).
For an inventory at or below `1e-7 + 1e-10 × chart capacity` in J/m² the fraction is undefined
(`null`). Requiring that fraction on such an interval causes a refusal.

**A finer grid changes the decision at 47 minutes.** Try two closer intervals within the
40 to 60 minute gap above, using the original three contacts.

```sh
export OMP_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
D=docs/delivery/BD-554
python3 -IB "$D/foam_contact.py" PW05 "$D/foam_contact.json" \
  --rest-grid-s 2820 2880 --freeze-grid-s 60 600 1200 --retain-fraction .9 \
  --minimum-transition-J-m2 7000 --recharge-fraction .9 --refine-by 2
```

| Rest | Minimum released on original grid | Minimum released on finer grid | All targets on both |
|---:|---:|---:|:---|
| 47 min | 90.006% | 89.981% | No |
| 48 min | 90.494% | 90.469% | Yes |

`--refine-by 2` doubles the article and probe cell counts and halves the contact and rest time steps.
In `refinement.schedules`, `changed_freeze_s` lists the freezing times whose decision changed.
Only the 1,200 s case changes at 47 minutes. Read `refinement.shortest_on_both_s` for the first
sampled interval that passes every scenario at both resolutions. Here that is 2,880 s.
Agreement at 48 minutes establishes neither numerical convergence nor a measured recovery time.

### Compare layers at fixed inventory

Use [these volume profiles](foam_layout.json) with the published foam pairs above. The two constituents
are the filled **composite** and its unfilled counterpart. For each pair, every design and its uniform
control have the same relaxed thickness and quantities of both foams. The measured properties belong to the
original specimens. The layouts, interfaces, mixing laws and thermal responses are hypothetical.
See the [research results and replays](../../lab-notebook/cooling-rate/LAYERS.md).

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
D=docs/delivery/BD-554
python3 -IB "$D/foam_contact.py" PW05 "$D/foam_contact.json" \
  --layout "$D/foam_layout.json" --freeze-grid-s 60 600 1200
```

- A profile lists equal-depth slices from probe to back. Entries are integer volume parts of the filled
  composite out of `parts`. For example, `[4,4,0,0]` with four parts places all the PW05 in the front half
  and all the P05 in the back half. The mean must equal `uniform`. All profiles use the same number of
  slices and must divide the spatial grid evenly. Adjacent identical slices form one region.
- Each distinct boundary inside the article adds the chosen `interface_m2K_W` resistance in m² K/W,
  in contact and at rest. Include zero to see the perfect-contact case. The probe contact has its own
  resistance. The uniform control has no internal boundaries.
- To test differences in surface contact, optionally include `face_resistance_m2K_W` in the layout.
  Give one absolute nonnegative probe resistance for **each named profile**. For a layout containing
  only `loaded-front`, use `{"face_resistance_m2K_W": {"loaded-front": 0.04}}` as the additional field.
  The uniform control always uses `protocol.contact_resistance`. Omitting the map applies that same
  value to every profile. This option changes only the probe boundary during contact.
- For a filled volume fraction `a`, density and volumetric heat capacity are volume averages. The
  DSC chart scales by the **mass** fraction `a ρ_filled / ρ_local`. The solver checks the resulting
  mass, sensible heat capacity and latent capacity per unit area against the two constituent quantities.
  It tests both arithmetic (parallel) and harmonic (series) averages for local bulk conductivity.
  Unmixed layers need one history for both comparisons because their conductivity is identical.
- For each contact, subtract the uniform control's cumulative front heat from the design's under the
  same bulk law, freezing time and use number. The score is the smallest of these paired differences
  across all uses and assumptions. `choice_by_minimum_paired_heat` maximizes this score and favors
  the uniform article on a tie. It makes no selection on recovery, mechanics or manufacturability.
- In each design, `worst_contact.case_index` points into `cases`. Its `uniform_index` points into
  `uniform`. Both indices start at zero. Uses start at one. Each contact records input, sensible,
  transition and rear-boundary heat in J/m². `recharged_J_m2` is the net decrease in transition
  inventory during rest. `after_rest_available_J_m2` is the full latent capacity minus the inventory
  still stored. The minimum paired difference in this quantity has its own witness.

### Load the published PU foams

Use [foam_compression.json](foam_compression.json) with any of the three published-foam commands.
The third command reproduces the first [pressure comparison](../../lab-notebook/cooling-rate/COMPRESSION.md).

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
D=docs/delivery/BD-554
python3 -IB "$D/foam_contact.py" PUF-PCM5.0 "$D/foam_pu.json" --compression "$D/foam_compression.json"
python3 -IB "$D/foam_contact.py" PUF-PCM5.0 "$D/foam_pu.json" --compression "$D/foam_compression.json" \
  --rest-grid-s 60 300 1200 --freeze-grid-s 60 600 1200
python3 -IB "$D/foam_contact.py" PUF-PCM5.0 "$D/foam_pu.json" --compression "$D/foam_compression.json" \
  --layout "$D/foam_layout.json" --freeze-grid-s 60 600 1200
```

Change `protocol.pressure_Pa` in a copy of the PU test. The model accepts positive nominal pressures
through 55,000 Pa, the lower of the two stresses at 10% compression in Table 3. This is a limit on the
interpolation. It says nothing about safe operating pressure. The reader checks each grade's units,
method and observation identity against its density row. The PE pairs lack these matched anchors.
Omit `--compression` for the original zero-strain comparison.

Each of the following choices is an assumption. Describe the scenario in the required `source` string.

- **Curve.** Let `x = strain / 0.1` and let `S` be stress at 10% compression. Use
  `stress = S g x / (1 − x + g x)`. For `secant`, set `g = 1`. For `rational`, set
  `g = 0.1 E / S` using the reported compressive modulus as the initial slope. Both curves pass
  through the origin and through the measured stress at 10%. Neither resolves creep or unloading.
- **Sharing.** Each through-thickness region sees the nominal pressure. Within a mixed region,
  `equal_stress` averages the two strains by relaxed volume. Under `equal_strain`, the solver finds
  the common strain whose area-weighted stress equals the applied pressure. It uses the relaxed
  fractions as area shares. The two choices agree for an unmixed region.
- **Transport.** For a grade at strain `e`, `fixed_k` keeps its relaxed conductivity and
  `fixed_diffusivity` divides it by `1 − e`. The latter holds the grade's sensible diffusivity
  fixed as its density increases. Compute both local thermal mixing rules using the **compressed**
  volume shares. Mass fractions stay fixed. Neither option measures loaded conductivity.

The `compression` object reports the two pure-grade responses. Each `load` records regional strains,
loaded conductivity and total loaded depth. Direct and recovery comparisons give the plain control its
own `foil_load`. Each rest restores relaxed geometry and conductivity while carrying cell energies and
phase inventories forward. This assumes instantaneous elastic recovery at fixed area with no mechanical
heating. Contact and join resistances are explicit inputs. The model does not infer them from pressure.

### Predict the last use from earlier temperatures

[`probe_study.py`](probe_study.py) takes a named layout, a uniform control with the same material
inventory and a [grid of sensor assumptions](foam_probe.json). It asks whether the candidate absorbs
more heat than the control on the **last contact**. This differs from the layout score, which uses the
weakest contact across the whole duty. The [50 kPa study](../../lab-notebook/cooling-rate/PROBES.md)
includes a counterexample to relying on a single contact.

Run the 1 kPa example below from the repository root. The pressure, thermal properties and local
conductivity assumptions are in the input files. The physical thickness of the probe stays fixed.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
D=docs/delivery/BD-554
python3 -IB "$D/probe_study.py" PUF-PCM5.0 "$D/foam_pu.json" "$D/foam_layout.json" "$D/foam_probe.json" \
  --compression "$D/foam_compression.json" --refine --plan-readings
```

- The profile's possible probe resistances are `face_grid_m2K_W`. The uniform control keeps
  `protocol.contact_resistance`. Start from a layout without surface overrides. Each `cases` entry
  points to its matched `uniform` history by zero-based `uniform_index`. Both use the same freezing
  time and local mixing law. `gain_J_m2` is the candidate's heat intake minus the control's by use.
- The positive-time `trace` separates the probe midpoint, probe mean, both contact faces, instantaneous
  flux, cumulative front heat, probe supply and remaining latent inventory. The probe midpoint is
  the middle cell temperature or the average of the two central cells. It represents an ideal point
  sensor with no additional lag. For an insulated probe, the drop in its **mean** temperature times
  its areal heat capacity gives the transferred heat. A midpoint drop need not do so.
- The matcher uses `probe_center` during contact and optionally `rest_face` on the exposed foam at
  the end of rest. Use a conservative `cell_size_m` for both compressed and relaxed faces. Times at
  or below 1 s, or with sensible diffusion length at most this size in any case, are excluded.
  The last use and its rest never supply readings. Their simulated histories stay available for review.
- `probe_only` and `with_rest_face` count pairs of cases with opposite answers. Each earlier sample
  consists of two temperatures, one for each article. Two cases overlap if all their corresponding
  temperatures differ by at most twice `error_K`, the assumed absolute error per reading. Each prefix
  uses all eligible observations through that use. `best_single_sample` maximizes the smallest
  separation of opposing cases over the sampled channels and times. A zero gap means an exact tie.
  When the simulated cases all give the same answer there are no opposing pairs to distinguish.
- `--plan-readings` picks the fewest paired observations that still separate every opposing pair
  distinguishable with the full schedule. See `reading_plan.samples` for the use, channel and
  time within that stage. Ties favor finishing earlier. Planning uses all scenarios, even when
  `--readings` filters the forecast, and requires 1 to 16 resolved sampling times common to the grids.
  An empty list can mean either no opposing pairs or no separable pairs. Check `opposite_pairs`
  and `indistinguishable_pairs`. The [50 kPa example](../../lab-notebook/cooling-rate/PROBES.md#which-readings-can-we-leave-out)
  shows why a finer grid can leave more cases ambiguous.
- Use `--readings readings.json --plan-next` to choose the remaining measurements after the
  latest supplied observation. On each use the probe samples precede the rest reading.
  `next_plan.samples` uses only histories that fit every previous reading on the same grid.
  A case matching either grid keeps both gain predictions. A sign change therefore remains
  ambiguous even when the compatible thermometer trace comes from only one grid.
  You can request both plans in the same run.
- Add `--readings readings.json` to filter cases using paired readings. The following abbreviated
  example shows the format for the 50 kPa study. Match the specimen, selected profile, pressure,
  contact duration and rest duration. Use the same geometry, preparation and boundary conditions.
  Use numbers start at one. Times are seconds from the start of the named stage.

```json
{
  "source": "Illustrative simulated data, 50 kPa study",
  "specimen": "PUF-PCM5.0", "profile": "loaded-front",
  "pressure_Pa": 50000, "contact_s": 300, "rest_s": 300,
  "samples": [
    {"use": 1, "channel": "probe_center", "time_s": 60, "candidate_K": 302.454, "uniform_K": 302.416},
    {"use": 1, "channel": "rest_face", "time_s": 300, "candidate_K": 293.573, "uniform_K": 293.427}
  ]
}
```

One history must explain every reading within the declared error. If none does, the calculation
refuses. With no readings, every case remains possible. `compatible.last_use` is positive if all
remaining gains are strictly positive, nonpositive if all are at most zero, and ambiguous otherwise.
`--refine` repeats the calculation with twice the cells and half the time steps. Check
`refinement.sign_changes` for the affected case indices. Use `refinement.combined` to retain **both**
predictions for any case matching on either grid. A failed fit on either grid still refuses.
All ranges describe sampled models only. Uncertainty in the actual apparatus, calibration, freezing
curves and thermal contact needs independent measurements.

To assess finer **future** readings, keep the earlier matches fixed. For each opposing pair,
take the largest absolute difference across both articles and all remaining times, then
the smallest such difference across compatible grid combinations. `next_plan.precision`
counts pairs with zero gap. With no times left (`eligible: 0`) every pair has zero gap.
For all other pairs to be distinguishable on the full remaining schedule, twice the future
absolute error must be **strictly below** `smallest_positive_gap_K`. Equality allows overlap.
The witness gives the two case indices, corresponding grids (0 base, 1 finer) and a time of
maximum separation. The gap and witness are null if no positive gap exists. See the
[worked continuation](../../lab-notebook/cooling-rate/PROBES.md#what-should-we-measure-next).

### Does thermometer stability change the foam experiment?

For the published 50 kPa simulations, three paired readings preserve every third-contact
decision made with all eight eligible readings under both error assumptions below. Measure
the loaded-front foam and its uniform control at each step.

1. Read the probe midpoint 60 s into the first contact.
2. Read the exposed foam face at the end of the first 300 s rest.
3. Read the probe midpoint 300 s into the second contact.

Replay the 24- and 48-cell histories directly. [The replay tool](probe_replay.py) checks the
SHA-256 of the [notebook file](../../lab-notebook/cooling-rate/probe.jsonl) before reading
records 4 and 5. It needs no new thermal solve.

```sh
D=docs/delivery/BD-554
python3 -IB "$D/probe_replay.py" --offset-K .008 --both --centres --score
python3 -IB "$D/probe_replay.py" --offset-K .008 --both --centres --case 39
python3 -IB "$D/probe_replay.py" --offset-K .008 --case 49 --take 1:probe_center:60
```

Use `--readings readings.json` or `--readings -` for your own paired observations in the format
above. Check the full protocol and specimen preparation first. For a new simulation add
`--offset-K .008` to the earlier `probe_study.py` command. Its `fixed_sensors` section gives
the conditional result alongside the usual per-reading analysis, including `reading_plan`
or `next_plan` when requested.

The total error stays within ±0.010 K. By default it can vary freely at each reading.
The example allocates ±0.008 K to a constant offset for each channel on each article and
±0.002 K to the remaining error on each reading. This assumes the same probe calibration
across uses, including reconditioning. Each new reading narrows the possible offset interval
in `matches_by_grid`. Empty intervals reject that history. A fit is required on each grid.
Both heat predictions count for each surviving case, including the four cases whose signs
depend on resolution in the initial set.

The planner minimizes the number of paired readings, breaking ties by earliest finish.
With `--both` it preserves every opposing pair distinguishable with all eight readings
under each error model. Of 4,608 pairs, 384 still overlap under free error and 164 under
the assumed fixed offsets. Four overlap even with zero residual error. For the other pairs
the future residual bound must fall strictly below `smallest_positive_residual_limit_K`
to distinguish them all. Equality still allows overlap. Past error bounds stay fixed.

Two probe readings preserve those pairwise distinctions. They lose decisions on unperturbed
finer-grid cases 48, 54, 60 and 66. Add `--centres` to preserve every full-trace decision
on these simulated inputs as well. Checking all 256 subsets gives the three steps above.

| Paired schedule | Free error, resolved / 132 | Fixed offset, resolved / 132 |
|---|---:|---:|
| First probe and first rest | 82 | 82 |
| Both probes | 78 | 92 |
| Both probes and first rest | 82 | 96 |
| All eight readings | 82 | 96 |

There were zero wrong signs and zero missing fits on these **unperturbed simulations**.
The finer grid supplies both the readings and the target and remains among the hypotheses.
These are retrospective Estimated results. They grant no validation. At the endpoints of
the four offset and six residual intervals, 101,346 of 135,168 case and error combinations
lacked a fit on at least one grid, 6,936 stayed ambiguous and 26,886 resolved correctly.
No case resolved across every endpoint combination. These are stress counts, not probabilities.
Run `python3 -IB "$D/test_probe_replay.py"` to reproduce the enumeration and stress checks.

For case 39 the three readings give a positive sign only under the stability assumption
**and on the original resistance grid**. One extra heat solve overturns that decision below.
The `opposing_history` field identifies case 51, with a gain of −5.96 J/m². All its readings
fit within 0.00565 K, but the two candidate probe errors differ by more than 0.004 K.
Check drift and repeatability against a reference across both contacts before relying on
the tighter result. Independently measure third-contact heat on both articles to test it.

### Can a resistance between two simulated points reverse the answer?

**Yes, even with stable thermometers.** At a contact resistance of 0.033 m² K/W, case 39
on the 48-cell grid predicts a third-use gain of +1.92 J/m². At 0.0335 m² K/W the same
three pairs of readings also fit a loss of 2.00 J/m². The 24-cell calculation fits them
with a loss of 2.83 J/m². These are direct heat solves. Both alternatives keep the series
control, 600 s freezing time and 0.01 m² K/W buried interface. The sign is ambiguous.

```sh
export OMP_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
D=docs/delivery/BD-554
python3 -IB "$D/probe_replay.py" --case 39 --both --centres --offset-K .008 --between --check-resistance .0335
python3 -IB "$D/probe_replay.py" --case 39 --both --centres --offset-K .008 --check-opposite
python3 -IB "$D/probe_replay.py" --score --between --both --centres --offset-K .008 | \
  jq '.comparison, .free_error_comparison | {samples, fixed_offset_K, lost, counts: .between.counts}'
```

The last command checks all 132 finer-grid cases on one schedule. `score` retains the sampled
counts. In each comparison, `lost` lists the sampled decisions that become ambiguous between
points. Inspect `cases[].points` and `cases[].between` for the two gain ranges or a missing
fit. To compare your own schedule, replace `--centres` with `--take` and the times below.

For your own measurements replace `--case 39 --both --centres` with `--readings readings.json`.
Add `--both` to keep the free-error comparison even if the assumed thermometer stability
rules out every fit. Inspect `fixed_sensors.free_error`, `between_free_error` with
`--between`, and `direct.combined.free_error` with `--check-resistance`. Each comparison
uses the same readings. If the requested fixed model still has no fit after the requested
calculation, the command returns a refusal and exits 2 even when free error fits. Check
drift against an independent reference before choosing an error model.

Use `--between` alone for a quick sensitivity check. The paired readings constrain **one**
resistance on a single grid throughout. Each interval joins adjacent cases at fixed mixing
law, freezing time and buried interface. Both articles must fit, with one fixed offset per
instrument. The model linearly interpolates each temperature and both grids' heat differences
at the same fraction between cases. It never extrapolates. Interpolation error is unknown.

- `fixed_sensors` still reports the original point calculation, including a refusal if no
  sampled history fits a required grid. Its suggested times optimize only that discrete model.
- `between.intervals` lists all surviving segments on each fitting grid (0 for 24 cells,
  1 for 48). Fraction strings give the exact endpoints for the decimal representations of
  the inputs. The displayed resistances and heat values are rounded. The minimum and maximum
  name the contributing cases, fitting grid, heat grid and permitted offsets.
- `--check-resistance` solves all 12 variants at a new interior resistance on both grids.
  `direct.combined` adds these predictions to the original 132. Check `direct.extra_cases`
  for the paired temperatures, compatible grids and corresponding third-contact gains.
- `--check-opposite` looks for an interior point contradicting a definite sampled sign.
  It prefers matches and gains from the same grid, then takes the midpoint of the widest
  contrary interval. It solves there once per grid. Check `direct.opposing_case` to see
  whether that exact alternative still fits and reverses the sign. A failed check leaves
  other resistances untested. If the planner finds no such point it refuses this check.

Run [the numerical comparison](probe_challenge.py) to see how often the grid matters.
Omit `--midpoints` for a fast replay of the two archived sets. The second command sends a
simulated case back through the readings interface without supplying its target heat.

```sh
python3 -IB "$D/probe_challenge.py" --midpoints | jq '.sets | map_values(map(.summary))'
python3 -IB "$D/probe_challenge.py" | jq '.sets.finer[1].cases[12].readings' | \
  python3 -IB "$D/probe_replay.py" --offset-K .008 --readings - --between
```

Each row counts correct, unambiguous signs from the same three unperturbed pairs. Each cell
gives **free / stable** results with the same ±0.010 K total error. All remaining signs were
ambiguous. No wrong signs, missing fits or target heats outside the predicted ranges occurred.

| Simulated input and target | Cases | Original knots | Linear segments |
|---|---:|---:|---:|
| Original 48-cell cases included in the hypotheses | 132 | 82 / 96 | 70 / 90 |
| Ten new 48-cell resistance midpoints | 120 | 68 / 90 | 54 / 78 |
| Archived 96-cell check near the reversal | 36 | 4 / 8 | 2 / 8 |

The primary comparisons use only the original 24- and 48-cell knots. All 120 midpoint
records had compatible sampled cases even though **none** of their true resistances was
in that set. The segments retained the generating resistance and variant in all 120.
At those simulated settings the largest absolute differences from interpolation on the
48-cell grid were 0.00000929 K or less and 0.0268 J/m² or less. At the 96-cell settings
the differences reached 0.00243 K and 0.557 J/m². These observed differences do not bound
errors elsewhere.

The separate `expanded` result adds the ten midpoints on both grids, then revisits only
the original 132 cases. The 252 simulated possibilities leave 74 / 94 signs resolved.
Targeting one extra solve per changed decision with `--check-opposite` made all 18 flagged
decisions ambiguous (12 free, 6 stable). In 16 of them at least one grid both fit the
readings and predicted the opposite sign. In free-error cases 29 and 35 the finer grid
fit the readings and the coarser grid supplied the opposing sign. In these two cases
`direct.opposing_case.opposite_on_fitting_grids` is empty. Check the grid identities before
attributing an ambiguity to sensor precision alone.

This is a retrospective sensitivity check on a shared model. All results remain Estimated.
Measure the contact resistance under load, check thermometer stability across uses and
record third-use heats independently to test the prediction.
[Save the early forecast and check both signed heat records](PROBE_HEAT.md) against one
history and one calibration. The right heat difference can hide two wrong absolute heats.

### Would measuring the face resistance settle case 39?

**It depends on the reading.** The 50 kPa model has two different thermal resistances. The
probe touches the outer face, and there is a join between layers inside the foam. The same
three temperature pairs fit both choices for that join at a face resistance of 0.0335 m² K/W.

| Layered face, m² K/W | Buried join, m² K/W | Extra third-contact heat, J/m² |
|---|---|---:|
| 0.0329 to 0.0331 | Either modeled value | +0.10 to +13.27 |
| 0.0335 | 0 | +7.56 to +8.56 |
| 0.0335 | 0.01 | −3.07 to −2.01 |
| 0.0335 | Either modeled value | −3.07 to +8.56 |

The limits round outwards. They are the same for both sensor assumptions here. At 0.0335
the earlier negative heat calculation used the resistive join. Keeping the perfect join as
well changes the answer to undecided. The table uses linear interpolation between simulated
**face** resistances. The model makes no prediction for intermediate **buried** resistances.

```sh
D=docs/delivery/BD-554
python3 -IB "$D/probe_replay.py" --case 39 --offset-K .008 --both \
  --take 1:probe_center:60 1:rest_face:300 2:probe_center:300 --layered-face-m2K-W 0.0335 0.0335
```

Replace the two limits with your independent range under load. It must lie inside 0.030 to
0.040 m² K/W, including endpoints. Using the same value twice asks a hypothetical question
with no resistance error. Keep one value through all three contacts. The uniform control
stays at 0.005 m² K/W. To carry the limits in a readings file, add
`"layered_face_m2K_W": ["0.0329", "0.0331"]` alongside `samples` and give the sources for
all inputs in `source`. Use decimal strings with up to 18 places. Supply the range only once.

- `between` and `fixed_sensors` use the temperatures alone. `conditioned` intersects every
  surviving interpolated history with the supplied range. With `--both`, compare
  `conditioned_free_error` too. A missing fit on either grid refuses the requested
  comparison and exits 2, even when the unrestricted or free-error model fits.
- `by_interface` separates the modeled joins. A join fitting just one grid can affect the
  overall limits. Its own comparison requires both grids. `exact_J_m2` gives the bounds
  as fractions. Use `--check-resistance` separately to add a new simulated point.
- In a retrospective check, we supplied each of the 132 simulated cases with its own face
  resistance ±0.0001 m² K/W, intersected with the archive domain. That settled 116 signs
  under either error model, up from 70 free or 90 stable with temperatures alone. Of the
  remaining 16, eight gave opposite definite signs for the two joins. The same counts held
  at exact resistance. Run `test_probe_segments.py` and `web/src/experiments.test.ts` to
  check the intervals and counts. These synthetic limits establish no instrument precision.
  Check the interface and sensor stability independently and measure both third-contact heats.

### Which remaining temperature pairs are worth reading?

After one pair, a useful question is how much uncertainty the remaining readings can
remove. The following example uses **simulated** readings from 60 s into the first contact.
Each channel on each article keeps the same unknown offset within ±0.008 K. Each reading
can also vary by ±0.002 K.

```sh
D=docs/delivery/BD-554
python3 -IB "$D/probe_replay.py" --case 24 --take 1:probe_center:60 \
  --offset-K .008 --both --plan-between future | \
  jq '.between.follow_up | {status, heat_span: (.heat_span |
       {samples, current_J_m2, ceiling_J_m2, attained_J_m2})}'
```

Read the probe at 300 s of the first contact, the face after 300 s of the first rest,
then the probe at 10 s of the second contact. Use both articles each time. The original
heat interval spans 76.52 J/m². With those three extra pairs it can span at most **43.91 J/m²**
(rounded up). One example still spans 43.90 J/m² even with all six remaining pairs. The
exact bounds coincide. The sign can still be ambiguous.

Use `--readings FILE` or `--readings -` for the same protocol with your own pairs.
`future` offers only times later than the latest reading. `archive` also considers
unread pairs from earlier in a recorded run. Recover an earlier reading only if the log
exists. Never use a third-contact temperature here. Supply a face resistance range as
above to plan from `conditioned` instead of `between`. With `--both`, read the corresponding
`_free_error` result for the same total error with no stability assumption.

- `follow_up.status` is `resolved` when the existing readings settle the sign.
  `separating` gives the fewest extra pairs that settle it for **every** record that
  still fits both grids. Ties prefer the earliest finish. The sign itself depends on
  the new readings. Run the fit again with those readings. If either grid loses all
  fits, the comparison refuses.
- `ambiguous` supplies a `witness`. Both histories can give every listed additional
  reading, yet one permits positive heat gain and the other nonpositive gain. The
  example uses exact fraction strings in kelvin and J/m². Rounding them can break a
  boundary fit. Actual readings may still resolve the sign.
- In that case `heat_span.samples` gives the fewest extra pairs preserving the same
  worst-case **ceiling** on interval width as all eligible pairs. An empty list means
  no guaranteed improvement in that ceiling. Every accepted interval is at most
  `ceiling_J_m2` wide under the model. The ceiling considers even two histories on
  one grid that might have no matching record on the other. The separate
  `heat_span.example` fits both grids and leaves at least `attained_J_m2` of uncertainty.
  If the two bounds differ the worst width is bracketed. Read `exact_J_m2` for comparisons.

For example, at a hypothetical face resistance of 0.0335 m² K/W, case 39 from the
three-pair example above remains ambiguous even with the complete log.

```sh
python3 -IB "$D/probe_replay.py" --case 39 --offset-K .008 --plan-between archive \
  --take 1:probe_center:60 1:rest_face:300 2:probe_center:300 \
  --layered-face-m2K-W .0335 .0335 | jq '.conditioned.follow_up.witness'
```

The two fits at half a step between cases 38 and 50, and 39 and 51, use different
buried joins. One allows about +7.77 to +8.56 J/m², the other −2.85 to −2.02 J/m².
Measure the join and both third-contact heats independently. All bounds here assume
linear interpolation of the simulated histories and exclude interpolation error.
They establish no physical precision or validation.

### Which extra readings recover the eight-pair decisions?

Keep the three pairs above. **Add a probe reading 10 s into the first contact and another
60 s into the second**, on both articles. The first extra reading can instead come 10 s
into the second contact. Both schedules finish at the end of contact two. No single
addition preserved all the signs obtained from eight pairs under both error assumptions.

| Simulated inputs | Cases | Three pairs, free / stable | Five or eight pairs, free / stable |
|---|---:|---:|---:|
| Original 48-cell | 132 | 70 / 90 | 72 / 92 |
| New 48-cell midpoints | 120 | 54 / 78 | 56 / 80 |
| Archived 96-cell | 36 | 2 / 8 | 2 / 8 |

Counts are resolved signs under linear interpolation. Every other sign remained ambiguous.
In this comparison every target heat fell within its predicted range. Reproduce the search
and replay one of the newly resolved free-error cases with the five selected pairs.

```sh
python3 -IB "$D/probe_challenge.py" --midpoints --extend | jq '.extension'
python3 -IB "$D/probe_replay.py" --case 48 --between --take \
  1:probe_center:10 1:probe_center:60 1:rest_face:300 2:probe_center:60 2:probe_center:300
```

The search compares all 32 ways to extend the triple. Bit zero of each mask selects
the first entry of `optional`. Each group lists the case indices that lose a decision
in `misses_by_mask`. Adding readings can only narrow the gain range. When three and eight
pairs agree and both grids have a fit, every intermediate set must agree too. The search
therefore tests each mask on changed cases and rechecks the chosen mask on **all** cases.
This post hoc choice preserves signs on these simulated inputs only. It says nothing
about the best schedule from scratch, the exact heat range or performance on measured data.

## Buried sensor and real robot contacts

For a short sensible contact use `python3 -IB "$D/sensor.py" sensor.json`. Example inputs follow.

```json
{
  "times_s": [0.1, 0.5, 1, 2, 5], "probe_K": 303, "target_K": 295,
  "probe_effusivity": 1000, "target_effusivity": 400,
  "resistance": 0.001, "beta": 0.4
}
```

Both bodies are homogeneous and semi-infinite. Effusivity is √(kρc) in J/(m² K √s). The effective
sensor depth parameter β is depth divided by twice the square root of probe diffusivity, in √s.
At zero contact resistance, the fraction of initial temperature difference seen at the sensor
is `e_target / (e_probe + e_target) × erfc(β / √t)`. With resistance, the solution includes the
time-dependent interface drop. The implementation uses the scaled complementary error function.
The flux and integral refer to the interface. The sensor temperature refers to the specified depth.

Replay the [Bhattacharjee, Clever, Wade and Kemp robot data](https://github.com/Healthcare-Robotics/thermal-ambiguity-ToH/tree/70dbe35c6096b3793ed0565656d6ff2a30fdcf5a/robot_study/test)
with `python3 -IB "$D/contact_replay.py" /path/to/robot_study/test`. Use the original 270 robot
files outside Git. The reader checks the aggregate digest before extracting the numeric buffers.
It never unpickles objects. Only the robot traces are used.

The [study](https://arxiv.org/abs/2012.02176) supplies separately calibrated effusivities of
892 for the probe, 23,664 for aluminum and 331 for pine. Use the first force reading above 2 N
to locate contact. Average from 0.7 to 0.3 s before that event for the active sensor and the
temperature proxy for the target. Use the passive sensor for ambient and the cold block channel
for chilled wood. Fit one shared β and resistance on the 30 aluminum trials in groups 1–10.
Predict the next 5 s at 200 Hz for all other trials. Freeze predictions before scoring. The replay
checks all 1,000 readings per trace and compares the forecast digest with the original. Floating-point
or serialization differences can change that digest. When `matches_frozen_bytes` is false, errors
remain available and each `passes` field is null. The pooled result never has a pass criterion.

| Held-out condition | Trials | Constant sensor MAE | Nominal model MAE | Calibrated model MAE |
|---|---:|---:|---:|---:|
| Aluminum | 60 | 1.290 K | 1.581 K | 0.140 K |
| Ambient wood | 90 | 0.294 K | 0.776 K | 0.094 K |
| Cold wood | 90 | 1.605 K | 3.034 K | 0.213 K |

The nominal model used the published effusivities with β and resistance from the example.
The calibrated predictions met the preselected ≤0.5 K criterion in each condition and reduced
both wood errors by at least 25% against both the constant sensor and a metal-only response.
The fit reached the resistance floor and is poorly conditioned. Neither the inferred resistance
nor a unique physical sensor depth is established. These are correlated measurements from one
session, with label masking by the analyst. The paper and apparatus were known. This evidence
concerns the observed sensor temperature only. It cannot qualify heat flux, cycling or foam.
