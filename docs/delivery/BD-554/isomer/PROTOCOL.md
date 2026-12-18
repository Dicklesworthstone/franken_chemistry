# Can four dicarboxylic acids act as a 55 °C switch?

Trial ID fc-bd-001-5fh8g
Population All binary solid–liquid equilibrium series and eutectic temperatures archived for 10.1021/je200800f.
Conditions Ambient pressure (90–110 kPa), interior liquid mole fractions, constant fusion enthalpies, separate pure solids.

## Before opening the target

The title and ThermoML index identify six compounds, 12 solid–liquid series and six eutectic
datasets. The target JSON, abstract and article have not been requested in this investigation.
Neither 10.1021/je200800f nor the two auxiliary DOIs below were found by DOI or suffix in the
0dd742e checkout. Prior exposure outside the checkout or in model training cannot be ruled out.
This is an analyst-masked retrospective calculation. There is neither an external custodian nor an
independent timestamp. Local files and a message to the user record the forecast digest.

Use pure melting temperatures and molar fusion enthalpies from three other ThermoML records.
Only pure data were projected. Pin the files and molecule keys in trial.py. Priority is
10.1021/acs.jced.6b00628 for A and P, 10.1021/je400686f for L, D, S, O and H, and
10.1021/je200681k for B and G. The 6b00628 paper was previously exposed and is never a test.
The other two donors are secondary tests of their own masked mixtures, using each paper's own pure data.
The previous notebook studied related chemistry. These tests do not establish independence by research group,
sample batch or chemical family. The archive indexes are metadata only.

## Predictions and decision rule

Save every possible pair among each title's components (15, 10 and 6 pairs). Order by the one-letter
identifiers below. Forecast the 99 interior hundredths, the exact continuous function in trial.at and
the predicted eutectic of each pair. Evaluate the frozen function directly at the reported mole fraction,
without assigning points to branches from experimental information.

Use the BD-554 ideal liquid with pure crystals. A component's saturation mole fraction at T is
exp[(fusion enthalpy/R) × (1/Tm − 1/T)]. The higher saturation temperature predicts the last
crystal and its temperature. Equating the two branches gives the eutectic. No binary fitting,
new parameters, phase labels, measured eutectics or target-paper pure anchors enter this calculation.
Compare with linear interpolation of pure temperatures and the same theory using 30 kJ/mol for
every fusion enthalpy. Report the existing heavy-atom site entropy calculation separately. Never
substitute the winning control after scoring.

Score **every** interior row including repeats. Count endpoints separately. A tie is not a correct
unique crystal. Use ThermoML table assignments for this check, without claiming that the authors
independently identified polymorphs. Require each pair's identity, units and pressure to resolve.
On mismatch report missing coverage and the reason. Keep the eutectic table separate from the
curves. Report the individual pairs, row-weighted mean absolute error (MAE), mean of pair MAEs,
worst error, fractions within 3 K and correct last crystals. Do not pool the auxiliary tests with
the primary trial or call correlated points independent replicates.

For a screening pass require all six primary pairs, MAE ≤3 K, at least 80% of individual
temperatures within 3 K, lower MAE than both linear and fixed-heat controls, at least 90%
correct last crystals and **all six** eutectic temperatures within 3 K. These are design tolerances,
not measurement uncertainty. Also report the same checks separately on each auxiliary paper.
Failing a test stays on record. Never recalibrate against the test rows.

## Formulation chosen from pure data before the reveal

A = adipic, P = pimelic, O = suberic, L = glutaric, D = 2,2-dimethylsuccinic,
S = 2,3-dimethylsuccinic, H = 3-methylheptanedioic, G = 3-methylglutaric, B = benzoic acid.
Stereochemistry and crystal form are unresolved. B is a comparison only.

Design a thermally triggered contact experiment. At a fixed 55 °C, two separated solid binary
feeds should clear after mixing. Both have average composition C6H10O4, so elemental analysis
alone cannot distinguish intact and pooled inventory. Search every binary of L with P, H or O
balanced to mean C6, paired with two of A, D, S and G. Require every component to be present in
positive 1 mol% increments of the pool. For each partition minimize the pool's last-crystal temperature.
Choose the largest minimum margin from 55 °C to that temperature and the two first-melting temperatures.
Compare with the best possible balanced pool using three or fewer acids from the same eight,
even allowing continuous fractions and no constraint on the number of feed compartments.
For this model, all-solid and all-liquid conditions differ. A feed's first liquid is at its eutectic.
A pooled inventory clears only when each fraction lies below its own saturation ceiling.

Selected after the first LP–SG screen and before any mixture reveal, LH–SG has L/H/S/G mole
percentages 30/15/29/26. Of 33,414 discrete commands, the selected pool is predicted to clear at
44.33 °C. First liquid in the separated feeds is predicted at 62.09 and 66.25 °C. The best
balanced ternary clears at 54.80 °C. This is a formulation and mixing hypothesis. No new molecule,
heat-rate measurement, priority claim or independent validation is implied.

Stop any performance recommendation if the primary gate fails, a relevant donor pair misses a
eutectic by more than 3 K, or the feed binaries lack independent evidence. Even a pass cannot
replace direct phase, mixing, kinetics, calorimetry, stereochemistry or reuse measurements.
All computed results are Estimated, unadmitted and carry no grants.
