# Where did the heat entering the foam go?

Over the same ten seconds the denser [synthetic foam](foam-plate.json)
takes in **130 J/m² more** at its front face and uses **60 J/m² less**
for melting. A larger share of the heat warms the material. You need
independent observations to tell those contributions apart.

To check whether the same preparations also retain their shape above
the end of melting, add [a hot hold and collector](HOT_SHAPE.md) with
`--hot-shape`. A large heat uptake can coexist with edge collapse.

Run the signed balance in Python 3.11 or later from the repository root.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/contact_balance.py" "$D/foam-plate.json" "$D/contact-balance.json" --tolerance 1
```

| Energy per loaded face area, J/m² | R-4 | C-4 | C-4 minus R-4 |
|---|---:|---:|---:|
| Heat entering at the front | 400 | 530 | +130 |
| Sensible heat stored | 160 | 350 | +190 |
| Heat used to melt PCM | 240 | 180 | −60 |
| Heat leaving at the back | 0 | 0 | 0 |
| Unaccounted heat | 0 | 0 | 0 |

The last front bin of C-4 is negative. Keeping it gives
`2 × 150 + 6 × 40 − 2 × 5 = 530` J/m². The recorded sensible changes for
matrix, solid PCM and liquid PCM add to `240 + 50 + 60 = 350` J/m². The
[second file](contact-balance.json) supplies 0.0009 kg/m² melted at
200,000 J/kg for this path. Those two independent inputs give 180 J/m².
A later remelt on a different cut cannot supply that measurement.

## Could both gains occur on the same contacts?

Try the second [plate](gain-plate.json) and [balance](gain-balance.json).
Here the candidate must absorb at least 103 J/m² more at its face **and**
use at least 3 J/m² more in melting. These are illustrative differences
from the reference, in that order. A negative floor permits a loss.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/contact_balance.py" "$D/gain-plate.json" "$D/gain-balance.json" \
  --tolerance 0 --min-gains 103 3
```

With exact closure the extra face heat can reach 105 J/m² and the extra
melting can reach 5 J/m². **They reach those maxima at opposite settings.**
The best compromise gives 100 and 0 J/m², missing each floor by 3 J/m².

In this synthetic example the two front heats are `100g` and `200g`, where
the front gain `g` ranges from 0.95 to 1.05. The rear heats are `60h` and
`180h`, where the rear gain `h` ranges from 0.9 to 1.1. The reference stores
20 J/m² each as sensible and latent heat. The candidate stores zero sensible
heat and the independent phase reading allows 10 to 30 J/m² as latent heat.

Let `x` and `y` be the candidate's extra front and latent heats. For residuals
`r₀` on the reference and `r₁` on the candidate, these readings imply
`x + y = 100 + 3r₀ − r₁`. With exact closure, the only possibilities lie
on the segment from (95, 5) to (105, −5).

| Trial absolute residual per cut (J/m²) | Best pair (J/m²) | Smaller clearance (J/m²) |
|---:|---:|---:|
| 0 | (100, 0) | −3 |
| 1.49 | (102.98, 2.98) | −0.02 |
| 1.50 | (103, 3) | 0 |
| 1.51 | (103.02, 3.02) | +0.02 |

Try `--tolerance 1.5`. Only the pair (103, 3) meets both floors, with
`g = 1.03`, `h = 1.025` and residuals +1.5 and −1.5 J/m². This is a
sensitivity check. Choose tolerances from independent measurement limits
before comparing the materials.

The reader also answers the inverse question. `closest_with_floors` gives
the smallest worst absolute residual compatible with both gains, here
3/2 J/m², and the readings that attain it. This calculation is independent
of the trial tolerance. Try `--min-gains 106 3`. The face readings alone
rule that out, even without any balance constraint. In that case the
minimum is null and `excluded_by` identifies the incompatible readings.

