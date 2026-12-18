# Does a ternary switch emerge from pure melting data?

Freeze the model, binary minima and material choice before extracting even the interior
compositions. Then freeze predictions at the masked design before opening the answers.
No fitting. No changing the rule on failure. This is a retrospective operator mask,
not independent custody. Metadata including counts, identities and property types are
visible. An older raw copy of je500684w exists in the scratch archive. Prior exposure
by others or in training cannot be excluded.

* Primary, je500684w. Use the pure endpoints and pure molar heats only. Score all 99
  interior equilibrium temperatures and all six eutectic temperature/composition pairs.
  The primary forecast is the immiscible pure crystal, constant fusion enthalpy, ideal
  liquid model in BD-554/liquidus.py. Compare with original UNIFAC and a linear
  mole-weighted melting temperature. The group table is empirical.
* Transfer, j.tca.2009.06.012. Use the two pure melting points and heats. Score all 14
  interior equilibrium temperatures even though liquid-liquid measurements in the
  metadata warn that one liquid may be untenable. No fitted correction.
* Stress, je9010932. Use five pure normal melting points only. Missing heats force an
  extra hypothesis. Set the fusion entropy to 3R per salt formula unit throughout,
  a deliberately crude fixed scale. Score all 90 interior points and ten eutectics.
  No UNIFAC for either transfer. No general inference about ionic systems.

Use every row with multiplicity, including duplicates. Require at least 75% within
3 K inclusive AND strictly lower mean absolute error than linear in each study.
Where eutectics are reported require in addition at least two thirds of pairs within
both 3 K and 0.05 absolute mole fraction. The minima use no composition grid from the
study. Targets are correlated within diagrams. Report signed error (forecast minus
observation), worst error and equal-pair mean absolute error. Do not pool studies.
Missing predictions or wrong counts invalidate a pass. Thresholds are engineering
screens, not uncertainty intervals or project admission rules.

Screen all nine triples assembled from two of the six diacid binaries sharing a
component. Use the ideal ternary minimum as the final feed. Split the shared component
in proportion to the other two mole amounts, giving each precursor the same mole
fraction of the common species. Rank by the lower of the two modeled binary onsets
across both models minus the higher of the two modeled ternary clearing temperatures
at that same feed. Pick the largest gap, break ties by sorted IDs, test at its midpoint
rounded to the nearest whole degree Celsius. Require at least 3 K of headroom on each
side. After reveal check BOTH reported binary eutectics against that setpoint plus 3 K.
A failure rejects the proposed operating point. Success leaves the ternary, kinetics,
material identity and actual switching untested. No measured payloads in git.
