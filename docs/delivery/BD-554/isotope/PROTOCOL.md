# Locked carbonyl vibration challenge

Can we distinguish which ester of methyl acetoxyacetate hydrolyzes first by swapping
a single carbon-13 between the acetyl carbonyl and the glycolyl carbonyl?

Start from the exact graphs issued by the existing FrankenChemistry WASM. MMFF94
and deterministic ETKDG starts are geometry aids only. Compute gas phase restricted
PBE/def2-SVP geometries and electronic Hessians with density fitting, grid level 1.
Use the lowest sampled MMFF energy start for each panel member. Identify each C=O
stretch by the largest squared projected bond-length change over normal coordinates.
No observed frequency, scaling factor, spectrum, library peak, or fitted intercept
enters the forecast. Ground-state electronic structure is approximate. This is an
off-graph external solver, not a native quantum calculation.

**Ten gas spectra.** Use index zero of the NIST WebBook JCAMP infrared spectra
for the ten names in modes.PANEL. Before reveal, inspect only file metadata, units,
sample phase and identity. Call the strongest absorption in 1650–1900 cm⁻¹ the
observed carbonyl band. Take the mean wavenumber for tied extrema. Use the stated
x-axis endpoints and count, converting micrometers to reciprocal centimeters before
applying the window. No manual peak selection. Score all ten independently, retaining
failed runs as misses. Compare:

* Primary harmonic prediction without frequency scaling.
* Secondary one-mode perturbation from four displaced electronic energies. The cubic
  and quartic correction omits cross-mode coupling.
* Fixed 1750 cm⁻¹ carbonyl heuristic. This strong baseline is allowed to win.

Require absolute mean error at most 30 cm⁻¹, at least 8/10 within 40 cm⁻¹ and a
lower mean absolute error than the fixed prediction. Check raw rankings separately.
Report low-frequency imaginary modes and numerical curvature checks. No post-reveal tuning.

**Independent isotope test.** Compare the same formaldehyde Hessian with one carbon
mass changed, against published gas-phase ν₂ band origins for H₂¹²CO and H₂¹³CO,
separate from the broad JCAMP maximum. Predict the positive downshift to within
5 cm⁻¹, and compare with simple C=O reduced-mass scaling applied to the calculated
parent frequency. If the literature does not resolve a comparable shift, report that.
Lock this subtest separately so the other nine calculations can run concurrently.

**Reporter decision.** For the two lowest distinct MMFF starts, evaluate both isotope
positions on each optimized Hessian. Prefer the position with the larger minimum
separation across starts. Require both labeled bands to be at least 30 cm⁻¹ apart,
the labeled mode below its partner, and each assigned stretch to have at least 80%
of its squared two-bond projection on its own site, in both geometries. This screen
checks mode separation, not intensity, conversion, selectivity, or aqueous behavior.
A measured isotope balance and identified products are still required.
