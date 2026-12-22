# Which diacid crystal disappears last?

**Estimated, exposed design study.** BD-554, `fc-bd-001-8igr0`, 21 December 2026. Keep the
[33-slot panel](../delivery/BD-554/isomer/transfer/mechanism/PANEL.md) unchanged. A separate companion
at liquid mole fraction **0.190 D** would distinguish three calculations by the last crystal alone,
if the samples really contain D and G and meet the equilibrium and phase requirements below. No
specimens, calibration files or independent observations were available. Keep the original 30 hits in
66 scored rows and 30 uncovered rows (DG and GP) in 96. Neither a structure match nor a successful
replay changes that failure. No validation or operation grants follow.

| Model | Last at 0.190 D | Last at the original 0.229146706 D | What sets the switch |
|---|---|---|---|
| Pure path | D | D | Measured pure inputs, assumed heat-capacity path and ideal mixing |
| Conditioned | G | D | Calibrated slopes and a published DG eutectic used as an anchor |
| Transfer | G | G | Slopes estimated on other partners, ideal mixing |

Read the companion first. D then G contradicts all three simple switches. Unexpected phases, missing
readings, inhomogeneity, nonreversible events or ambiguous assignments cannot select a winner. Check
the pure references, including crystal form, before treating any disagreement as a liquid-model error.

## What molecule was used?

