# A common-temperature test for the C36 solvent effect

**Estimated, retrospective.** BD-554, `fc-bd-001-811n2`, 21 December 2026. In the original two solvents,
two liquid models predict **opposite directions** for a chemical potential difference. Neither needs
the observed temperature difference as a fit parameter. Under the assumptions below the PC-SAFT
calculation fails the necessary sign test. Original UNIFAC passes it, yet cannot explain the wider data
with a common pure crystal. The original [wax trial](../delivery/BD-554/LIPID.md) remains at 9/13 and
the ternary primary at 4/14. No measurement, mechanism, material recommendation or grant follows.

## A test that cancels the unknown pure solid

[The archived study](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2004.10.021.html) reports visual
disappearance temperatures. Number rows within each group by increasing wax mass fraction, starting at
one. Compare 13/2 in 1-methylnaphthalene (1MN) with 9/7 in carbon disulfide (CS2). Retain the original
101.3 kPa, 310.25 K bath and ±5% relative wax mole-fraction stress. The bath lies between the reported
temperature bands. Use the enriched warm-solvent probe x = 0.00195301466064 and the diluted cold-solvent
probe x = 0.01835772110261, both in **moles of n-hexatriacontane per mole of liquid**.

Assume the warm last solid is pure C36, the same reference is accessible to the colder liquid, and both
liquids have convex homogeneous continuations with positive partial fusion heat over their respective
paths to the bath. This includes a supersaturated path. From
`d[(μ_liquid − μ_solid)/T]/dT = −Δh_partial/T²`, the warm-solvent probe must have higher C36 chemical
potential than the cold-solvent probe. Convexity preserves the inequality on enrichment and dilution.
Subtracting cancels the common pure reference. The ideal term is −5.779963 kJ/mol, so the excess must
exceed +5.779963 kJ/mol. The archive's component 14 annotation on 47 rows cannot verify these hypotheses.

| Liquid calculation | Δμ total, kJ/mol | Δμ excess, kJ/mol | Necessary sign |
|---|---:|---:|---|
| Ideal | −5.780 | 0 | Fails |
| Original UNIFAC | +5.744 | +11.524 | Passes |
| PC-SAFT, original C36, primary 1MN | −4.089 | +1.691 | Fails |
| PC-SAFT, original C36, alternate 1MN | −3.303 | +2.477 | Fails |
| PC-SAFT, sound fit for C36, primary 1MN | −5.279 | +0.501 | Fails |
| PC-SAFT, sound fit for C36, alternate 1MN | −4.808 | +0.972 | Fails |

I expected both models to fail. The UNIFAC result contradicts that forecast. These calculations use
published parameters after exposure to the contrast. They are independent of fitting this pair in
this replay. They do not establish the full historical independence of every parameter fit.

### Sensitivity to unlike contacts

