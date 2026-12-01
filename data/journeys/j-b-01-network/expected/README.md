# Expected Known Answers for J-B-01 (J0-network)

Known-answer fixtures and labelled traces populated by BD-065 / BD-064 (§37.2, §39.11):
- `GF-05`: Affine plateau shear modulus G = nu * R * T (G = 1 MPa at 300 K => nu = 400.9 mol/m^3;
  G >= 0.3 MPa at 313.15 K => nu >= 115.2 mol/m^3)

## M0 stage outcomes (BD-065.06)

`cargo xtask journey run J-B-01 --bead BD-065.06`; its §56.0 lines are `transcript.jsonl`, and fchem-vv's
`journey_pu_stoichiometry` test reruns the journey and fails on drift.

| Stage | M0 outcome |
|---|---|
| identity (fchem-formulation) | Evaluated: a FormulationId; the three illustrative catalogue cards resolved under spec_hash, T-OPEN, stated |
| stoichiometry (fchem-formulation, fchem-admit) | Evaluated, Verified through K-VER (index and active-H balance, nominal exact and datasheet-range enclosures; policy fingerprint and receipt ids); both numbers withheld (red) while fchem-claims.json has no row for them |
| network, plateau_eligibility, verdict (Tack), passport (M1) | Absent, naming the owner crate |

The index is the commanded 41.53 g dose's, computed from the cards: an exact rational close to, but not, the target 105. All
values are illustrative (§31.5).
