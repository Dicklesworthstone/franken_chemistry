# Q30–31 · can the molecular inventory pay for the ideal tilted solid?

24 December 2026 UTC · fc-bd-001-w55pw. This is an exposed comparison. The [PolyRFM preprint](https://arxiv.org/pdf/2608.07942)
has been read including Fig. 2a–b (RFM-5, 11.8 D), Fig. 4 and text on polarization around
0.05 C/m², Tg near 20 °C, flexible lightly crosslinked polymer and spacer parity. Page 13 prints
45 V/mm while Fig. 4e plots tens of V/µm. Neither value enters the constitutive model. Q23–28 and
the physical constants are exposed. No new force-field, projection or joint feasibility results seen.
All molecules here are neutral molecular graphs. Do not infer phase, switching, control or tensile
properties from a graph or a related paper.

## Q30 · five, four or six methylenes?

Transcribe Fig. 2a for n = 4,5,6, retaining the Ar–CH₂–O–(CH₂)ₙ–OCO linkage. Add n = 5's
constitutional isomer Ar–O–(CH₂)₆–OCO with identical formula, plus a nitrile deletion control
with hydrogen in its place. Fix the Rust identities and validate formulae against RDKit. Use two
batches of 24 ETKDGv3 starts per molecule, seeds 8191 and 65537, no RMS filtering. Relax with
MMFF94, count every failure. Require at least 20 stationary numerical outcomes per batch. Use
the lowest energy sampled geometry per molecule across batches as the primary comparison.
Use the axis from the nitrile-bearing aromatic carbon to the other end's benzylic-substituted
aromatic carbon, positive toward the tail. No weighting minima as a thermal ensemble.
Calculate primary MMFF94 and secondary Gasteiger dipoles in this same frame.

1. Predict the lowest RFM-5's longitudinal magnitude exceeds 7 D in MMFF94.
2. Predict removing the nitrile decreases that magnitude by more than 2 D.
3. Predict at least one RFM-5 stationary result differs by >1 D in signed axial moment from the lowest.
4. Predict shifting the ether changes the primary signed moment by >0.5 D.
5. Predict that the sign of the RFM-5 moment minus the average of RFM-4 and RFM-6 agrees across the
   two batches, using their respective lowest energies and MMFF94.

Five checks. Distinguish sample dependence and charge model. This is a challenge to graph-level reasoning,
not a reproduction of the paper's DFT geometry or an independent test of any observed trend.

## Q31 · polarization and elastic constraints in one volume

Use the independently parsed neutral RFM-5 and 1,6-hexanediol diacrylate masses, ignoring chain ends,
voids and shrinkage. At 1,200 kg/m³ and 298.15 K compare the *exposed* 11.8 D scale and the Q30 axial
estimate. Assign one perfectly active four-arm junction per diacrylate, phantom count one per junction,
incompressible small-strain Y = 3νRT. This is one chemical contribution, not a modulus upper bound.
Consider crosslinker mass fractions 0.03 and 0.10. Treat density 1,000–1,400 as sensitivity.

1. Predict the published 11.8 D scale, projection 1, 3 wt% and nominal density yields <0.05 C/m².
2. Predict >0.05 C/m² at 1,400 kg/m³, other inputs unchanged.
3. Predict nominal ideal phantom scale below 1.5 MPa at 3 wt%.
4. Predict the fraction needed for Q27's 10.742 MPa exceeds 20 wt% at nominal density.
5. Predict even 1,400 kg/m³ cannot then pay for 0.05 C/m² simultaneously if all that stiffness must
   come from the assumed phantom junction term and the dipole scale is 11.8 D.

Five checks. Solve the joint mass constraint for the minimum density at each target. Report signs
of any trade-off with polarization order. The dipole density calculation ignores induced polarization,
local fields and correlation changes. It cannot refute or validate the reported polymer measurements.
