# Does the foam keep its shape when the filling melts?

Both [synthetic contacts](CONTACT_BALANCE.md) absorb more than 350 J/m²
at the face. Now heat a sister cut from each sheet above the end of
melting for ten minutes, with nothing holding its edges in place.
The centre of C-7 keeps its full thickness. Its edge falls from 25 to
15 mm. Measuring only the centre would miss the collapse.

Run from the repository root with Python 3.11 or later.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/contact_balance.py" "$D/foam-plate.json" "$D/contact-balance.json" \
  --tolerance 1 --hot-shape "$D/hot-shape.json" --limits 350 5 3
```

| Separate observations | R-4 and R-6 | C-4 and C-7 |
|---|---:|---:|
| Front heat during contact, J/m² | 400 | 530 |
| Minimum margin above end of melting, K | 3 | 2 |
| Largest absolute change in a dimension | 2% at centre | 40% at edge |
| Release per hot cut, mg | 9/8 to 19/9 | 15/8 to 25/9 |

Only C-7 falls outside the 5% shape limit. Both cuts remain below 3 mg.
The first limit is minimum **front heat**, which includes more than the
energy of melting. The second and third are maxima. `inside` requires the
whole interval to lie strictly on the requested side. A touch or overlap
gives `unresolved`. `--tolerance` belongs to the heat balance alone. Omit
`--limits` to see the observations without comparing them to trial values.

## Bring a matched hot hold

Use [hot-shape.json](hot-shape.json) as the input template, up to 128 KiB
of UTF-8 JSON. Give all endpoints as quoted decimals in increasing order,
repeating an endpoint for an exact reading. Set `balance_sha256` to the
`input_sha256` in the heat balance JSON. This binds the original bytes,
including the final newline. The balance in turn identifies the plate file.

1. Keep the same origin (`reported` for observations), material, state and
   contact coupon for each role. Use two fresh sister cuts from those
   preparations. Name the imaging method and registration points. Match
   cut size and collection geometry when comparing amounts per cut.
2. State the duration in seconds under self-weight on a flat base with
   free edges. For each cut record the measured upper end of melting and
   the temperature range across the **whole cut throughout that hold**.
   The coldest supported temperature has to exceed the highest possible
   end of melting. A set point alone cannot establish this.
3. Give length, width, then thickness at each of 1 to 64 named positions
   in the same order before heating and at the hot endpoint, in mm.
   Record zero if the material has left a position. For initial dimension
   `u` and hot dimension `v`, signed change is `100 (v/u − 1)` percent.
   The largest magnitude counts both swelling and collapse. The ranges
   allow independent endpoint errors at each gauge.
4. Weigh the collector before and after each run in indicated mg. Repeat
   the same procedure for an empty blank and for a separately measured
   dose passed through the same collection path. Supply the balance gain
   in true mg per indicated mg. Include all four pairs of gross weights.

## Why the paired difference resolves the order

For a change in indicated weight `d`, subtract the common blank change
`b`. Let `c` be the change on the spiked collector, `m` the known dose,
`g` the gain and `η` the fraction recovered. The shared conversion is

```text
x = g/η = m/(c − b)
release = x (d − b)
candidate − reference = x (d_candidate − d_reference)
```

The example gives `x = 10/(9 − b)` with `b` between 0 and 1 mg. The
two release ranges overlap. Yet C-7 releases **2/3 to 3/4 mg more** for
every shared setting. Subtracting unrelated extremes would give the
wrong impression that the order can reverse.

The spike must stand clear of the blank across both ranges. The reader
requires nonnegative release and recovery above zero and at most 100%.
It flags when these conditions exclude some combinations and refuses
if none remain. For each feasible blank the bounds on `x` come from
the dose, spike and minimum gain. Between changes of active bound the
extremes are linear or ratios of linear functions of the blank. Checking
the ends of those intervals gives the reported ranges. Add `--json`
for the exact fractions, individual signed changes and settings that
attain each endpoint. Use `--replay FILE` with the same arguments to
check a saved JSON answer. One input path can be `-` for stdin.

The result is `Estimated`. These observations cover the listed locations
at the end of one hold. They do not identify the collected material,
measure release per unit area or time, or establish containment in use.
Confirm temperature coverage, sample edges and collector recovery before
interpreting a difference. Use a separate assay for chemical identity.
