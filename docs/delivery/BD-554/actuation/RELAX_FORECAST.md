# Q6 · will relief of steric crowding preserve the twist?

24 Dec 2026 UTC, fc-bd-001-w55pw, base 557de92f. Preregistered extension after Q5. Prior knowledge
includes its entire frozen MMFF94 scans, in particular near-planar penalties ≈29 kJ/mol (3-CN) and
≈180 kJ/mol (2,3-CN), plus standard biaryl and heteroaryl torsion precedents. No specific prior EE
result was found on these new comparisons. No fit to experiment, rate data or calibrated solid.

Q5 preferred adjacent nitriles for the large moment. In Q6 allow other coordinates to move while constraining
the 4–5–6–7 dihedral in the hashed zero-based atom order of the SMILES input. Compare both 0° and 180°
to the unconstrained MMFF94 minimum in the same structure. Test positions every 15° on the half turn,
with a second start per angle. Keep the lower unrestrained energy among converged endpoints within 0.15°,
report both and the actual error. A lower constrained solution than the reference by over 0.05 kJ/mol
means the reference needs review. Do not silently change it.

The **planar cost** is the lower of the two planar penalties relative to the minimum of 12 unrestrained
ETKDGv3/MMFF94 starts at seed 81523. It is neither a saddle search nor an activation free energy. The
**twist** is the absolute acute angle of that minimum. Construct a radial dipole as in Q5 and evaluate the
45° mirror contrast at that minimum, independent of any half-range restriction.

1. Predict the relaxed planar cost of 2,3-CN is less than half of 178.96 kJ/mol yet exceeds 3-CN by >10 kJ/mol.
   Score the two inequalities separately.
2. Replacing the two ortho CH sites on the fixed ring by nitrogens (pyrimidin-2-yl stator, N2-2,3-CN)
   lowers the cost by at least 10 kJ/mol against phenyl 2,3-CN while retaining >1.2 D mirror contrast.
   Score cost and contrast separately.
3. A 3-CN-5-NH2 phenyl rotor keeps the planar cost within 5 kJ/mol of 3-CN and improves the absolute mirror
   contrast by at least 10%. Score cost and contrast separately (six checks total). Report
   nonconvergence or missing endpoints as unresolved. Biphenyl, other Q5 isomers and N2-3-CN are controls.

Additional comparisons of charge schemes, paths, local relaxation or frequency are exploratory. No geometric
attachment, bulk order, transition kinetics or chemical synthesis is implied.
