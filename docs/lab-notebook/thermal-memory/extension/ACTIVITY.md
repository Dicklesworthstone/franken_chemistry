# Can we predict the last crystal from liquid free energies?

> Forecast order is asserted for diacid.
> Git history cannot establish that these predictions preceded access to the outcomes.

**Both models missed the eutectic target.** In nine masked binary diacid systems the ideal
liquid predicted 116 of 121 interior temperatures within 3 K. It also identified the reported
solid species every time. The decisive gap was where the two liquidus branches meet. There the
study provided very few constraints. The new solver can use independent mixing energies or cell
spectra to challenge either model. The study did not provide these inputs.

[Calculator](#calculator) · [Forecast](diacid_trial.py) · [Scoring](diacid_score.py) · [Replay](#replay)

## Where a measurement would change the answer

Test **adipic acid + sebacic acid at 100 kPa**, with adipic acid mole fraction **0.45545**.
Identify the last equilibrium crystal as the sample melts. Record its composition and structure,
check the liquid composition, and distinguish the final disappearance from the first melting event.

| Conditional prediction at that composition | Last solid | Last-solid temperature |
|---|---|---:|
| Ideal liquid | Adipic acid | 396.97 K |
| Original UNIFAC | Adipic acid | 398.97 K |
| Simple diagram with the abstract's eutectic composition | Sebacic acid | Undetermined |

This is a **post-reveal experimental design**. For two separate pure solids with one simple eutectic,
the first species persists above its eutectic mole fraction, the second below. The two model switches
are at 0.39691 and 0.38245. The [published abstract](https://trc.nist.gov/ThermoML/10.1021/acs.jced.6b00628.html)
places the switch at 0.514. Choose the midpoint between the reported switch and the nearer prediction.
This maximizes the distance to the nearest switch while both predictions oppose the reported diagram.
Among nine pairs this gives the largest margin, 0.05855 mole fraction. It excludes uncertainty in the
three switch locations. Both solvers also predict adipic acid at 0.42618 and 0.48473. Mixed crystals,
another phase or substantial hysteresis would call the simple diagram itself into question.

## Two other reports test the proposed composition

After selecting the experiment we searched by title and recorded the comparison rule before
reading results from the other studies. Both 2015 reports predate Wang and Hu. We compared
each unfilled binary result separately to the frozen predictions. Convert adipic mass fraction
w to nominal mole fraction (w/M₆)/(w/M₆ + (1−w)/M₁₀), using C = 12.011, H = 1.008 and O = 15.999.
The signed errors below are prediction minus report. Neither study supplies a phase assay at our
proposed composition in the accessible text.

| Binary source | Nominal adipic mole fraction | Ideal error in x | UNIFAC error in x | Ideal error in K | UNIFAC error in K |
|---|---:|---:|---:|---:|---:|
| [Garkushin et al., DTA](https://butlerov.com/files/reports/2015/vol42/6/115/15-42-6-115-19_07_201652.pdf) | 0.54405 | −0.14714 | −0.16160 | −0.748 | +0.434 |
| [Seki et al., before graphite](https://doi.org/10.1016/j.solmat.2015.05.003) | 0.56092 | −0.16401 | −0.17846 | +3.252 | +4.434 |

Both forecasts missed both compositions at 0.05 tolerance and got 1/2 temperatures within 3 K.
If these compositions locate a simple eutectic, both put the proposed test on the sebacic side.
The comparison assumes negligible pressure differences. Purity, preparation and the difference
between the nominal load and actual liquid composition could change that inference.

**What can we rule out without fitting?** At a simple eutectic both pure solids coexist with
one liquid. That fixes ln γᵢ = (Gₛᵢ − Gₗᵢ)/(RT) − ln xᵢ. For a symmetric regular solution,
gᴱ = Ωx(1−x), so both ln γ₁/(1−x)² and ln γ₂/x² must equal Ω/(RT) at that point.
The first report requires nominal activity coefficients of 0.746 and 1.359, the second 0.640 and
1.219. Opposite signs of the logarithms are already incompatible with one Ω.

Now vary each pure fusion temperature and heat across the expanded uncertainties in the original
ThermoML record, and independently allow ±3 K and ±0.05 in each reported eutectic. The constant-heat
log saturation is H(1/Tₘ−1/T)/R, so endpoints bound each pure input. Taking the outer range over
all 16 pure corners **before** comparing components gives these conservative necessary intervals.

| Source | Ω/(RT) from adipic | Ω/(RT) from sebacic |
|---|---:|---:|
| Garkushin et al. | [−3.196, −0.227] | [0.127, 2.344] |
| Seki et al. | [−4.512, −0.873] | [−0.286, 1.815] |

**Neither pair overlaps.** Even allowing Ω to depend on temperature cannot make it satisfy
both components at the same point. The widths are sensitivity tests. This result depends on
pure crystals, constant fusion heats, the chosen references and equilibrium. It neither establishes
a liquid mechanism nor rules out composition-dependent interactions.

Two other leads require separate treatment.

* [CN121318705A](https://patents.google.com/patent/CN121318705A/zh) reports a DSC peak 8.4 K above
  onset at a calculated recipe. Its equal-mass example gives about 0.420 for adipic mole fraction,
  whereas the molar masses imply 0.58052. The example labels adipic as A. The two events give
  ideal forecast offsets of −4.848 K (peak) and +3.552 K (onset), and UNIFAC offsets of −3.666
  and +4.734 K. Neither event identifies the last solid. We excluded the calculated optimum from
  experimental composition scoring.
* A [secondary abstract](https://eurekamag.com/research/111/996/111996357.php) for
  [Xie et al.](https://doi.org/10.1016/j.est.2026.125299) lists temperatures for both pairs but
  mislinks the DOI. The implied ideal and UNIFAC offsets are −4.848 and −3.666 K for C6/C10,
  −3.637 and −3.367 K for C8/C10. The C6/C10 temperature matches the patent peak. We could not
  confirm the primary text, specimen independence, endpoint or compositions. These comparisons
  stay separate. The [ternary study](https://doi.org/10.1134/S0036024416060091) also describes
  binaries, but its abstract supplies no additional numerical test.

## What was held out

We used the [Wang and Hu ThermoML record](https://trc.nist.gov/ThermoML/10.1021/acs.jced.6b00628.html)
for saturated straight-chain C6–C10 **dicarboxylic** acids. These are different compounds from the
[Bradley monocarboxylic acids](ACIDS.md). The forecast received the five pure controls from the
same study (normal melting temperatures and molar fusion heats), molecular identities and formulas,
pressure, sorted unique liquid compositions and the [original UNIFAC parameters](https://www.ddbst.com/published-parameters-unifac.html).
The calculation assumes constant fusion enthalpies, negligible pressure shifts to 100 kPa, one
homogeneous liquid and separate pure solids. Each diacid has two COOH and n−2 CH₂ groups.

One operator projected the input, froze the forecast in a separate directory and then scored the
mixture measurements, crystal identities and eutectics. The abstract was withheld too. The scorer
repeats the projection after erasing outcomes and reversing order, rejects an identity swap and
reproduces the forecast. Composition sampling can still reveal study design. There was no independent
custodian. All outputs are **Estimated**, with no admission or grants.

| Model | Interior MAE | Equal-pair MAE | Worst | Within 3 K | Correct single species | Eutectic MAE | Within 3 K |
|---|---:|---:|---:|---:|---:|---:|---:|
| Linear in mole fraction | 6.412 K | 6.366 K | 16.778 K | 37/121 | — | — | — |
| Ideal | 1.238 K | 1.240 K | 4.474 K | 116/121 | 121/121 | 1.560 K | 6/9 |
| Original UNIFAC | 1.322 K | 1.327 K | 5.727 K | 112/121 | 121/121 | 1.942 K | 6/9 |

All 139 rows counted. The 18 pure endpoints each came within 3 K (MAE 0.0495 K, worst 0.801 K).
Neither model abstained or tied. The frozen rule requires both interior MAEs below linear and
at least 75% success separately on temperatures, single species and structured eutectic temperatures.
UNIFAC also had to beat ideal on both MAEs. Both missed the required seven eutectics. The same
three pairs failed for both models, C7/C9, C7/C10 and C8/C10. Ideal interior hits by chain parity
were 37/39 even–even, 64/67 mixed and 15/15 odd–odd. Only one pair was odd–odd.

**Why 121/121 can mislead.** The gap between the closest samples with opposite solid assignments
spans 0.29833–0.40285 mole fraction across the nine pairs. The two predicted switches and the
abstract composition all fall inside each gap. Against the abstract, both predictions come within
0.05 mole fraction only 4/9 times. The C8/C9 abstract entry required reversing component order.

Five of nine abstract temperatures differ from the structured values by more than the expanded
uncertainty listed for the latter. The largest difference is 5.66 K for C8/C10. The two sources
may describe different determinations. Using the abstract instead would give both models 7/9 hits,
with MAEs of 1.582 and 1.828 K. This secondary check leaves the original failures intact.

## Calculator

[thermal.py](../../../delivery/BD-554/thermal.py) accepts four new operations.
The [implementation](../../../delivery/BD-554/thermal_activity.py) separates thermodynamics
from the choice of a model or source of energies.

* `liquid_support` takes a binary `pair`, `pressure_Pa`, `T_K`, `x_first` and `samples`
  such as `[{"x_first":0.5,"mixing_G_J_mol":[-1500,-1490]}]`. Include the target composition.
  Supply simultaneous bounds on **total** molar mixing Gibbs energy, including ideal entropy,
  relative to pure liquids at the same temperature and pressure. The endpoints are zero.
  Optional [pure phase functions](ACIDS.md#fixed-pressure-calculator) add a test against
  precipitation. Alternatively supply `cells` as below, including both pure endpoints.
* `liquidus_from_gibbs` requires those phase functions. Replace the single temperature with
  increasing `temperatures_K` and supply one list of samples per temperature in `tables`, or
  one fixed set of cell spectra. The bracket runs from the warmest excluded liquid to the coldest
  undersaturated liquid. This assumes positive partial fusion heats throughout. Detectable reversals
  and unbracketed transitions are refused. Temperatures between samples are never interpolated.
* `group_phase_curve` is the empirical comparison. Use [phase_curve](PARAFFINS.md#calculator)
  with separate crystals and supply `counts` by identity plus original `parameters` with
  subgroup sizes and directed interactions. See [forecast](diacid_trial.py). It checks analytical
  activities against sampled bulk energies. Neither sampled convexity nor ordinary fusion is
  guaranteed between samples. Phase curves require SciPy.
* `eutectic_requirements` takes `pair`, `pressure_Pa`, `phases`, `temperature_interval_K` and
  `x_first_interval`. It returns the natural-log activity coefficients required by coexistence,
  the two Ω/(RT) intervals and any conflict with pure-liquid stability. Overlap is inconclusive.
  This inverse calculation consumes an observation and never feeds the predictive path.

For stable mixing energy g(x), the [common tangent construction](https://web.gps.caltech.edu/~asimow/tutorial1.html)
gives RT ln a₁ = g + (1−x)m and RT ln a₂ = g − xm for a supporting slope m. The greatest convex
curve below the upper limits must reach all lower limits. At the target, lower g as far as chords
to the other upper limits allow. Then require g + m(z−x) ≤ U(z) at each sampled z. This gives the
outer intercept extrema because further raising g narrows the slope range and raises the minimum
intercepts. Both crystal inequalities must hold for **the same slope**. Testing them separately
can admit incompatible liquid chemical potentials.

Run this synthetic 256-molecule example from the repository root. All configurations have equal
energy and volume. The multiplicity counts placements of A, with no fitted liquid interaction.

```sh
python3 -IB -Werror - <<'PY'
import json, math, subprocess, sys
def phase(g, h):
    return dict(g_ref_J_mol=[g,g], h_J_mol=[[h,h],[h,h]])
pure = dict(pressure_Pa=100000, grid_K=[200,400], liquid=phase(4000,12000),
            crystals={"alpha":phase(0,0)})
cells = [dict(counts=[i,256-i], states=[dict(energy_eV=0, volume_A3=25600,
                                             degeneracy=math.comb(256,i))]) for i in range(257)]
req = dict(operation="liquidus_from_gibbs",
           inputs=dict(pair=["A","B"], pressure_Pa=100000, x_first=.5, phases=dict(A=pure,B=pure),
                       temperatures_K=[230,262.5,262.8,263,280], cells=cells))
cmd = [sys.executable, "-IB", "-Werror", "docs/delivery/BD-554/thermal.py", "-"]
print(subprocess.check_output(cmd, input=json.dumps(req), text=True))
PY
```

The last-solid bracket is **262.5–263 K** with 262.8 K unresolved. The ideal bulk limit is
12000/(40 + R ln 2) = 262.22 K. The finite cell has mixing entropy R ln C(256,128)/256.
Use consistent microstate counting, volumes in Å³ and energies in eV per cell. The solver cancels
common species energy offsets before summing states. Sampling, bulk convergence, missing phases
and numerical error remain outside the input intervals.

The post-reveal `--audit` path supplies only three bulk free energies per temperature to the
bracket solver, using the same pure controls and group parameters as the analytical forecast.
All 121 analytical temperatures lie in their brackets after 14 subdivisions from 150–500 K.
Each bracket is 0.02136 K wide. This tests agreement between implementations. Both calculations
can share a physical error.

## What does the butanoic acid contradiction require?

The [earlier test](LATTICES.md#removing-the-pure-inputs) compares two points at 84.5 kPa in
[Noshadi and Sadeghi](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2018.12.035.html).
Both name a butanoic acid crystal. Neither establishes its composition. The temperature intervals
using the reported expanded uncertainties are separated by 3 K.

Let α denote solid activity relative to the stable pure crystal. At equilibrium xγ = α aₛₐₜ.
For positive pure fusion enthalpy, aₛₐₜ increases with temperature. Therefore

`(γ_warm / γ_cold) (α_cold / α_warm) > x_cold / x_warm`.

The required product exceeds **1.53588** at nominal composition. The nominal UNIFAC liquid ratio
is 1.30335, insufficient for pure solids. The stated purity is 99 mass percent by supplier with no
purification. For sensitivity only, assume up to q = 0.01 impurity by mass in each stock, with
nonreacting molecular impurities of at least 18 g/mol. For nominal x and molar masses M of the
acid and S of the partner, the smallest fraction is x(1−q)/(1−q + q[xM+(1−x)S]/18). The largest
occurs when only the other stock is contaminated, entirely by the acid. It is y/(y+(1−q)(1−x))
where y = x + q(1−x)S/M.

This gives a lower bound of 1.44503 on the product. Adding ±0.05 composition and ±3 K temperature
stress still requires more than 1.19155. An ideal liquid with accessible stable pure solid then
requires α_warm < 0.83924 because α_cold ≤ 1. These are conditional bounds. Supplier purity does
not identify impurities, and the nominal activity calculation cannot be transferred to changed
compositions. Independent liquid activities and coexisting solid assays are still needed.

The [exposed comparison](acid_activity.py) uses all ten short-acid pairs and the
[earlier WebBook inputs](LATTICES.md#experiment). Both models accepted all rows.

| Model | Interior MAE | Equal-pair MAE | Worst | Within 3 K | Correct species | Eutectics within 3 K |
|---|---:|---:|---:|---:|---:|---:|
| Ideal | 2.916 K | 3.020 K | 11.221 K | 172/271 | 254/271 | 7/10 |
| Original UNIFAC | 5.034 K | 5.425 K | 21.431 K | 134/271 | 251/271 | 5/10 |

The 10 endpoints have MAE 0.430 K and maximum error 1.300 K in both arms. Keep the ideal
baseline for comparison. The group model has no demonstrated advantage here.

## Replay

Run from the repository root with Python and SciPy. Keep raw sources, projections and output
outside Git. The [WebBook check](webbook_snapshot.py) allows only the documented CDN token
changes. The diacid input SHA256 is `e67d23636f4ae74a37c7a7eb482963b24ab4f7b4025d80a564f6904817bce808`.
The forecast SHA256 is `6880745900b61c502ea6bac2fb6dc8d18960377e9e8ab6072e2ebc7c01fddc59`.
The scorer returns signed errors per observation, source comparisons, numerical brackets in
aggregate and the proposed experiment. The two acid studies remain separate.

```sh
E="$PWD/docs/lab-notebook/thermal-memory/extension"
RERUN=$(mktemp -d "$BUILD_SSD/scratch/acid-replay.XXXXXXXX")
cd "$RERUN" || exit
mkdir quarantine isolated
python3 -IB - <<'PY'
from pathlib import Path
from subprocess import check_output
files = {"unifac.html": "https://www.ddbst.com/published-parameters-unifac.html"}
for doi in ("10.1021/acs.jced.6b00628", "10.1016/j.fluid.2018.12.035"):
    files[doi.split("/")[1]+".json"] = "https://trc.nist.gov/ThermoML/"+doi+".json"
for cas in ("64186","64197","79094","107926","109524"):
    files[f"C{cas}.html"] = f"https://webbook.nist.gov/cgi/cbook.cgi?ID=C{cas}&Mask=4"
for name, url in files.items():
    data = check_output(["curl", "-fsSL", "--max-time", "30", url])
    with (Path("quarantine")/name).open("xb") as f:
        f.write(data)
PY
python3 -IB -Werror "$E/diacid_trial.py" project
cp -n diacid-input.json isolated/
(cd isolated && python3 -IB -Werror "$E/diacid_trial.py" predict)
python3 -IB -Werror "$E/diacid_score.py" --audit
python3 -IB -Werror "$E/acid_activity.py"
```

From that same directory run
`python3 -IB -Werror "$E/diacid_score.py" --reported "$w" "$temperature_C"` for each external report.
Use the published adipic mass percentage divided by 100 for w, and the unfilled binary melting
temperature in degrees Celsius. This mode checks the input and forecast digests again.
