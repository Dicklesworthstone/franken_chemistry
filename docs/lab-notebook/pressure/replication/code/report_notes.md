## 8. What was computed and how

Inputs: only the six ThermoML JSON documents named in CLAIM.md, downloaded from
`https://trc.nist.gov/ThermoML/<DOI>.json` with SHA-256 digests pinned in `code/raw_sha256.txt` on the first
download and verified on every run. No other data source was used. Only `PROTOCOL.md` and `CLAIM.md` were
read; the project programs the protocol names (liquidus.py, melt_window.py, mask.py, intake.py) were not
seen, so every rule below is my reading of the protocol text.

Pipeline (`code/run.sh`): download or verify raw, `analysis.py` (parse, mask rules, model, scoring,
`out/results.json`), `report.py` (this file), `inputs.py` (`out/inputs.json`).

### Dependency set

- Python: CPython, exact version recorded in `out/inputs.json` (run as `python3 -I`, standard library only:
  `json`, `math`, `os`, `sys`, `hashlib`, `platform`). No third-party packages, no builds.
- Physical constant: R = 8.314462618 J mol^-1 K^-1 (CODATA 2018, exact). With R = 8.314 or 8.3145 every
  per-paper MAE changes by less than 0.001 K and no verdict changes.
- Units: temperatures in K as archived; fusion enthalpies archived in kJ/mol, converted to J/mol;
  pressures archived in kPa, converted to MPa.
- Liquidus: for each component i with liquid mole fraction x_i > 0,
  T_i = 1 / (1/Tm_i - R ln(x_i) / dH_i); predicted liquidus = max_i T_i (ideal liquid, pure immiscible
  crystals, equilibrium; the first crystal is the argmax). No branch is selected from outcomes or archive
  crystal labels. Verified independently by bisection on max_i [ln x_i - ln x_i,sat(T)] = 0 with
  ln x_i,sat(T) = -(dH_i/R)(1/T - 1/Tm_i).
- Eutectic (invariant) temperature: bisection on sum_i x_i,sat(T) = 1 over all components of the system
  (binary or ternary), bracketed by [1 K, lowest pure Tm]. Verified by recomputing each closed-form branch
  temperature at the resulting composition.
- Linear control: T = sum_i x_i Tm_i (same pure inputs as the model at the same pressure).
- "Harder first-order expansion in log mole fraction" comparator: T = max_i [Tm_i + R Tm_i^2 ln(x_i) / dH_i]
  (first-order Taylor expansion of 1/T in ln x).
- Invariant control: lowest pure melting temperature among the system's components.
- Success: MAE <= 3.0 K and (control MAE - model MAE) / control MAE >= 0.25. "Within 3 K" means |error| <= 3.0 K.
  Bias = mean(prediction - observation).

### Conventions for pure inputs

- Ambient papers: the document's own DTA normal melting temperature (method strings beginning "DTA",
  including "DTA:corrimp"; for dulcitol the archive method is plain "DTA") and its own DSC fusion enthalpy.
  Each compound in each paper has exactly one DTA melting value and at most one fusion enthalpy, so no
  choice among several DTA values was needed.
- Sugar alcohol paper (10.1016/j.tca.2015.12.010): DTA pure melting temperatures are used for both the DTA and
  the infrared-thermography liquidus rows ("DTA values for the ambient model including both sugar methods");
  the infrared-thermography pure melting values are ignored.
- Ambient ternary paper (10.1016/j.fluid.2013.10.024) has no pure-component data: DTA melting temperatures and
  DSC fusion enthalpies are transferred from the pressure paper (10.1016/j.fluid.2014.09.007) by exact
  standard InChIKey. Compound numbering differs between these documents (in the pressure paper compound 2 is
  ethyl myristate and compound 3 ethyl palmitate), which the InChIKey match handles.
- n-Decane paper (10.1016/j.fluid.2016.01.044) lacks an ethyl palmitate fusion enthalpy; it is transferred
  from the pressure paper by exact InChIKey. Its own DTA ethyl palmitate melting temperature is kept. The
  dodecylcyclohexane paper also reports an ethyl palmitate fusion enthalpy but was not used for this transfer,
  because the protocol says "the same way" (from the pressure paper).
- Pressure paper: rows at each pressure level use the paper's measured pure SLE temperatures (visual
  observation series at 0.1, 20, 40, 60 and 80 MPa) at the matching level, with the DSC fusion enthalpy held
  constant. Ablation: the 0.1 MPa values of the same series for every pressure.

### Mask rules (my implementation of the protocol's mask)

