# Replaying the acoustic liquid challenge

[Results and proposed experiment](RESULTS.md) · [First freeze](frozen.sha256) ·
[Second freeze](transfer.sha256) · [Third freeze](ternary.sha256)

From the repository root on a machine with Python 3.11+ and curl, set BUILD_SSD to a private volume
with an existing scratch directory. Use the first command to retrieve nine DOI records from NIST or
the second for offline replay with those same source files. Each creates a new private directory,
prints its path and retains the raw JSON there in quarantine. No Rust build or legacy private parameter
files are needed. The original calculation ran on macOS with Python 3.15.0. Byte comparison can fail
on a different Python, math library or source revision. Inspect differences before trusting a replay.

```sh
python3 -IB docs/lab-notebook/acoustic/replay.py
python3 -IB docs/lab-notebook/acoustic/replay.py --raw "$RAW"
```

RAW must contain files named by the DOI suffix plus .json, such as je060052p.json. Keep raw tables,
pure properties, extracted stocks and row joins outside the repository. The notebook contains only
authored code, protocols, digests, derived estimates, comparisons and identifiers.

## What the calculation does

The historical predictor ran with the original [surface optics](../surface/transfer.py),
[mixing](../../delivery/BD-554/mixing.py) and [liquidus](../../delivery/BD-554/liquidus.py) routines.
The first freeze includes the hashes of two unrelated private inputs loaded by the old vapor calculation.
The replay checks the original source digest and extracts the exact optics function using Python's AST.
This avoids importing that unrelated initializer. It copies the two numerical modules unchanged.
It checks all nine source hashes, rebuilds three input files, tests masking, verifies five frozen
prediction files and compares six result files byte for byte. The manifest paths describe the
original private working directory. The parent notebook's SHA256SUMS covers the public archive.

For mole fractions x, molecular masses M, pure densities ρ and speeds c, use mass fractions proportional
to xM and volume fractions φ proportional to xM/ρ. The additive density is total mass divided by
the sum of constituent volumes. The [Lorentz–Lorenz calculation](https://link.springer.com/article/10.1007/s10953-023-01317-9)
averages (n²−1)/(n²+2) by φ then inverts it. The [Wood-type estimate](https://netl.doe.gov/projects/files/EvaluationofCFDCommercialPackagetoModelingAcousticWavePropagationBubblyLiquidColumn_112723.pdf#page=18)
uses the inverse square root of predicted density times the volume mean of 1/(ρc²).
That effective-medium assumption is an approximation for molecular solutions.
[Nomoto](https://www.jstage.jst.go.jp/article/jpsj1946/8/4/8_4_553/_article/-char/en)
cubes the volume mean of the cube roots of pure speeds. All methods assume one liquid phase.
No reaction, excess-volume law, molecular simulation or phase split is inferred. The terms “pure” and
“stock” describe the information supplied. Both use experimental inputs.

For a pair with characteristic impedances Z = ρc, the mismatch is twice their absolute difference
divided by their sum. For three cells take the extreme pair. The nominal one-way time in microseconds
is 10,000/c with c in m/s and a 10 mm path. The reported uncertainty stress tests use the archive
compiler's 95% expanded widths for individual quantities. Their simultaneous extremes are sensitivity
scenarios. They are neither joint confidence intervals nor bounds on future samples.

## Reading the evidence

All times are UTC on 13 December 2026. The digests were recorded locally in fc-bd-001-yzzdo
before their respective reveals. The next manifest includes the previous manifest's digest.

| Stage | Time | Manifest SHA-256 |
|---|---|---|
| [Initial six papers](protocol.md) | 23:04:52 | `080f90c95c7ba88204267cd0618f034febeb98a6f170165d06da65058eba0cdb` |
| [Two transfer papers](transfer.md) | 23:09:09 | `b31e545f0a67bb28be559966248d3472672876466d5e847a6d8d559c769c481a` |
| [Ternary study](ternary.md) | 23:12:16 | `018ed88e20ae338fb29c5778d129ddb6ad74f339da581ae2ebb0956520bdd0f5` |

The experimenter had file access. Search tooling filtered results to identifiers before display.
The splitters parse entire source documents but expose only allowed inputs and locators to the
predictors. [Mask test](mask_test.py) repeats extraction with withheld PropertyValue fields absent.
No access-control boundary excludes prior exposure or training knowledge. Each subsequent design
used earlier lessons. Now all outcomes are exposed. A prospective blind trial requires new measurements
and an independent custodian. Give the predictor only prespecified controls and operating conditions,
freeze all results including refusals, then have the custodian run a fixed scorer once.

In each forecast, use the DOI and zero-based row in the corresponding masked input. The input has
per-property locators with the ThermoML block number, zero-based NumValues index and frequency where
applicable. The ternary input uses block and index. Compare with the corresponding archive JSON.
The analysis groups rows within papers, and several publications share authors.

| Study | System or role | Extraction and numerical record |
|---|---|---|
| [je060052p](https://trc.nist.gov/ThermoML/10.1021/je060052p.html) | Two acetates with ethyl lactate | [Masked extraction](split.py) · [Predictions](isolated/predict.py) |
| [je900481e](https://trc.nist.gov/ThermoML/10.1021/je900481e.html) | Alcohols and ethyl lactate | [Duplicate check](audit.py) |
| [je0502142](https://trc.nist.gov/ThermoML/10.1021/je0502142.html) | Propanol and branched alcohols | [Pair selection](isolated/design.py) |
| [je030218b](https://trc.nist.gov/ThermoML/10.1021/je030218b.html) | Component conflict | [Sensitivity](audit.json) |
| [je0500330](https://trc.nist.gov/ThermoML/10.1021/je0500330.html) | Methanol or ethanol and 2-methyl-1-butanol | [Scorer](score.py) |
| [j.jct.2018.08.029](https://trc.nist.gov/ThermoML/10.1016/j.jct.2018.08.029.html) | Four temperature trajectories | [First scores](scores.json) |
| [j.jct.2018.07.013](https://trc.nist.gov/ThermoML/10.1016/j.jct.2018.07.013.html) | Eight lactate systems | [Input](transfer_mask.py) · [Predictions](isolated/transfer_predict.py) · [Midpoint](isolated/bridge.py) |
| [je900274n](https://trc.nist.gov/ThermoML/10.1021/je900274n.html) | Three ether systems | [Scorer](transfer_score.py) · [Scores](transfer_scores.json) |
| [j.tca.2005.04.030](https://trc.nist.gov/ThermoML/10.1016/j.tca.2005.04.030.html) | Water, ether and alcohol | [Input](ternary_mask.py) · [Predictions](isolated/ternary.py) · [Scorer](ternary_score.py) |

[Revised design](redesign.py) and [timing diagnostic](timing.py) are post-reveal analyses.
The revision picks a new pair from measured binary endpoints, then searches 9,999 fast-stock mass
fractions to minimize the largest timing offset over three stock models. The 48 corners combine three
models and the 16 sign combinations on four endpoint measurements. These results do not enter the
first, second or third forecast files.
