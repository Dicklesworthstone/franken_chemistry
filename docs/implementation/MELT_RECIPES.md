# Which splits of a binary core meet the heating targets?

For two feeds with known pure properties, `fchem meso melt-recipes` finds every setting of a scale
that covers one to eight equilibrium heating requirements. It tests the same two nominal masses as a
mixed core and as separate capsules. This is a conditional estimate for J-A. The command takes the
melting points and heats of fusion as inputs. It cannot infer them from chemical structures.

Use kelvin for both pure melting points and **every** `--window` endpoint. As in
[`melt-window`](MELT_WINDOW.md#kelvin-or-celsius), a value below 200 K needs its own
`K` suffix. For a 20 °C to 35 °C window requiring 90 J/g, write
`--window 293.15 308.15 90`. The heating minimum stays in J/g.

Check the [units of the feeds](MELT_WINDOW.md#grams-or-kilograms) and the last number
in **each** window. A requirement of 65000 J/kg goes in as `65` or `65J/g`. A genuine
minimum above 3000 J/g must carry the `J/g` suffix, just like a feed heat that large.
This check leaves the batch, step and weighing tolerance in grams.

## A two-window example

In this invented scenario each component has molar mass 100 g/mol and heat of fusion 200 J/g. A melts
at 300 K and B at 320 K. The 100 g nominal batch uses whole grams and each mass can be off by 0.5 g.
Require 110 J/g on warming from 250 to 310 K and 65 J/g from 310 to 330 K, inclusive.

```bash
fchem meso melt-recipes --first A 100 300 200 --second B 100 320 200 \
  --batch-g 100 --step-g 1 --error-g 0.5 \
  --window 250 310 110 --window 310 330 65 --source 'invented pair'
```

| Nominal grams of A | Mixed core | Separate capsules |
|---|---|---|
| 1–12 | can miss | can miss |
| 13–14 | covers | can miss |
| 15–55 | can miss | can miss |
| 56–67 | can miss | covers |
| 68–99 | can miss | can miss |

With the feeds separate the first window melts only A, the second only B. Their requirements imply
at least 55% A and at least 32.5% B **by actual mass**. Even the low end must reach 55%, so a 55 g
setting is insufficient. At a 67 g setting, the high end is 67.5% A and the other feed still supplies
exactly 65 J/g. The mixed charge can dissolve B in the first window. Only about 21.53% A is needed to
leave no solid at 310 K. That would leave no latent heat at all for the second window.

With `--error-g 2`, every mixed setting can miss, while 57–65 g of A still cover both windows in
separate capsules. A more accurate scale changes the set of choices even at the same nominal step size.

### Recheck one example

With `--format json`, each `bands` row includes an `example` at the middle tick rounded down. The
first qualifying mixed example above gives 13 g of A and 87 g of B. Its possible mass fractions run
from 0.125 to 0.135. Pass those exact numbers to the forward comparison.

```bash
fchem meso melt-window --first A 100 300 200 --second B 100 320 200 \
  --first-share 0.125 0.135 --kelvin 250 310 --source 'invented pair'
fchem meso melt-window --first A 100 300 200 --second B 100 320 200 \
  --first-share 0.125 0.135 --kelvin 310 330 --source 'invented pair'
```

For the mixed core, `pooled_j_g.min` is about 116.104 and 74.608 J/g respectively. The first is
attained at the low end and the second at the high end. Do not add these two worst cases. They describe
different weighings. For the separate feeds the minima are 25 and 173 J/g. Save the original JSON and
use `fchem replay FILE` to check the whole calculation. Changing a bound by one step changes the answer.

## Reading a setting

Give the two distinct names followed by molar mass in g/mol, pure melting temperature in K and heat of
fusion in J/g of that feed. Use positive numbers and state the source. Inputs may be integers, finite
decimals or ratios. The source text records what the caller supplied. It does not establish its accuracy.

Use nominal batch mass B, common step d and absolute error e in grams. The batch must be a whole number
N = B/d of steps, from 1 to 1,000,000,000. Require 0 ≤ e < B/2. At tick k, weigh kd of the first feed
and (N−k)d of the second. Accept only k from ceil(e/d) to N−ceil(e/d) inclusive. This ensures nonnegative
actual masses under the full errors and a positive combined actual mass. An empty setting range refuses.

If the actual masses are X and Y, the first mass fraction X/(X+Y) increases with X and decreases with Y.
The two opposite error corners keep their sum at B, even though the sum need not be B elsewhere. Thus
the exact possible range at k is

```text
[(kd−e)/B, (kd+e)/B].
```

Every fraction between the limits is possible. The argument requires the whole independent error box.
A common calibration offset, a gravimetric top-up to a fixed actual total, uncertainty in the pure data,
or steps on only one weighing would need their own support.

- Each band lists the inclusive first-feed step counts `low` to `high`. Multiply by d for grams.
- `covers` means every allowed weighing of each setting reaches all the minima for that construction.
- `can-miss` means each setting has some allowed weighing that fails some requirement. This can happen
  even if the nominal mixture meets every target. No probability or failure frequency is inferred.
- `unresolved` means rounding has left at least one comparison open and no definite shortfall was found.
- `example.minima` follows the order of the `--window` groups. It describes just the example setting.
  The pooled minimum is enclosed by numerical bounds. The separate minimum is an exact rational value
  under the supplied model. The example is convenient for checking, with no claim of optimality.

## A check that endpoint sampling misses

```bash
fchem meso melt-recipes --first A 100 300 200 --second B 100 320 200 \
  --batch-g 100 --step-g 1 --error-g 10 \
  --window 285 301 10 --source 'invented pair'
```

At 58 g of A the allowed shares span 0.48 to 0.68. The two ends supply about 40.73 and 14.10 J/g
in the mixed core. Between about 0.603 and 0.656 the pool is already liquid at 285 K. Its available
heat of fusion is zero. The mixed settings that cover 10 J/g are 16–47 and 78–90. A search that
tries only the two ends, or assumes there is just one interval to find, gets this case wrong.

## How the search works

At fixed pressure the [binary model](MELT_WINDOW.md) combines pure crystals, one ideal liquid and
constant heats of fusion. Each window starts at equilibrium. The same end states, liquidus boundaries
and piecewise affine heat functions serve both the forward and inverse commands.

1. Prepare both equilibrium states once per heating window. For a block of consecutive settings,
   enclose their mass fractions by the interval from the lowest possible first share to the highest.
2. A sufficient lower bound over that entire interval proves coverage for every setting. If the
   maximum in one window is below target, all settings can miss. A single failing composition also
   suffices if it lies in the **intersection** of all their supports.
3. Otherwise split the block and test both halves. A failure in a gap between settings cannot by
   itself rule out either setting. At one setting the interval is exact. Its two ends and at most
   four changes of slope enclose the true extrema. Keep equality when exact rational arithmetic
   establishes it, including a whole-component melt. Leave unresolved numerical ties visible.
4. Join consecutive settings only when both classifications match. The search stops with a typed
   refusal if it would visit more than 16,384 blocks or need more than 128 bands. It never returns a
   partial set as complete. With only one step and zero error, the only settings are the pure feeds,
   so a eutectic between them cannot affect the result.

When an endpoint falls on unresolved coexistence, move the endpoint or measure the phase fractions
and integrated heat. A setting with no feasible construction under the model is a useful answer. The
calculation gives no guarantee for a real material. It leaves out the shell, sensible heat, nucleation,
cooling, encapsulation and contact time. Use matched heating scans (PROT-DSC-02), confirm the phases
and measure cooling and reheat separately. For finite-time heat uptake in an ideal layer, compare the
chosen nominal composition with [the paired contact calculation](PAIR_TOUCH.md).

[Kernel tests](../../annex/fchem-rung-meso/tests/melt_recipes.rs) cover exact ties, a single qualifying
setting among a billion, label and scale changes, disconnected ranges, missing mass support and
unresolved endpoints. [CLI tests](../../annex/fchem-cli/tests/melt_recipes.rs) compare the forward
calculation, source and argument binding, the [schema](../../annex/fchem-cli/schemas/meso-melt-recipes.schema.json),
and replay.