For the inverse calculation, first restrict the original face and latent
pairs to their requested gains. Subtract the allowed latent, sensible and
rear heat pairs from the front pairs. The result is a polygon of residual
pairs. The smallest square centred on zero that touches this polygon gives
the required tolerance. Checking projections on the two axes and the
normals to all polygon edges also covers a single point or line segment.

The original reported ranges and balance check stay visible. The additional
`paired_gains` answer is conditional on **both** balances lying within the
chosen closed bound. `inside` means every such pair strictly clears both
floors. `outside` means no such pair meets them. Equality or mixed outcomes
give `unresolved`, with `compatible` indicating whether at least one pair
meets both floors. If neither cut can be reconciled with the other under
the shared calibration, the answer is `inconsistent` and compatibility is
unknown. Check the two meter zeros, reference loads, backing heat and
independent phase readings. Keep the shape and release limits separate.

### How to read the joint range

The JSON field `vertices_J_m2` lists the boundary of the possible (front,
latent) differences. It may reduce to one point or a line. Its convex hull
is exact for the stated interval assumptions. For each meter the products
of its gain with its zero and its two indications have bounds linear in the
positive gain. The [calculation](contact_gains.py) takes the hull of endpoint
pairs, retaining the same gain and zero across cuts.

At any fixed difference, the possible reference readings form an interval.
For a proposed (x, y), compare the reference front interval at x with the
sum of the reference latent interval at y and the interval for rear heat
plus sensible storage and residual at x − y. Overlap is necessary and
sufficient for both contacts to balance. The two interval comparisons cut
out a polygon. The best smaller clearance occurs at a vertex or where the
two clearances tie on its boundary. `best_readings` gives one complete set
of readings at that point. Other readings can fit too.

## Does the contact flux fit both balances?

Add a [loaded contact grid](LOADED_TOUCH.md) to either calculation. On the
first plate the C-4 flux averages 150 W/m² over the first two seconds. The
whole ten seconds contribute 530 J/m². Check the two together.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/contact_balance.py" "$D/foam-plate.json" "$D/contact-balance.json" \
  --touch-grid "$D/loaded-touch.json" --touch-limits 306 0.003 0.006 --tolerance 0
```

At the declared load both cuts meet the trial temperature and compliance
limits. Tighten the compliance range to 0.0038–0.0042 per kPa. That trial
now fails even though the flux still fits. The heat and force meters have
independent calibrations. Only one grid coupon links to the plate. The
rest of the grid supplies no extra heat measurements for that coupon.
If you also give `--hot-shape`, use fresh cuts outside the entire grid.

For an example with an uncertain heat meter, the [GB-4 grid](gain-touch.json)
records temperature at one second but gives **one mean over all ten seconds**.
The reading spans 19–21 W/m². The requested gains and two residual bounds
force the common front gain to 1.03, so only 20.6 W/m² fits.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/contact_balance.py" "$D/gain-plate.json" "$D/gain-balance.json" \
  --touch-grid "$D/gain-touch.json" --min-gains 103 3 --tolerance 1.5 --json
```

Read `loaded_touch` for the original grid comparison. In `conditioned_flux`,
`observed_W_m2` keeps the original interval. The two `endpoint_readings` give
complete settings for the lower and upper ends of `compatible_W_m2`, in that
order. Removing the floors leaves the entire 19–21 W/m² possible here.
At 1.49 J/m² with both floors the range is null and the status is `outside`.
An `inconsistent` result means no shared calibration fits the balances even
before applying the floors. Check the readings and the independent calibration
before drawing a conclusion. No result replaces a measured value.

The calculation uses the same front gain `g` and zero `z` throughout.
Let `T` be the dwell and `w = g z T`. At fixed `g,w` the two possible
integrated front heats form a rectangle. Its sides depend linearly on
`g,w`. The required heat pairs come from adding the allowed rear, sensible,
latent and residual pairs, subject to any requested gain floors. The two
sets meet exactly when their projections overlap along the rectangle axes
and every edge normal of the required pairs. These checks clip the allowed
meter settings to a polygon. For signed indicated window mean `m`, the
extremes of `g m − w/T` occur at its vertices. A point or a line works too.
A single window cannot recover a peak flux or the time of melting.

