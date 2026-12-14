# Replaying the ice, activity and boiling trials

All calculations are estimates. Open [research.html](research.html) locally. It uses embedded aggregate results and makes no network requests. External references open only when selected. Restricted and uncertain-license source files stay outside Git. Never stage it for version control. Do not expose this set as a new holdout.

## Source map and scope

- [Dairy Science Table 1](https://www.journalofdairyscience.org/article/S0022-0302%2884%2981647-1/pdf#page=2) gives averages of triplicate measurements, using distilled water, reagent-grade sorbitol or ultrapure sucrose and calibrated cryoscopy. The original article was available through its indexed table and methods. Direct PDF download did not work.
- [Tsurko et al. Tables 2–3](https://doi.org/10.1021/acs.jced.5c00403) provide molality and freezing temperature. All compatible binary points up to 40 wt% are included. Only the three forecast solutes appear in the score. The published table was read through indexed text. The supplement does not substitute for these tables. The 29 primary experimental rows and the 24 handbook rows were checked against the indexed source tables after transcription.
- [Glycerol handbook Table 22](https://www.cleaninginstitute.org/sites/default/files/research-pdfs/Physical_properties_of_glycerine_and_its_solutions.pdf#page=14) and [DSC Table S-1](https://doi.org/10.1021/acs.jchemed.4c00102.s001) are diagnostics. For the latter the actual mole fractions from weighed masses are used, with published zero-rate extrapolates in kelvin. The flagged sample remains in the seven eligible entries. These derived results are excluded from the primary comparisons.
- [Nakagawa and Oyama, Table 1](https://doi.org/10.3389/fchem.2019.00731) supplies activity and mole fraction rounded to two decimals. Methods and caption disagree on temperature. Neither pure endpoint is scored.
- [Coelho et al., ThermoML](https://trc.nist.gov/ThermoML/10.1016/j.jct.2011.06.016.html) provides boiling observations. The JSON records in sets 5 to 8 are joined on exact source order within each pair and rechecked against composition, pressure, and temperature. Multiple pressures at fixed composition share experimental provenance. Size uses estimated pure volumes. Group parameters come from DDBST and pure vapor pressure ancillary correlations from CoolProp. Both are empirical inputs.
- The empirical stress test computes equilibrium melting heat and finite-time absorption from interpolated liquidus curves. Only transition temperatures have experimental anchors. Thermal outputs are still modeled. There were no direct measurements of split yield, heat uptake, useful lifetime, transport coefficients, manufacturing cost or novelty.


[Lab notebook guide](../README.md) · [Original file hashes](../sources.tsv)
