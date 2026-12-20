# Nitrogen from a molecular graph · fc-bd-001-v3wic

**Estimated.** The question is whether a rigid dimer electronic calculation and an approximate fluid free
energy can predict vapor–liquid coexistence without measured phase properties. The graph and general
physical constants, electronic basis and approximations are inputs. No target geometry, critical constants,
fluid parameters, reference EOS, spectra or vapor data enter the calculation. Nitrogen is a familiar example.
The same operator performs prediction and comparison. Prior knowledge cannot be excluded. Freeze the
numerical output and code hashes before requesting experimental data for this study.

Primary model uses counterpoise-corrected density-fitted frozen-core MP2 with aug-cc-pVTZ, the optimized
bond, 3 positive cosine nodes per axis and 4 azimuths. Integrate the full classical Mayer function.
Use a repulsive second virial to set the hard-sphere volume, then add the attraction needed to reproduce
the total second virial at each temperature. Use the Carnahan–Starling free energy for the remaining
density dependence. The coarser angular rule, aug-cc-pVDZ, uncorrelated HF at the primary geometry,
a shorter radial cutoff and first-order attractive expansion are diagnostics. Do not switch the primary.

Score **three** primary quantities against independent experimental entries in the NIST Chemistry
WebBook. Use the median of the reported central values for each endpoint across available entries,
with ranges to expose disagreements. Exclude theoretical values, missing values and duplicate entries
from the same work. Require relative errors at most 15% for critical temperature, 35% for critical
pressure and 15% for the normal boiling point at 101325 Pa. Require all three. These broad engineering
screens were chosen for this approximation. Missing or unresolved endpoints cannot pass. Report the
same scores for controls when defined. Compare vaporization heat near the normal boiling point separately
if a measured value within 1 K is available. Do not tune the calculation after reveal.

There is no solid phase in this pilot. Liquid and vapor are conditional fluid predictions. A failed
screen remains a failed screen. Even a hit confers no authority over a new material, melting, complex
phase diagrams, mechanistic truth or transfer.
