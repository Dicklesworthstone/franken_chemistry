# Q18 · are the two-terminal energies and dipoles misleading us?

24 Dec 2026 UTC, fc-bd-001-w55pw. The Q17 geometric test (426 J/m³ for its finite drive), the failed
natural gate estimate, the two charge models and Q14's three electronic positions on the *shorter*
pyrimidine are exposed. This separate challenge concerns the two-terminal N2-45 fragment, with no
electronic data for that fragment yet retrieved. Gas-phase diagnostic only.

Run a single scan of 12 constrained geometries at 7.5°, 22.5°, …, 172.5°. Use the two Q17 MMFF94 starts
and restraints, +v marker convention, RHF dipoles and the frozen-core DF-MP2 correction of Q14. Keep
all actual atom positions and charges in the receipts. Mirror into the negative half to form a 24-state
closed rotor. Use each of the profiles separately on that same grid. For the primary electronic estimate
take RHF dipoles, MP2-corrected energies, +3 Å pickup, Q17 scalar distance, the original 10 Å length
scale, 1 nm³ cell, 50 kPa, 10 Hz and the same matched damper rule. Use no fitted shift except subtracting
the constant minimum. Leave the 48 and 96 point force field results intact.

1. Predict that the RMS difference in the normal dipole versus RHF over the 12 positive positions is
   smaller with MMFF charges than with Gasteiger charges.
2. Predict the lower of the two near-perpendicular samples (82.5°, 97.5°) relative to the lowest sample
   is higher by >2 kJ/mol at DF-MP2 than with MMFF.
3. Predict that the lower of 7.5° and 172.5° at DF-MP2 is within 10 kJ/mol of the lowest sample.
4. Predict that the zero-field derivative stays positive, exceeds 150 pm/V and has magnitude within
   a factor of two of the same-grid MMFF estimate (two checks, sign and threshold together).
5. Predict that 10 Hz electronic output exceeds 150 J/m³ with strictly positive tension (one check).

Six checks. Report every miss. Also test charge-only vs energy-only changes, mesh interpolation,
true mean chord normalization and finite amplitude. This is deliberately an unfavorable check of one
selected theory against another. Neither is a measured force, gas-phase frequency, film phase or rate.
