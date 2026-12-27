# Can the same foam meet the load and density limits?

Run this [synthetic coupon](foam-firmness.toml) from the repository root with Python 3.11 or later.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/firmness.py" "$D/foam-firmness.toml" \
  --stress-kpa 2.02 2.12 3.03 3.18 --max-density-kg-m3 20
```

After subtracting the 0.2 N unloaded indication, the force is 20 N at 25% compression and
30 N at 40%. The area of the unloaded face is uncertain, between 9,500 and 10,500 mm².
A larger area lowers both the nominal stress and the apparent bulk density.

| Reading | Range before applying limits | Requested range |
|---|---:|---:|
| Stress at 25% | 1.9047–2.1053 kPa | 2.02–2.12 kPa |
| Stress at 40% | 2.8571–3.1579 kPa | 3.03–3.18 kPa |
| Bulk density | 19.0476–21.0527 kg/m³ | at most 20 kg/m³ |

All three ranges overlap their targets. **No single face area works.** With 4 g of foam
and an initial thickness of 20 mm, the density ceiling requires at least 10,000 mm².
Even the lower stress limits require at most 1,000,000/101 mm² (about 9,901 mm²).
The lowest compatible density is 20.2 kg/m³. Measuring the outline more precisely
within its stated range cannot resolve the conflict.

If the specification gives forces directly, enter them in newtons. Here 19–21 N and
29–31 N with a ceiling of 22 kg/m³ cover the full input range.

```sh
python3 -IB "$D/firmness.py" - --force-n 19 21 29 31 --max-density-kg-m3 22 --json \
  < "$D/foam-firmness.toml"
```

## Reading a result

Omit all limits to see just the bulk density and the two force and stress ranges.
Either pair of windows can be used alone, and a density ceiling is optional.
The four numbers always give the lower and upper limits at 25%, then at 40%.
The program never supplies a target of its own.

* `inside` means every compatible input lies strictly within all the requested limits.
* `outside` means no common input reaches all the requested ranges even if the edges count.
* `unresolved` means one choice works with edges included and some choice touches or crosses a limit.
  For this example, raising the ceiling to exactly 20.2 gives only a boundary fit.

The comparisons use exact fractions. The table and terminal round endpoints outward to four
decimal places. With `--json`, read `comparison.before_density_limit` to see what the two
windows permit before imposing the density ceiling. A null value means they are already
incompatible. Its `minimum_density_example` gives actual input choices attaining the lower
endpoint. When the ceiling excludes even this example, it cannot serve as a passing coupon.
The original inputs and the SHA-256 of the exact TOML bytes are included. A refusal exits
with code 2 and gives a correction. A completed comparison, including `outside`, exits with 0.

## Enter a record

Copy the keys and units of [foam-firmness.toml](foam-firmness.toml). Use one UTF-8 file
up to 16 KiB. Numbers are quoted decimals with up to 13 integer and 12 fractional digits.
For a single reading repeat it as both endpoints. Keep every interval in ascending order.

* Set `origin` to `reported` for supplied readings or `synthetic` for an example. Identify the
  specimen, state, method, conditioning and sources for the force and dimensions. The reader
  records these descriptions without verifying source documents.
* Use direct full-face readings at the two specified deflections from the initial unloaded
  height. Declare the actual loading rate in mm/s, shared dwell in seconds at each point,
  temperature in kelvin and relative humidity in percent. Record the loading history in
  `method`. Partial indentations, unloading curves and interpolation between strains fall
  outside this calculation.
* Enter the original face area in mm², uniform unloaded thickness in mm and mass in grams
  of the same specimen in that state. Use the full initial area even if the foam bulges.
* Use compression-positive indicated N for the two readings and the unloaded zero. The zero
  may be negative. The corrected forces must stay nonnegative. One positive gain and one
  zero apply throughout. For readings already corrected, use gain one and zero offset.
* The supplied intervals describe simultaneous bounds. Every combination is allowed except
  that each shared input has only one value. If the instrument changed calibration or other
  dependence matters, the reported witnesses may not represent the experiment.

## How the common area is found

Let `A` be the initial area, `H` the initial height, `m` the mass, `g` the gain, `r` the indicated
load and `z` the unloaded reading. In the units above,

```text
force (N)        = g (r − z)
stress (kPa)     = 1000 g (r − z) / A
density (kg/m³)  = 1,000,000 m / (A H)
```

Write the requested response as `(r − z) / x`. For a force window, `x = 1/g`. For a stress
window, `x = A/(1000 g)`. With readings from `a` to `b` and limits `L` to `U`, some reading
works precisely when `a − U x ≤ z ≤ b − L x`. At both deflections, each lower bound on
the same zero must be at most each upper bound, including the limits on the unloaded
reading itself. These linear inequalities trim the possible range of `x`.

With stress limits the largest area is the smaller of the original upper bound and
`1000 g_max x_max`. Both the original bound and the allowable area at fixed gain increase
or stay constant as `x` increases. Force limits leave the area unchanged. The largest area,
greatest thickness and smallest mass therefore give the lowest compatible density. The
[tests](test_firmness.py) independently enumerate vertices in gain, corrected offset and area.

This is a calculation on an individual record for the firmness question in §38.5.
The result remains Estimated and the product verdict stays Indeterminate. It provides
no material model, standard compliance, task qualification or service-life inference.
[Oscillatory storage](DMA.md#does-the-foam-stay-inside-its-storage-band) and
[recovery after release](RECOVERY.md) need their own readings.
