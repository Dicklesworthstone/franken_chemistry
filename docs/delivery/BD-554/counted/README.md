# How often did a whole batch help on both contacts?

Run this example from the repository root. Python, NumPy and SciPy are sufficient.
The five illustrative observations have counts 1, 2, 4, 2 and 1. They are synthetic
stress cases. The counts are assumptions, with no claim about real frequencies.

```sh
D=docs/delivery/BD-554
C="$D/counted"
python3 -IB "$D/cycles.py" blend "$C/recipe.json" "$C/synthetic-cards.json" \
  "$C/article.json" "$C/protocol.json" --freeze-shift-K 4 \
  --relaxation docs/lab-notebook/cooling-rate/rates.json --empirical "$C/observations.json"
```

Look under `empirical`. With these **synthetic** pure-property cards the two mean
front heat transfers are approximately 13.816 and 8.800 kJ/m². The output unit is J/m².
All five histories transfer more heat than their own sensible controls on both uses.
Finite transition rates reduce the two-contact mean by about 140 J/m² relative to
the instantaneous model. These estimates exercise the calculation only.

[recipe.json](recipe.json) was issued for the [split recipe](../../../lab-notebook/melting/variant.toml).
[observations.json](observations.json) packages the corresponding illustrative balance selections.
The [article](article.json), [contact protocol](protocol.json) and [rate constants](../../../lab-notebook/cooling-rate/rates.json)
are assumptions. [synthetic-cards.json](synthetic-cards.json) uses round, invented parameters to make
this example portable. Do not reuse them as material properties or expect the historical study values.

## Does keeping the premixes separate help?

The [control recipe](../../../lab-notebook/melting/control.toml) adds one final mix.
Use its [recipe report](pooled-recipe.json) and [observations](pooled-observations.json)
with the same cards, uniform article, contact protocol and relaxation assumptions.

```sh
D=docs/delivery/BD-554
C="$D/counted"
python3 -IB "$D/cycles.py" blend "$C/recipe.json" "$C/synthetic-cards.json" \
  "$C/article.json" "$C/protocol.json" --freeze-shift-K 4 \
  --relaxation docs/lab-notebook/cooling-rate/rates.json --empirical "$C/observations.json" \
  --pooled-control "$C/pooled-recipe.json" "$C/pooled-observations.json"
```

Read `split_minus_pooled_front_J_m2`. On the synthetic inputs, the split article takes up
about 3.81 kJ/m² more on the first contact and 0.71 kJ/m² more on the second.
`by_point_and_use` shows how much those differences vary by batch.
`pooled_control` contains the full second simulation. Each route starts with its own
recipe and reports. Comparison requires the same commanded formulation, original premixes,
weighing, labels, observations and counts. Ordering the reports differently is fine.
Both routes assume the stated degree of mixing persists. This test cannot establish
whether a material would actually keep the phases separate.

## Using the finished weighing

Run this when the balance record includes the whole article after processing. This example uses
two **synthetic** selections with counts 1 and 3. It treats three fully retained slots as active.
The remainder is assumed immiscible and contributes only to the bulk sensible and transport model.
The treatment of the fourth slot is artificial. It does not describe the behaviour of a real ingredient.

```sh
D=docs/delivery/BD-554
C="$D/counted"
python3 -IB "$D/cycles.py" blend "$C/recipe.json" "$C/synthetic-cards.json" \
  "$C/finished.json" "$C/protocol.json" --freeze-shift-K 4 \
  --relaxation docs/lab-notebook/cooling-rate/rates.json --empirical "$C/finished-observations.json"
```

The [example reports](finished-observations.json) combine the first and last feed selections
from the earlier example with independently calculated article fields for this
[weighing](finished-weighing.toml). The final indications are 95 and 95.9 g. Applying the same
scale and offset as the matching feed gives 94.907 and 95.9939 g. Each separate feed indication
gets its own offset. The whole article gets one. All 128 corners of the indication and calibration
box were used to calculate the example projections. The Rust recipe example reproduces every
field of these reports from the readings below.

In [the thermal inputs](finished.json), `retained_pcm` replaces both `rho_kg_m3` and
`active_mass_fraction`. Supply the positive face area in m², the active slot names and a source
for the inert remainder assumption. Use uniform loading without `front_to_back`. Each active slot
needs its own retention declaration in the weighing. The model uses the original premix boundaries
for the active ingredients. It needs pure cards only for those ingredients. A final weighing without
this explicit model is refused in the thermal blend commands.

For each draw, `dispensed_masses_g` contains the original feed. The selected `article` reports
corrected mass, unassigned loss, retained fractions and the remaining fraction. The solver divides
`active_mass_g` by corrected finished grams for loading and uses finished kilograms divided by
area times unloaded thickness for density. Compression preserves mass per area. `empirical.article`
reports the exact count-weighted mean of the finished masses, losses and within-article fractions.
The example gives 95.722175 g mean finished mass and 4.323825 g mean loss. Net loss alone cannot
identify what left the batch.