* D is 2,2-dimethylsuccinic acid. G is [3-methylglutaric acid](https://webbook.nist.gov/cgi/inchi?ID=C626517),
  also called 3-methylpentanedioic acid. The [article title](https://doi.org/10.1021/je200800f)
  names H, [3-methylheptanedioic acid](https://pubchem.ncbi.nlm.nih.gov/compound/21510350).
  The [institutional abstract](https://irlib.pccu.edu.tw/handle/987654321/24162) has a damaged shorter
  name. The [ThermoML record](https://trc.nist.gov/ThermoML/10.1021/je200800f.json) encodes G. H has
  formula C8H14O4. D, G, adipic acid (A) and 2,3-dimethylsuccinic acid (S) all have formula C6H10O4.
  Matching formula or mass cannot distinguish those four.
* Independently written connectivities yielded all 20 archived formulae, standard InChIs and complete
  InChIKeys in that record and the [benzoic](https://doi.org/10.1021/je200681k),
  [branched](https://doi.org/10.1021/je400686f) and [longer-chain](https://doi.org/10.1021/je500684w)
  papers. RDKit 2026.09.3 warned about unspecified stereochemistry. H has one unassigned center and S
  two. The G and H pure melting temperatures in the first two controls coincide despite different
  fusion heats. The temperature cannot authenticate an identity.
* [Yiju Li's 2012 thesis record](https://ndltd.ncl.edu.tw/cgi-bin/gs32/gsweb.cgi?o=dnclcdr&s=id%3D%22100PCCU0159006%22.&searchmode=basic)
  names G with longer diacids. Only indexed metadata could be checked. No numerical tables were
  available to establish overlap with later papers. The forecast of an additional title or structure
  discrepancy was unconfirmed. A 28-query search did not recover an authoritative correction, original
  lot evidence or the missing comparison. Keep G and H separate.

The [source comparison](../delivery/BD-554/isomer/transfer/diagnose.py) gives archive minus abstract
temperature differences of +1.21 K for DG and −2.90 K for PS. All six abstract compositions fall in
the open gap between the reported last-crystal branches. The archive marks its composition property
as **Crystal**. Its AP and LP values fall outside the gaps. Complementing them would match AP but leave
LP off by −0.011 mole fraction. P means pimelic and L glutaric acid. Preserve both readings. Recover
the tables, component order, measured phase and units before mapping these fields to a liquid composition.

At the primary target the same mass recipe would give 0.261626 D if H replaced G. Even with the intended
isomers, independent active fractions from 0.99 to 1 give active-only xD from 0.227376 to 0.230927.
Keeping xD within ±0.001 requires a D/G assay ratio in [0.994346, 1.005669] before other errors.
The archive's supplier-stated 99% values give no such guarantee. This calculation omits the effect of
impurities on phase behavior. Measure the liquid, water, impurities and residual solids separately.

## What changes under uncertainty?

Use the historical pure inputs and [partner exclusions](../delivery/BD-554/isomer/transfer/study.py).
Keep the ±3 K model screen and allow an illustrative ±0.20 K per reading. Two temperature ranges
separate only when the gap exceeds 6.4 K. Each target includes ±0.001 in xD. For a phase-aware test
require unique phase labels across the bands and the same gap for every pair predicting the same phase.
The two published anchors are nuisance alternatives of one conditioned calculation. Do not compare them
as competing models. A band touching any switch is unresolved.

| Anchor treatment on xD = 0.002, 0.003, …, 0.998 | Switch ambiguous | Temperature separates | With phase |
|---|---:|---:|---:|
| Both reported centers | 7/997 | 112/997 | 147/997 |
| Whole stress rectangle | 11/997 | 0/997 | 16/997 |

The first forecast of zero temperature-only choices **failed**. At the best nominal grid point, 0.257,
the smallest gap was 8.025663 K. After seeing this, a separate stress test used the lower reported
temperature minus 2 K through the higher plus 2 K, and xD from 0.210 to 0.214. These widths come from
the archive compiler's marginal radii. Applying them to the abstract is a sensitivity assumption. The
rectangle has no assigned joint probability. The gap at 0.257 fell to 5.882812 K. This grid result
does not exclude every off-grid point or another experiment.

At 0.229146706, the pure and transfer temperature ranges are 361.474–361.758 and 348.901–348.996 K.
The conditioned stress range is 348.926–355.027 K. Its overlap with transfer makes the phase essential.
The pure to conditioned gap is 6.446657 K. Removing one D partner at a time (DL, DO, DN or DT) lowers
the smallest gap to 6.413806 K. O means suberic, N azelaic and T sebacic acid. G has just six points
with benzoic acid (B). Removing BG leaves no partner and the calibrated comparison refuses.

**Companion selection.** Preserve the primary. Across those D omissions and the stress rectangle the
switches are 0.170976 for the pure path, [0.210, 0.214] for the conditioned model and [0.274480, 0.300854]
for transfer. Require distinct patterns on disjoint bands and maximize the smallest distance of either
band to any possible switch, then companion distance, then prefer the lower xD. Of 37 eligible companions,
0.190 wins. Its clearance is 0.018024 but the primary limits the pair to **0.014147**, missing the
forecast of at least 0.017. The chosen probes were fixed before the following challenge.

Cross the full G fit and six single-point omissions with the five D fits and two pure-input choices.
The three patterns held in all 70 combinations. With external pure inputs all 35 primary same-phase
gaps exceeded 6.4 K. With the target paper's pure values all 35 fell to 5.005–5.068 K and the pure
switch rose to 0.177206. The smaller distance at the companion is then 0.011794. These correlated
perturbations test leverage. They supply no independent evidence for the G calibration.

### Why the four corners suffice here

For DG only, the assumed ΔCp = Hm/Tm and absence of solid steps give
`T = Tm exp(R ln(a)/ΔCp)` on each branch. Take the higher temperature. Write y for the mole fraction
of the last solid's species in the liquid, z for its fraction at coexistence, and s for log saturation.
On y ≥ z the [joined potential](../delivery/BD-554/isomer/transfer/mechanism/branches.py) gives
`ln(a) = ln(y) + h(1−y)²` with `h = (s(Te) − ln(z))/(1−z)²`.
The calculation bounds h from above using the largest numerator and the appropriate denominator
endpoint for its sign. It checks `1/[y(1−y)] − 2h > 0` throughout, using the allowed y closest to 1/2.
Thus log activity increases with y, h increases with Te, and
`∂h/∂z = (2h − 1/[z(1−z)])/(1−z) < 0`. Away from switches, extrema occur at composition endpoints
and anchor corners. The check rejects a box without a convexity margin. These are binary64 calculations
within a specified model. No numerical enclosure or material authority is claimed.

## What would settle it

Before observing samples, have an independent custodian freeze the identities, analytical tolerances,
reference polymorphs, matched lots, randomization, calibration, schedule, exclusions and scoring rule.
Keep the companion in a separate file and pair it to all three independently prepared panel blocks.
Measure pure calorimetry and reversible disappearance, then assign each last crystal by diffraction
or calibrated microscopy. Require the measured liquid interval to lie inside its target band. Report
each block and unresolved reading, preserve the original temperature test and withhold any pooled grant.

## Reproduce

Start at the repository root. Use the [pinned local replay inputs](../delivery/BD-554/isomer/transfer/REPLAY.md)
outside Git and a Python interpreter with RDKit for the optional structural checks.

```sh
m=docs/delivery/BD-554/isomer/transfer/mechanism
rch exec -- python3 -IB -Werror "$m/test_identity.py"
rch exec -- "$RDPY" -IB -Werror "$m/test_identity.py" --work "$WORK" --structures
rch exec -- "$RDPY" -IB -Werror "$m/identity.py" "$WORK" --structures
```

Six public tests and 14 with the pinned inputs and structures passed, including 48 comparisons to
the original bisection, 225 stress checks, a wrong graph with the same formula, switch ambiguity and
all 70 fixed-probe variants. The structured output SHA-256 was
`a37ca2201c68c7b459fe96b3ea392e4df145f48c1d90e3073a1a2b1763d74b52` on the local replay.