## Bring two matched contacts

Start with the original [plate record](BREATHE.md). The second file names
the two contact coupons and repeats the dwell, loaded area and origin.
Set `plate_sha256` to the digest of the **original bytes**, including the
final newline. You can read it from `input_sha256` in the plate command's
JSON. The state, duty, thermal boundaries, compression and signed front
flux all come from that record. For early temperatures and deflection see
[the first contact at load](LOADED_TOUCH.md).

* Record the rear face on an independent instrument. Use one gain and
  indicated zero per instrument across both cuts. Front flux is positive
  **into** the foam. Rear flux is positive **out of** the foam. At each
  face give means over contiguous bins from zero through the full contact.
  The two faces may sample at different rates. Even an insulated back
  needs a stated measurement or independent bound on leakage.
* For each cut put additive errors on each indicated integral in J/m²,
  before applying that meter's gain. The plate uses `residual_J_m2`.
  The other file uses `rear_residual_J_m2`. Neither is the mismatch
  between the four energy channels. Use `["0", "0"]` only for exact
  controls.
* Supply signed sensible storage changes in the matrix, unmelted solid
  and liquid, with the same reference for a phase crossing. Document how
  the temperature and phase histories give those values. Keep heat of
  transition separate from sensible heat.
* Supply an independently bounded amount of PCM melted per loaded face
  area and its effective transition enthalpy per kg along this particular
  path. This calculation assumes melting only. Simultaneous melting
  and refreezing, mass loss and significant mechanical work need a more
  complete balance. Reported inputs do not establish those assumptions.
* All measurements refer to the same time interval and loaded footprint.
  Bound other errors independently in simultaneous intervals. If the two
  meters share a drift or the storage intervals have further dependencies,
  the calculation may allow a combination that the experiment excludes.

Use the example's keys with quoted decimals, up to 12 digits on either side
of the point. Both input files are UTF-8 JSON objects up to 512 KiB each.
Use `reported` for a real record. This reader cannot verify source documents.
One path may be `-` for stdin. Add `--json` for exact endpoint fractions,
digests and a set of readings attaining the smallest worst discrepancy.
Use `--replay FILE` with the original arguments to compare a saved JSON
answer against a fresh calculation.

## Why both balances have to close together

Let the two indicated front integrals be 400 and 530 J/m², with zero
offset and a common gain from 0.8 to 1.2. Suppose the measured storage is
360 and 583 J/m² and no heat leaves through the rear. Each cut can balance
alone. One requires gain 0.9 and the other 1.1. The best common setting,
943/930, still leaves opposite errors of 4240/93 J/m², about 45.59 J/m².

For each cut the residual is

```text
x (f − z_front) − y (r − z_rear) − s
```

Here `x, y` are the two gains, `f, r` the signed indicated integrals, `z`
the corresponding zeros integrated over the dwell and `s` the sum of both
kinds of storage. At fixed gains each cut and the calibration bound the
same offset `y z_rear − x z_front`. For both residual magnitudes to stay
below a common bound, every lower offset limit must be at most every
upper limit. These comparisons give affine lower bounds on the required
error at each gain pair. The reader minimizes the largest of them at
corners and line intersections and reconstructs the contributing readings.
It keeps the raw ranges alongside the example.

The optional `--tolerance` is an illustrative absolute error per cut in
J/m². `inside` means the worst error stays strictly below it for all
readings. `outside` means even the closest setting exceeds it. Any
touch or overlap is `unresolved`. An exact fit alone cannot demonstrate
accuracy. Check both instrument zeros, the unrounded signed histories,
side losses and the independent storage measurements.

This is an `Estimated` comparison at the stated dwell (§38.1). It does
not score a sustained-use task, set the registered solver tolerance, infer
the time of exhaustion, or establish comfort, repeated performance or
material feasibility. No data enters the measured corpus.