Use conventional nonassociating [PC-SAFT](https://doi.org/10.1021/ie0003887), arithmetic diameter and
`εij = sqrt(εi εj)(1−kij)` as in [the thermodynamic equations](https://thermotools.github.io/thermopack/memo/PC-SAFT/pc_saft.pdf#page=3).
Keep all cross parameters at zero for the four rows above. In the primary calculation only, stress the two
wax–solvent parameters separately. Listed in CS2, 1MN order, (−0.01, −0.01) gives −5.263 kJ/mol and
(−0.01, +0.01) gives +3.022 kJ/mol. These are sensitivity choices without a calibration or probability.
They show how little the sign alone identifies. No coefficient was selected to match the outcome.

Both +0.01 CS2 cases refuse a homogeneous-liquid interpretation. For that probe the thermodynamic factor
is −0.152, the smallest density Hessian eigenvalue is negative, and the tangent at the probe exceeds the
liquid Gibbs energy at x = 0.09375 by 27.09 J/mol. This is an instability of that model. Actual phase
counts require observation. The two rejected branch values remain in the output.

### Numerical controls

[wax_activity.py](../delivery/BD-554/wax_activity.py) finds upward pressure crossings on a dilute grid
and a packing-fraction grid through 0.62. It compares 128 and 256 subdivisions at both probes, requires
a dense root, and uses the densest candidate as the liquid. Check the smaller Hessian eigenvalue,
the second engine's stability test, and tangent distances to all sampled positive-slope branches at
65 uniformly spaced and seven additional dilute compositions, plus the probe. A missed root or off-grid
split remains possible. No general phase stability certificate is claimed.

The [teqp](https://teqp.readthedocs.io/en/stable/models/PCSAFT.html) fugacity route gives the difference
of `RT ln(x φ)` at common T and P. For a separate composition derivative calculate the molar Gibbs
energy divided by RT as `Σ x ln x + α_residual + Z − 1 − ln Z`, subtract the mole-weighted pure dense
values, and use `μ₁,mix = g_mix + (1−x) g_mix′`. Compare central differences at relative steps
0.0002 and 0.0001, and check the analytic value against supporting secants in
[solvent_contrast](../delivery/BD-554/thermal_activity.py). The ±10⁻⁷ J/mol stress on each local Gibbs
sample exercises the numerical check only.

Check each solvent before accepting the difference. A common offset of 10 J/mol can cancel exactly in
the difference even when both derivatives disagree with the individual mixing energies. Require each
analytic potential to lie between its own supporting secants, with each derivative and independent
fugacity route within 1 J/mol of that potential. Apply the same 1 J/mol limit to the contrast.
The bath, solvent order and probe compositions must match the inputs used by the solvers.

[FeOs](https://feos-org.github.io/feos/api/generated/feos.EquationOfState.pcsaft.html) solves density
separately from a liquid initialization and supplies an independent fugacity derivative. Across eight
PC-SAFT cases the largest difference between routes for the contrast was 0.000128 J/mol rounded up,
against a 1 J/mol limit. Pressure residuals at the probes were below 10⁻⁶ Pa in both implementations.
Agreement of implementations tests arithmetic. Neither an independent Hamiltonian calculation nor
convergence of liquid sampling, system size, phase identity or calibration was established.

## Why a sign match is insufficient

Use a separate, weaker assumption for the archive-wide test. At the measured equilibrium temperature
of a pure wax last solid, `ln a_C36` equals the common log saturation activity. Positive **pure** fusion
heat makes this function strictly increasing. No metastable temperature continuation of each liquid
is needed for this comparison. If two disjoint temperature intervals force the opposite order of
activity, at most one can agree. A whole descending chain likewise allows at most one hit.

For original [UNIFAC](https://www.ddbst.com/published-parameters-unifac.html) use 2 CH3 and 34 CH2
for the wax. Use 7 ACH, 2 AC and 1 ACCH3 for 1MN, and 5 ACH and 1 ACCH3 for toluene. Carbon disulfide
uses subgroup 58 of main group 28. The ordinary named registry omits it. The replay binds exactly
the three required subgroups in this binary, checks both directions and reads the pinned table.
Heptane uses 2 CH3 and 5 CH2, cyclohexane 6 CH2 and decalin 8 CH2 and 2 CH. The last two assignments
do not resolve ring or stereochemical effects. Row 14/1 is 3,4-dithiahexane. It remains unscored
because the calculation lacks an assigned disulfide group. It cannot use the carbon disulfide entry.

| Reported temperature intervals | 1MN and CS2, necessary misses | Six supported solvents, necessary misses |
|---|---:|---:|
| Nominal projected mole fraction | 0/15 | ≥17/46 |
| ±5% relative composition | 0/15 | ≥15/46 |
| Same composition stress and an extra ±3 K per reading | 0/15 | ≥1/46 |

Zero means this test detected no contradiction. The forecast of a conflict within the two solvents
failed. The pooled forecast of at least five misses held. These rows share one publication. No
independence or simultaneous coverage level is assumed. The bounds use two temperature and eight
composition subdivisions where intervals have width, with outward log and exponential bounds on the
decoded model inputs. All 47 rows are accounted for. At ±5%, the tests checked 414 points in the
46 boxes and recovered 31 mutually incomparable rows independently of the 15 chain links. This checks
the optimum for the order test alone. It does not construct a common thermodynamic fit to those 31.

### A two-row check without temperature-dependent liquid parameters

Compare 11/6 in decalin with 12/7 in heptane. Under these subgroup assignments both solutions have
only one main group, so all residual contributions vanish. Let r,q and s,u be volume and surface
parameters for wax and solvent, V and Q their mole-weighted averages, v = r/V and z = vQ/q. Then
`ln a = ln(xv) + 1 − v + 5q(z − 1 − ln z)`. The mixing curvature divided by RT is
`1/[x(1−x)] + (r−s)²/V² − 5(ru−sq)²/(V² Q)`. Bounding each term separately gives a lower bound above
2.85 for both binaries on the entire mole interval. Wax activity therefore increases with x.

At the stressed endpoints the **colder** decalin reading still exceeds the warmer heptane reading
by at least 0.10495 in log activity. Holding the composition stress, at least 3.30 K extra per reading
(rounded) is necessary just to bring the temperature bands together. Holding their separation instead,
the relative mole-fraction stress needed to erase the order witness lies in [0.09609596, 0.09609598].
The forecast of more than 10% failed. A separate five-point derivative of extensive Gibbs energy at
fixed solvent amount checks the sign on both sides. A common additive thermometer shift cannot change
the order. No offset or composition correction was applied.

## Evidence still needed

The 36-query source search did not yield phase-resolved measurements with both required liquid
chemical potentials. [Sullivan and Weeks](https://nvlpubs.nist.gov/nistpubs/jres/74A/jresv74An2p203_A1b.pdf)
observed transitions in crystalline paraffins, including C36. This does not identify the last crystal
in either solution. Infinite dilution of a light solute in a wax solvent also addresses a different
partial molar property. Inferring an activity from the same freezing temperatures would be circular.

Keep the Bead open. Obtain matched specimen identities and pressures, reversible endpoints across
rates, phase-resolved diffraction, and independent liquid activities or chemical potentials on both
sides of the two probe compositions. Resolve the solvent identity and liquid homogeneity, including
metastability. Check common references and uncertainty covariance. For a microscopic calculation,
document the Hamiltonian, composition, sampling and finite-size convergence. Freeze a new independent
test before decoding any readings. Include decalin versus heptane as a distinct check of the liquid
model. Do not pool it with the original binary contrast.

## Replay

From the project root define `B="$PWD/docs/delivery/BD-554"`. The public tests need only Python.
For source tests use a private directory containing `quarantine/j.fluid.2004.10.021.json` from
[ThermoML](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2004.10.021.json) and `quarantine/unifac.html`
from the original table above. The existing readers pin both SHA-256 values. Do not commit these inputs.

For the optional EOS replay prepare `quarantine/wax_models.json` as a JSON object with these five keys.
Each value is a three-number list in the order segment number, segment diameter in Å, then ε/k in K.
Use the original decimal entries, preserving the column order given here.

| Key | Source and selection |
|---|---|
| `C36`, `C36_sound` | [Liang, table 6.3](https://orbit.dtu.dk/files/105172037/Xiaodong_Liang_978_87_93054_46_2.pdf#page=155), C36, OrgUC and OrgSS respectively |
| `CS2` | [Roosta et al., row 6](https://lutpub.lut.fi/bitstream/handle/10024/168159/roosta_et_al_estimating_contact_published_version.pdf?sequence=3#page=7), nonpolar terms |
| `1MN` | [Table A.1](https://openaccess.city.ac.uk/id/eprint/25310/1/Maindocument_revised.pdf#page=29), 1-methylnaphthalene |
| `1MN_alt` | [Hydrogen–hydrocarbon supplement, page 1](https://pubs.acs.org/iecred/article-supplement/5457661/pdf/ie6c04052_si_001/#page=1), **reverse** the printed order |

The replay checks compact sorted JSON digest `4dccd565ace6c5b35f702eef0a4fe81fbc4bcfff9cb307148099bad9ece86453`.
The local optional interpreter had Python 3.14, teqp 0.23.2, FeOs 0.11.0, si-units 0.11.5 and NumPy 2.5.5.

```sh
rch exec -- python3 -IB -Werror "$B/test_wax_activity.py"
cd "$PRIVATE_DIR"
rch exec -- python3 -IB -Werror "$B/test_wax_activity.py" --archive
rch exec -- python3 -IB -Werror "$B/wax_activity.py" --panel
rch exec -- "$EOS_PYTHON" -IB -Werror "$B/test_wax_activity.py" --eos
rch exec -- "$EOS_PYTHON" -IB -Werror "$B/wax_activity.py" --eos --panel
```

Nine public, 14 source and 16 full tests passed (nested totals). The last command returned **2**
with exactly two `unresolved liquid stability` refusals, retaining all nine calculations. Inspect the
causes before interpreting any exit 2. The local full JSON SHA-256 was
`e51ae1846cdb748daa7fe6119636a385c5c52d0b6ab3ea62e06332e82400f7a3`. Last digits may vary by host.

With the individual checks, 12 public and 19 full tests passed. The full replay with NumPy 2.4.1
kept the same two stability refusals and identical output before and after the change
(SHA-256 `dcd8cf7922a9b1a33b50d302107cd58b0258526ffc98f6e2a2d39e2a1efaf28c`).
