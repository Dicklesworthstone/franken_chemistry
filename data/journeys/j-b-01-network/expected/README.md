# Expected Known Answers for J-B-01 (J0-network)

Known-answer fixtures and labelled traces populated by BD-065 / BD-064 (§37.2, §39.11):
- `GF-05`: Affine plateau shear modulus G = nu * R * T (G = 1 MPa at 300 K => nu = 400.9 mol/m^3;
  G >= 0.3 MPa at 313.15 K => nu >= 115.2 mol/m^3)

## M0 stage outcomes (BD-065.06)

Run `cargo xtask journey run J-B-01 --bead BD-065.06`. The checked-in transcript records the run with
an empty transcript slot to avoid hashing itself. The `journey_pu_stoichiometry` suite repeats the run
and checks the reproducible fields. Timing and execution IDs can vary.

| Stage | M0 outcome |
|---|---|
| identity (fchem-formulation) | Evaluated with a FormulationId and three stated illustrative T-OPEN cards under the bundle hash. |
| stoichiometry (fchem-formulation, fchem-admit) | Evaluated with K-VER receipts for nominal quantities and datasheet ranges. Both nominal values have explicit registry bindings. |
| network, plateau_eligibility, verdict, passport | Absent at M0. Each names its scheduled owner. |

Under PU-CONV-1 the declared active-hydrogen balance is `2765596/13476421` equivalents. The commanded
41.53 g dose and 0.06 g participating water give an index of `6100465829017/58101023566`, about
104.99756. The target is 105. These calculations depend on the declared card values. They establish
no measured batch properties, network response or durability. Removing a binding withholds that quantity.