On the supplied grid, mean front heat uptake is about 18.46 and 18.20 kJ/m² for contacts one
and two. Quadrupling the article and probe cell counts and dividing both time steps and
`grid_K` by four gives 18.56 and 18.31 kJ/m². These estimates test numerical sensitivity only.
For a single selection, pass a full individual report to `exposure.py blend --weighed` or
`cycles.py blend --weighed` with the same thermal inputs.

## Selecting the right input

- Use `--weighed` for a single weighing or the supported witnesses described in the
  [model guide](../README.md). Use `--sample` for ordinary unweighted reports.
- Use `--empirical` instead when the observations have stated occurrence counts.
  The outer object contains a count `source`, a `counts` object keyed by exact selection label,
  and the complete `sample` accepted by the unweighted path. Include 1 to 64 distinct labelled
  observations, each with an integer count from 1 to 4,294,967,295. There is no expansion into copies.
- Every observation must share the command, recipe digest, weighing digest, support and calibration.
  Within each observation all slots use the same scale and offset. Group masses and shares must
  agree with the corrected individual readings. The checks test internal consistency. Source
  authenticity and the sampling design require separate evidence.

The Rust recipe example accepts `--empirical SOURCE` after the weighing path, followed for each
observation by `--count N --balance-point SCALE OFFSET_G LABEL`, one `--feed-reading SLOT GRAMS`
per slot and `--article-reading GRAMS` if the weighing includes an article.
Reserve `--count` as the separator.

## Save the readings and repeat the calculation

Use the built `fchem-formulation` example executable as `recipe` on your path. Run both
commands on the same host or copy the binary sample between hosts. With a remote build,
the file is created on the machine running the example. Choose a new output location.

```sh
D=docs/delivery/BD-554
C="$D/counted"
work=$(mktemp -d "${BUILD_SSD:?}/scratch/finished.XXXXXXXX") || exit 1
R=docs/lab-notebook/melting/variant.toml
recipe weighed "$R" "$C/finished-weighing.toml" \
  --save-sample "$work/finished.bin" --empirical 'synthetic finished pairs' \
  --count 1 --balance-point 0.999 0.002 illustrative-joint-0 \
  --feed-reading A_decanoic 30.671 --feed-reading A_dodecanoic 19.474 \
  --feed-reading B_decanoic 42.794 --feed-reading B_hexadecanoic 7.061 --article-reading 95 \
  --count 3 --balance-point 1.001 -0.002 illustrative-joint-4 \
  --feed-reading A_decanoic 32.671 --feed-reading A_dodecanoic 17.474 \
  --feed-reading B_decanoic 40.794 --feed-reading B_hexadecanoic 9.061 --article-reading 95.9
recipe weighed "$R" "$C/finished-weighing.toml" \
  --replay-sample "$work/finished.bin" |
python3 -IB "$D/cycles.py" blend "$C/recipe.json" "$C/synthetic-cards.json" \
  "$C/finished.json" "$C/protocol.json" --freeze-shift-K 4 \
  --relaxation docs/lab-notebook/cooling-rate/rates.json --empirical -
```

Keep the exact recipe and weighing files. Even changing a comment changes their digests.
Replay checks the file checksum and recomputes each result from the counted readings.
It accepts up to 2 MiB. Use `--replay-sample -` to read the binary file from standard
input when both documents are paths. To add a command check to the new report, put
`--check-command` before `--replay-sample`. The checksum cannot authenticate the source.

The pipe carries one UTF-8 JSON report. The Python commands here accept `-` for a
weighing, sample or counted sample up to 16 MiB. Larger reports need a file. Each
command still requires the matching input format. For example, `reversible.py --weighed -`
uses the normalized support without a selection, while `--empirical -` uses counted points.

## What the averages mean

Normalize each batch **before** weighting it. For example, a batch with 8 g of A in 16 g and
three with 12 g of A in 20 g give mean A share 23/40. Pooling all grams gives 44/76.
The simulator uses the former for `mean_feed_fraction` and solves each history independently.
Each material and its paired controls retain their own state through rest and reuse.

`positive_total_fraction` counts observations with a strictly positive sum over contacts.
`positive_every_use_fraction` requires a positive value at every contact of the same observation.
The sign is numerical. Tiny differences need a convergence and measurement check.

For a matching reactive recipe run
`python3 -IB "$D/reversible.py" study.json --feed feed.json --empirical observations.json`.
At the final plate knot each layer reports mean gel mass fraction, the fraction with strands
in every cell, the corresponding fraction for original bonds, and the fraction connected
without the original network. These are paired within each draw. They do not measure adhesion,
tensile strength or stress retention. The cooling recipe above is unsuitable for this mode.

[Back to the reference guide](../README.md) · [Lab notebook](../../../lab-notebook/README.md)
