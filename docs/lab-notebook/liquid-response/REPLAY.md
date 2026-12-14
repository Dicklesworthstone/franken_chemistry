# Reproduce the liquid response tests

[Findings](RESULTS.md) · [Model and synthetic input](../../delivery/BD-554/README.md#liquid-response)

Run from the project root with Python 3.11 or later and curl. The original machine used macOS and Python
3.15.0. Set BUILD_SSD to a private volume with a scratch directory. Run one of the following commands.
The first fetches 23 NIST ThermoML records, including eight earlier binary studies. The second expects
those JSON files in RAW named by DOI suffix, such as je5009334.json.

```sh
python3 -IB docs/lab-notebook/liquid-response/replay.py
python3 -IB docs/lab-notebook/liquid-response/replay.py --raw "$RAW"
```

Each replay uses a fresh private directory and retains the raw files in quarantine. Keep them, pure
controls, fitted binary curves and joined outcomes outside Git. Python or math library differences
can affect final digits. A changed source, input or numerical result stops the replay.
[Replay script](replay.py) compares bytes and also checks the live model against the first frozen
version. [Original source](original/liquid_response.py) preserves the first model before adding
the reduced interpolation option. The relative paths inside each manifest refer to private scratch.

## Three local freezes on 13 December 2026

The manifest digests were posted in Beads fc-bd-001-dta81 before the corresponding reveals.
Each later manifest includes the preceding digest. Times are UTC.

| Time | Manifest | SHA-256 |
|---|---|---|
| 23:45:16 | [First](freeze.sha256) | `ba5cbf9847c5f4bb118fe284182dd52df126a9cb578b98e0355a4b60617f60e2` |
| 23:49:19 | [Second](sparse.sha256) | `7e3cb89e04de1138b28304a73dfd3560d25baba20b89299de3cc42c3c85f0035` |
| 23:53:16 | [Third](stress.sha256) | `5a3f0527bbf887258139a816798285fd1456b402b1a8a5dfa740bfcf19bee618` |

For each test, searches were filtered to identifiers before display, followed by inspection of titles,
system identities, controls and condition grids. The software parses entire files to separate outcomes.
A second pass rebuilds the same inputs after removing all withheld property fields from memory.
The predictors see the inputs and a digest of the source, with no target values. File access was local
and unrestricted. This cannot rule out prior awareness, model training exposure or other sources of
dependence. The three tests build on each other. Use fresh data and an independent custodian for
prospective confirmation. All 15 studies are now exposed.

| Trial | Protocol and results | Sources |
|---|---|---|
| Ternary sound and density | [Protocol](protocol.md) · [Forecasts](forecast.json) · [Scores](scores.json) | [Anwar](https://trc.nist.gov/ThermoML/10.1021/acs.jced.7b00429.html), [Fatima](https://trc.nist.gov/ThermoML/10.1021/acs.jced.8b00176.html) |
| Ternary index and density | [Inputs](mask.py) · [Models](forecast.py) · [Reveal](score.py) | [Acetone and ethanol](https://trc.nist.gov/ThermoML/10.1021/je050010l.html), [ethyl acetate](https://trc.nist.gov/ThermoML/10.1021/je050538q.html), [benzyl acetate](https://trc.nist.gov/ThermoML/10.1021/je201009c.html), [methanol and acetone](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2018.10.024.html) |
| One control per pair | [Protocol](sparse.md) · [Forecasts](sparse_forecasts.json) · [Scores](sparse_scores.json) | [Pereiro](https://trc.nist.gov/ThermoML/10.1016/j.jct.2007.02.008.html), [González](https://trc.nist.gov/ThermoML/10.1021/je901020a.html), [Alfaro](https://trc.nist.gov/ThermoML/10.1016/j.jct.2009.08.016.html), [Calvar](https://trc.nist.gov/ThermoML/10.1021/je8009336.html) |
| Three controls per pair | [Protocol](stress.md) · [Forecasts](stress_forecasts.json) · [Scores](stress_scores.json) | [Butanediols](https://trc.nist.gov/ThermoML/10.1021/je5009334.html), [trichloromethane](https://trc.nist.gov/ThermoML/10.1016/j.jct.2006.03.010.html), [cycloalkanes](https://trc.nist.gov/ThermoML/10.1016/j.jct.2006.06.008.html), [1-butanol](https://trc.nist.gov/ThermoML/10.1016/j.jct.2007.05.016.html), [1-octanol](https://trc.nist.gov/ThermoML/10.1016/j.jct.2008.02.005.html) |

The [binary scorer](sparse_score.py) joins each forecast to its private input by study, system order
and target order, then by ThermoML block number and zero-based NumValues index. For the ternary run,
use study and row order. Each input is reconstructed by the corresponding protocol. The [earlier
studies](../acoustic/REPLAY.md) supply only the [retrospective](revisit.py), separately scored.

## Equations and scope

For molar mass M, density ρ, speed c and refractive index n the three coordinates are

- molar volume V = M/ρ,
- molar isentropic compression K = V/(ρc²),
- molar refraction R = V(n²−1)/(n²+2).

For a binary measurement with mole fraction t of i, subtract t times the pure i coordinate and
(1−t) times the pure j coordinate. These are departures from a chosen linear reference. In particular
the K reference omits thermal expansion and heat-capacity corrections to a thermodynamic ideal solution.
See [molar compression](https://doi.org/10.1021/je5007604) and
[mixture optics](https://link.springer.com/article/10.1007/s10953-023-01317-9).

For each active pair add its departure to the corresponding linear reference, using a
[geometric projection](https://ufdcimages.uflib.ufl.edu/UF/E0/02/49/31/00001/cupid_d.pdf#page=33).
Köhler uses t = xᵢ/(xᵢ+xⱼ) and weight (xᵢ+xⱼ)². Muggianu uses t = (1+xᵢ−xⱼ)/2 and weight
xᵢxⱼ/[t(1−t)]. The projection of these three response coordinates is an empirical modeling choice.
Both projections reproduce the binary edge and remove the term when either component vanishes.
Reconstruct density from V, speed from K/V and density, and index by inverting R/V.
The reduced variant interpolates the measured departure divided by t(1−t), uses constant continuation
of the reduced coefficient outside the measured interval and restores the factor before projection.
No ternary coefficient, equilibrium phase solver or molecular mechanism enters this model.
