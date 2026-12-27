# A colder contact can cost more water-vapour resistance

The [synthetic pair](foam-plate.json) has one clear trade-off. The candidate gives a lower
contact temperature and absorbs more heat over ten seconds. It also has **three times the
water-vapour resistance**. Run the comparison from the repository root with Python 3.11 or later.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/breathe.py" "$D/foam-plate.json" --limits 20 306 500 0.7
```

| Reading | Reference | Candidate | Candidate minus reference |
|---|---:|---:|---:|
| Dry thermal resistance (m² K/W) | 0.05 | 0.10 | +0.05 |
| Water-vapour resistance (m² Pa/W) | 10 | 30 | +20 |
| Evaporative heat flux (W/m²) | 50 | 25 | −25 |
| Through-flow at 100 Pa (m/s) | 0.010 | 0.005 | −0.005 |
| Interface at 1 s (K) | 307 | 305 | −2 |
| Signed front heat in 10 s (J/m²) | 400 | 530 | +130 |
| Remelt heat after 1 h at 290 K relative to the initial scan | 90% | 75% | −15 percentage points |

The four optional limits above ask for at most 20 m² Pa/W, at most 306 K, at least
500 J/m² and a remelt ratio of at least 0.7. The candidate misses the first limit. The
reference misses the middle two. **Neither clears all four.** An exact touch or straddle
is `unresolved`. A strictly positive margin across all allowed readings gives `inside`, a
strictly negative one gives `outside`. These are example limits. The reader gives no
weighted score or product verdict.

To check whether the cold face also yielded under the probe, use
[the first-contact grid](LOADED_TOUCH.md). It matches C-4 here to its force
and thickness readings and tests the same calibration on a second fresh cut.
For the full ten seconds, [compare the heat entering and leaving the two
faces with independent storage measurements](CONTACT_BALANCE.md). The
denser cut takes in more heat but melts less PCM.

## What to record

Use the example as a template. Pass a path or `-` for stdin and add `--json` for exact
fractions, separate margins, candidate-minus-reference bounds and the SHA-256 of the
original bytes. One UTF-8 JSON object up to 512 KiB is allowed. Use quoted decimals
with up to 12 digits either side of the point. Every two-number measurement is a
simultaneous lower and upper bound. Repeat a value for an exact input.

* Name the source, origin (`synthetic` or `reported`), material, state and matching
  procedure. Use separate sister cuts for dry plate, wet plate, air, contact and remelt.
  Give each cut a distinct, printable ID without padding, invisible fillers or variation
  selectors. Equivalent Unicode spellings count as the same cut. Repeat the exact ID
  when linking a contact to its grid or heat balance. The IDs and settings describe a
  matched experiment. The reader cannot verify equivalence, evidence rights or
  calibration from those labels.
* Record chamber temperature in K, relative humidity in percent, air speed over the
  face in m/s, compression as a fraction, **loaded** thickness in mm and feed in
  g/(m² h). Keep these fixed across the pair. The air test uses volume flow in L/min
  at the test conditions divided by the test area in m² at one stated pressure step.
  The through-flow is distinct from the chamber air speed.
* Give steady net plate fluxes in W/m² including a bare-plate blank under each
  drive. State the corrections. The dry run needs the plate-to-air temperature
  difference. The isothermal wet run needs the actual vapour pressure difference
  in Pa and heat due to evaporation alone. Remove edge, sensible and transient
  storage terms before supplying those readings. A melting specimen has to settle
  before the steady test. Do not substitute a chamber humidity for a pressure drop.
* Measure early interface temperature at the stated time. Give contiguous **mean**
  fluxes in W/m² from zero through the end of contact, positive into the foam.
  Each row gives start and end time in seconds, reference and candidate, in that
  order. Use 1–4096 bins on the same clock. Supply each integrated residual in J/m²
  before gain correction. The [cycling reader](CYCLING.md) uses the same integrator.
* Measure a full melt and an after-rest remelt for each material under one scan
  method, rate and window, in J/kg of the original composite. The return hold
  must match the contact rest. Give a positive initial heat, nonnegative repeat
  heat and bounds after cancelling any common multiplicative gain. A ratio over one
  stays visible. The ratio measures the remelt signal. It cannot establish phase
  identity or convert contact heat to latent uptake.

## Why use the same plate blank for both foams?

For either plate test let `q` be the net indicated flux, `b` the corresponding blank
flux, `g` the common positive gain and `D` the common driving difference. Corrected
flux is `g q`. Subtracting the bare-plate resistance gives

```text
R = D (1/q − 1/b) / g
R_candidate − R_reference = D (1/q_candidate − 1/q_reference) / g
```

For the wet example, 1,000 Pa and a 100 W/m² blank give a blank resistance of 10.
The sample readings give 20 and 40 before subtraction. In the dry test, 6 K across
120, 60 and 40 W/m² gives 0.05, 0.10 and 0.15 before subtracting 0.05.

Try changing the wet blank to `["50", "100"]`, the wet gain to `["0.8", "1.2"]` and
the candidate wet flux to `["40", "40"]`. The two individual resistance ranges overlap.
For **every common blank and gain**, the candidate still adds between 25/6 and 25/4
m² Pa/W. The shared meter zero similarly cancels over the two equal contact durations.
Each trace alone retains its zero uncertainty.

The reported ranges condition on nonnegative sample resistance and a steady water
balance with no extra supply or depletion of stored water. Every corrected wet
flux, including the blank, must fit below or at the applied feed times the declared
vaporization energy in J/g divided by 3,600. The example ceiling is 200 W/m².
If only some combinations work, `plate_support` flags the restriction. If none
work, repeat the blank and check drainage, storage and corrections.

For an exact bound use reciprocal indicated fluxes. The reciprocal blank lies below
both sample reciprocals and, for a wet plate, above gain divided by the water ceiling.
At fixed gain the extrema occur at allowed endpoints. Between gains where a reciprocal
bound meets the water constraint, each extreme is affine in gain or reciprocal gain.
The reader checks those breakpoints and endpoints. Other input errors vary independently
within the declared simultaneous bounds.

## Scope

This is a reading of a matched experiment for the question in §38.10. It makes no
claim of standards compliance, protocol qualification or perception. A positive
pressure step measures steady flow only. Use `--request pumping`, `perception`,
`virtual`, `product` or `aggregate` to see the corresponding refusal and next action.
The missing vapour-transport model, sensory evidence and product thresholds remain
separate questions. No measurements or estimates enter the material database.
