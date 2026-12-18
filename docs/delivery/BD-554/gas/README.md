# Two gas-blending paths to test a density meter

**Estimated, unmeasured formulation.** A proposed He/Ar/CO₂ reference set changes sound
speed at nearly constant mass density, then changes mass density at nearly constant sound
speed. This addresses a real [measurement problem in vibrating gas density meters](https://www.tuvsud.com/en-gb/-/media/regions/uk/pdf-files/event-documents/gfmw-2024/technical-papers/1-single-phase-1-christian-hagenvik_equinor.pdf#page=17).
Use the set to test whether a meter mistakes an acoustic shift for a density change.

## The proposed route

Use two different pairs of end mixtures. Within each pair, **equal numbers of moles**
of the two end mixtures reproduce the same center, giving two independent preparation
routes and a check on composition. Moving away from the center changes CO₂ by up to
eight mole percentage points. The accompanying helium change depends on which physical
quantity we want to keep steady. Argon supplies the balance.

| Gas standard at 300 K and 100 kPa | CO₂ mol% | He mol% | Ar mol% | Speed, m/s | Density, kg/m³ |
|---|---:|---:|---:|---:|---:|
| Center | 50.36945 | 38.98947 | 10.64108 | 353.12 | 1.12358 |
| Hold speed, lower CO₂ | 42.36945 | 36.62402 | 21.00652 | 353.33 | 1.14409 |
| Hold speed, higher CO₂ | 58.36945 | 41.35491 | 0.27563 | 353.31 | 1.10306 |
| Hold density, lower CO₂ | 42.36945 | 38.04538 | 19.58517 | 356.54 | 1.12359 |
| Hold density, higher CO₂ | 58.36945 | 39.93356 | 1.69699 | 350.07 | 1.12359 |

Table precision identifies the calculation. It does not establish achievable tolerances.
The [design calculation](blends.py) finds two directions in composition space by
canceling the first derivative of the chosen response at the center. Each direction
can be traversed with a single proportioning variable. The ratio of the helium change
to the CO₂ change is 0.29568 for steady speed and 0.11801 for steady density.

**Why it could work.** In a dilute gas, density depends mainly on mean molecular mass.
Sound speed depends on both mass and the heat capacity ratio. Trading argon for a
balanced mixture of helium and CO₂ can preserve mass while activating CO₂ bending
modes. A different helium proportion compensates the acoustic change instead.

The center came from a *failed* temperature-sensor screen. The first model matched
nitrogen's speed and density at 300 K. In matched sealed cells it predicted relative
frequency offsets of +0.491% at 270 K and −0.428% at 330 K. Both missed the original
0.5% magnitude goal. Suspending vibrational equilibrium moved its 300 K estimate from
353.12 to 365.39 m/s. A real resonator can have significant dispersion and attenuation.

### After the experimental reveal

The two paths are a follow-up hypothesis. The five compositions were locked before
running [CoolProp 7.1.0 HEOS](https://coolprop.org/fluid_properties/Mixtures.html) as
a second model at the same mole fractions. The two models share some input information.
Neither model measured the ternary system. All percentages below are relative to each
model's own center. Drift is the larger absolute endpoint deviation.

| Path | Peng–Robinson | HEOS | Proposed criterion |
|---|---:|---:|---:|
| Hold speed, density span | 3.652% | 3.719% | ≥3% |
| Maximum speed drift | 0.060% | 0.073% | ≤0.10% |
| Hold density, speed span | 1.831% | 1.799% | ≥1.5% |
| Maximum density drift | 0.0009% | 0.031% | ≤0.10% |

[Stress test](stress.py) independently perturbs He and CO₂ in each end mixture
and the center, compensating in Ar. At ±0.01 mole percentage point the largest
sampled drift in either model is 0.090%. At ±0.05 point it reaches 0.175%. The
discrete grid does not bound all errors. Lot-specific molar masses, temperature,
pressure, water content, helium loss and instrument frequency still matter.

**Decisive measurement.** Have a qualified gas metrology lab independently characterize
the five coded mixtures, both equal-mole pools and a pure N₂ comparator. Measure density
by a method independent of acoustics, then measure sound speed and attenuation at the
intended meter frequency and a second frequency. Randomize order and repeat preparations.
Require agreement of both pools with the independently prepared center. Require both
spans and both drift limits above after accounting for measurement uncertainty.
If a criterion is unresolved, withhold the calibration claim. Record the meter indication
separately. A shifted reading at constant measured density is the signal of interest.

Acoustic gas analysis [has prior art](https://patents.google.com/patent/US5060506A/en).
A limited search did not locate this exact five-blend proposal. No claim of invention,
new molecule, certified mixture, lab safety or commercial suitability follows.

## Tests on published measurements

[Protocol](PROTOCOL.md) and [forecast](forecast.py) were frozen before opening the
sound speeds. The [density trial](density.py) followed the sound reveal with the
original equation of state unchanged and a fresh set of masked papers. Each row counts
once including repeats. Full-study success required mean absolute relative error (MARE)
at most 1%, at least 90% of rows within 2%, and lower MARE than the equilibrium ideal
gas. Only the Ar/CO₂ acoustic study passed the full screen.

| Experiment | Within 2% | MARE | Ideal MARE | Worst error |
|---|---:|---:|---:|---:|
| [Ar + CO₂ sound](https://trc.nist.gov/ThermoML/10.1016/j.jct.2016.03.036.html) | 146/149 | 0.498% | 4.629% | 5.860% |
| [CH₄ + He sound](https://trc.nist.gov/ThermoML/10.1016/j.jct.2019.07.011.html) | 130/223 | 1.691% | 4.412% | 3.209% |
| [Compressed N₂ and dry air sound](https://trc.nist.gov/ThermoML/10.1021/acs.jced.6b00720.html) | 0/211 | 7.715% | 35.365% | 12.609% |
| [Ar + CO₂ density](https://trc.nist.gov/ThermoML/10.1021/acs.jced.6b00687.html) | 24/57 | 2.610% | 14.215% | 8.482% |
| [CO₂-rich binary density](https://trc.nist.gov/ThermoML/10.1021/acs.jced.6b00120.html) | 22/38 | 1.780% | 19.062% | 4.178% |
| [CO₂ + N₂ + Ar density](https://trc.nist.gov/ThermoML/10.1021/acs.jced.5b00625.html) | 111/150 | 1.489% | 27.954% | 5.085% |

* At up to 1 MPa, **28/28** acoustic and **13/13** density observations were
  within 1%, with respective MARE of 0.115% and 0.259%. Both low-pressure screens
  passed. Only two studies of each type had points in this range. The lowest
  measured pressures were about 0.45 MPa for sound and 0.49 MPa for density.
  The proposed 0.10 MPa test extrapolates below those ranges.
* At the lowest Ar/CO₂ pressure, 451.922 kPa and 400.202 K, the prediction was
  328.782 m/s against 328.787 m/s measured. Suppressing vibrations gave 344.870 m/s
  and reduced the study's 146 hits to zero. The authors flag acoustic relaxation.
  Conversely the same suppression *improved* CH₄/He to 210/223. This comparison
  does not distinguish relaxation from cancellation of modeling errors.
* All high-pressure nitrogen and air speeds were underestimated. At 100.175 MPa
  and 374.9992 K the nitrogen prediction was 729.78 m/s against 811.03 m/s.
  Even the low-pressure MARE can exceed our proposed 0.10% differential tolerance.
  Whole-curve accuracy and precision of a difference are distinct tests.

### Evidence and implementation

The [Rust/WASM calls](mass.ts) produce formula mass enclosure receipts. Midpoints
supply molar masses. [Route checks](route.ts) issue seven illustrative inventories.
The route requests molecular graphs for `[Ar]`, `[He]` and CO₂. The original WASM
refused both neutral atoms with `FCHEM-IO-SMILES-VALENCE` because the table
lacked those rows. Only that precise refusal permits the illustrative single-element
grade fallback with a content hash. Check `graphStatus` and `specs` in the output.
An engine with both zero-valence rows should return three zero statuses and no grades.
Switching ingredient identities can change recipe IDs even when masses stay fixed.
No supplier lot is implied. The computed masses are one-mole accounting examples.
They are not preparation instructions.

The gas solver is an independent Python research calculation using the same
Peng–Robinson coefficients as FrankenSim `fs-thermochem` at
`dca8bbb841e4f1303660983800cd6b8f6343fa16`. There was no native build.
Pure critical inputs come from [CoolProp v7.1.0](https://github.com/CoolProp/CoolProp/tree/v7.1.0/dev/fluids).
The vibrational term sums quantum oscillator heat capacities using NIST fundamentals
for [CO₂](https://cccbdb.nist.gov/exp2x.asp?casno=124389&charge=0),
[CH₄](https://webbook.nist.gov/cgi/cbook.cgi?ID=C74828&Mask=800),
[N₂](https://cccbdb.nist.gov/exp2x.asp?casno=7727379&charge=0) and
[O₂](https://cccbdb.nist.gov/exp2x.asp?casno=7782447&charge=0).
No target speeds, measured densities or fitted pair coefficients enter the forecast.
At fixed composition the calculation takes the isentropic derivative of pressure
with respect to density. An [independent numerical derivative](check.py) using
constant entropy reproduced all 576 distinct acoustic states within 5.1e-10 relative.
This is a numerical check on one model, not physical validation.

These were historical operator-masked tests. Design variables and metadata were
visible. Prediction ran separately on sorted inputs. Removing outcomes and reordering
records did not change the projection. Local hashes cannot establish external custody
or exclude prior training exposure. Bead `fc-bd-001-rrnkt` records [sound](frozen.sha256)
in comment 1601, [density](density.sha256) in 1603 and the post-reveal blend check in
1604. All six articles are now exposed.

### Reproduce

Set `C="$PWD/docs/delivery/BD-554/gas"` at the repository root. Use a fresh private
directory on the build SSD, with the six exact ThermoML JSON snapshots in `quarantine/`
named by DOI suffix plus `.json`. The two papers from JCT use the 10.1016 prefix,
the other four 10.1021. Snapshot hashes are in [inputs.py](inputs.py) and
[density.py](density.py). The original runs used Python 3.15 for the forecasts and
the existing WASM in `web/wasm/pkg`. Changes of interpreter, libm or source bytes
can invalidate a commitment. Preserve the original files.

```sh
set -eC
mkdir blind
bun "$C/mass.ts" > blind/mass.json
python3 -IB "$C/inputs.py" > blind/conditions.json
(cd blind && python3 -IB "$C/forecast.py" > predictions.json)
python3 -IB "$C/density.py" project > blind/densities.json
(cd blind && python3 -IB "$C/density.py" predict > rho.json)
python3 -IB "$C/blends.py" > blends.json
bun "$C/route.ts" > routes.json
python3 -IB -Werror "$C/check.py"
```

With CoolProp 7.1.0 installed in a separate Python 3.13 environment, run
`compare.py`, `stress.py` and `explore.py` from the same directory using the
absolute script paths. The last creates a standalone `explorer.html` exclusively.
The comparison assumes a gas branch, without a phase stability calculation.