- Scored rows: every data set with two or more components whose property is "Solid-liquid equilibrium
  temperature, K", whatever the method, crystal label (including "Crystal of intercomponent compound 1" and
  "Crystal of unknown type") or data-set split. Each archived row is one scored row; repeated compositions and
  two rows at the same composition (one of them a lower transition) are all kept.
- Pure endpoints omitted: a row whose largest mole fraction is >= 1 - 1e-9 (for binaries x = 0 or x = 1 of the
  reported component). Single-component SLE data sets (the pressure paper's pure series) are inputs, never scored.
- Missing mole fraction: the unreported component = 1 - sum of reported ones ("independent variables at face value").
- Atmospheric pressures (100, 101 kPa constraints, or unstated) are all the 0.1 MPa level; pressures below
  0.2 MPa count as atmospheric.
- Eutectics: every data set with property "Eutectic temperature, K", one record per archived row, both
  methods and repeats included; all records of a chemical system are compared with that system's single
  predicted invariant temperature (one invariant point per chemical system). The ternary eutectic in the
  n-decane paper is predicted with all three components.
- Excluded: the one "Triple point temperature, K" record (ambient ternary paper).
- "Interior" rows of the ternary paper: 36 rows have all three mole fractions > 0 (the protocol's "36 true
  ternary rows"); the other 27 are binary-edge rows.
- Chemical system = set of standard InChIKeys. Pooled per-system statistics merge the same system across papers
  (for example ethyl laurate + ethyl myristate appears in the pressure paper and in the ternary paper).
- Diagnostic crystal labels count as unambiguous only when a data set lists exactly one crystal phase and it
  names a single pure component; plain "Crystal", "Crystal of unknown type" and "Crystal of intercomponent
  compound 1" are ambiguous.

## 9. Ambiguities in the protocol and the choice made

1. Which pure melting temperatures at 0.1 MPa for the pressure paper. The paper reports a DTA normal melting
   temperature, a visual-observation normal melting temperature, and a visual-observation pure SLE series
   that includes 100 kPa. "For the pressure series use measured pure melting at each matching pressure" was
   read as the visual-observation series at every level, 0.1 MPa included. The DTA alternative for the 0.1 MPa
   rows is reported as a sensitivity in section 3; it does not change the verdict.
2. "Only 0.1 MPa pure inputs" for the ablation: the 100 kPa values of the same visual-observation series.
3. "Mole-weighted linear interpolation of the pure points": interpolation of the pure melting temperatures
   used by the model at the same pressure (matching-pressure values for the pressure paper).
4. "A harder first-order expansion in log mole fraction": read as a second, stronger comparator (the
   ideal-solubility curve linearised in ln x, maximum over components). It is reported, not used in the verdict.
5. "Equal weight by chemical system": mean of per-system MAEs; per paper over that paper's systems, pooled over
   systems merged across papers. The ternary system counts as its own system.
6. Eutectic "same exploratory criteria": MAE <= 3.0 K and >= 25% lower MAE than the lowest-pure-temperature
   control, reported per paper and pooled. The protocol does not say whether a per-paper or pooled verdict is
   intended for invariants; both are given.
7. "Ignore small atmospheric-pressure differences": every pressure below 0.2 MPa is 0.1 MPa; normal melting
   temperatures (101.325 kPa) are used as 0.1 MPa inputs.
8. Rows whose archive crystal label names an intercomponent compound or an unknown crystal (dodecylcyclohexane
   and n-decane papers) are scored like any other interior SLE row, because the protocol says to retain all
   interior SLE temperatures and to select no branches from crystal metadata.
9. "Pure endpoints": exact 0/1 mole fractions only (tolerance 1e-9). Near-pure rows such as x = 0.02 are interior.
10. The protocol's "Use existing BD-554 off-graph liquidus.py and melt_window.py" and "mask.py" could not be
    seen; their behaviour was reimplemented from the protocol text. Any difference in, for example, solver
    tolerance, pressure handling or endpoint tests would not be visible to me.
11. Pooled verdict: the protocol's primary endpoint is per paper; a pooled verdict with the same criteria is
    reported only as exploratory.

## 10. Not computed / out of scope

- The prospective two-compartment ester screen (CLAIM.md puts it out of scope), including the 20 and 60 MPa
  inspection that belongs to that decision.
- Equilibrium crystal mass fractions (only used by the engineering decision).
- No value needed by the primary test was missing from the six documents once the two protocol-specified
  InChIKey transfers were applied, so no row was dropped as not computable.
