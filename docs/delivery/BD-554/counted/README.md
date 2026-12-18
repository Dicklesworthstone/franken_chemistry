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

## Can weighing change whether both cells enter the window?

In the [two-cell split](../../../lab-notebook/thermal-memory/split.toml), the two stocks contain
the same ingredients in different proportions. The exchange model holds each cell's total mass fixed
and conserves each ingredient across the two cells. It assumes both cells stay liquid during contact.

[The weighing record](split-weighing.toml) and [two counted selections](split-observations.json)
are synthetic. This example uses a fixed open window (0.293, 0.476) in acid mass fraction and a
60 s liquid hold. It tests sensitivity to weighing. It supplies no evidence of melting, crystal
formation, optical contrast, or the rate achievable in a real device.

```sh
python3 -IB - <<'PY'
import json, subprocess, sys
from pathlib import Path
d = Path("docs/delivery/BD-554")
n = Path("docs/lab-notebook/thermal-memory")
def read(path):
    return json.loads(path.read_text())
inputs = dict(recipe=read(n/"extension/split-report.json"), packages=["A","B"],
              pair=read(n/"routes.json")["split"]["species"], hold_s=60,
              exchange_g_s=.96, acid_window=[.293,.476])
sample = read(d/"counted/split-observations.json")
higher = sample["sample"]["reports"][1]
support = {k:v for k,v in higher.items() if k != "balance_point"}
def run(operation="exchange", **changes):
    request = dict(operation=operation, inputs=dict(inputs, **changes))
    raw = subprocess.check_output([sys.executable, "-IB", str(d/"thermal.py"), "-"],
                                  input=json.dumps(request), text=True)
    return json.loads(raw)
print(run()["contact"]["status"], run(weighed=higher)["contact"]["status"])
print(run(empirical=sample)["empirical"]["contact"])
print(run(empirical=sample, exchange_g_s=1.003)["empirical"]["contact"])
for rate in (1.003, 1.0036, 1.006, 1.012):
    screen = run("exchange_support", support=support, exchange_g_s=rate)
    print(rate, screen["status"], screen["adverse"]["contact"]["entry_g_s"],
          screen["sufficient_above_g_s"], screen["regions"])
    if screen["status"] == "counterexample":
        print(screen["adverse"]["recipe_args"])

# An independent recovery question. No exchange rate or hold enters the calculation.
inputs.pop("exchange_g_s")
inputs.pop("hold_s")
assay = dict(fraction=.410, error=.001, unrecovered_g=0)
for feed in ({}, {"weighed":higher}, {"support":support}):
    result = run("assay_window", assays=[None,assay], inventory_error_g=0,
                 source="synthetic recovery", **feed)
    print(result["status"], result["acid_fractions"])
PY
```

| Rate | Result under these assumptions |
|---|---|
| 0.96 g/s | The commanded stocks enter the window. The higher-acid selection misses it. The two selections carry counts 1 and 3, so only 1/4 of the declared occurrences enter. |
| 1.003 g/s | Both sampled selections enter. A permitted calibration and four simultaneous readings require more than 1.00350 g/s. Replay the returned `recipe_args` against the same split and weighing TOML. |
| 1.0036 g/s | Sufficient after splitting the uncertainty range into smaller boxes. |
| 1.006 g/s | Sufficient once the acid inventory constrains the total mass. The earlier bound using separate extrema left this unresolved. |
| 1.012 g/s | Sufficient for the entire stated weighing range under the constant liquid exchange model. |

Choose one input alongside `recipe`, ordered `packages` and ordered ingredient IDs in `pair`.

* With no balance input, the calculation uses `command.grams`. The first ingredient is the one
  being assayed. A `weighed` report with a selected balance point supplies `selected.grams` in the
  same order. These are dispensed masses before any losses. This also works for `infer_exchange`,
  `lamella`, `rebalance`, `assay_window`, `history`, `phase_witness` and `phase_design`.
  A proposed redesign needs its own recipe.
* Use `empirical` for a counted receipt from the recipe engine with `exchange`, `history` or
  `phase_witness`. Each point keeps both cells together. The summaries count unresolved outcomes
  and phase refusals separately. A missing or inconsistent row invalidates the sample. Recovered
  assays belong to individual preparations. In `history`, check `both_visible_then_clear` for cold
  visibility followed by warm clearance. The bounds average the per-selection joint bounds.
* Use `support` with `exchange_support`, `exchange_series` or `assay_window` for the feed report before selecting any
  point or attaching a finished article. The exchange calculation needs a positive hold and a resolved
  pooled composition inside the window across the entire support. Generated examples carry no probability weight.

### Why the rate has two limits

For cell masses `m,n`, pooled fraction `p`, initial fraction `w`, rate `k` and hold `t`,
the final fraction is `p + (w − p) exp(−kt/H)`, with `H = mn/(m+n)`. For window `(L,U)` the
entry threshold is `H/t × log(1 + max(0, (L−w)/(p−L), (w−U)/(U−p)))`. Both cells must enter.
A tie at a window edge stays unresolved.

Holding the other five inputs fixed, each fraction is a ratio of affine functions of one
reading, scale or offset with positive denominator. Its extrema occur at corners of the six-dimensional
box. The reduced mass H increases with each mass. The largest rate among the 64 corners gives an
attainable example. For a sufficient rate, the calculation separately bounds H, starting fractions
and pooled margins, narrowing the window by 32 binary64 spacings at one to guard rounding.
These extremes can require different calibrations. The resulting upper limit can be conservative.

The inventory bound limits that overestimate. Write `H = M x(1−x)` for total mass M and cell mass share x.
For a starting fraction w above U, the logarithm `f(p) = log((w−p)/(U−p))` increases with pooled fraction p
and is convex. The mass multiplying it cannot exceed either the largest total mass or the maximum
available acid mass divided by p. Up to the crossover of those limits, the largest product occurs at
the crossover. Beyond it, `f(p)/p` takes its maximum at an endpoint by convexity. Apply the same argument
to the other ingredient at the lower limit. This drops the sufficient rate from about 1.01159 to
1.00367 g/s in the example.

If the tested rate remains undecided, the calculator subdivides the box with the highest remaining
bound, keeping all other boxes covered. The reported sufficient rate can tighten with the query.
At 65 boxes an undecided case stays unresolved. Use `adverse.recipe_args` to replay the strongest
example found. It can lie between the original corners, particularly for unequal stock masses.

### What can a single recovered assay establish?

In the example the simulated cell B assay is 41.0% ± 0.1 percentage point, with complete recovery
and exact total acid. The command puts cell A inside the window, and the higher-acid selection puts
it outside. With the full support, A can range from about 46.15% to 47.97%. The call is unresolved.

For each cell of mass m, the possible recovered acid mass in the original cell ranges from
`(m−d) max(0,y−e)` to `(m−d) min(1,y+e) + d` for reading y, absolute error e and missing mass bound d.
The same two acid masses must sum to the dispensed acid within the inventory error. Both cell masses
stay fixed for each weighing. The solver uses the displayed decimal assay inputs as rationals, shares one
scale and offset, and divides all constraints by each cell mass in turn to optimize that cell's fraction.

`extrema` gives the low and high examples for each cell in package order. Combining separate extrema
can describe an impossible batch. A separate solve maximizes the shared clearance from all four limits
in grams. A positive `max_joint_margin_g` gives a simultaneous interior example, zero allows only a boundary
tie and a negative value excludes even the closed window. For the decision alone, a guard of 64 binary64
spacings at the largest total mass keeps near ties unresolved. A conflict with every supported inventory
produces a refusal. These are bulk compositions. The assay cannot establish spatial uniformity or
identify the exchange mechanism.

## Can a clear reading hide incomplete mixing?

Yes in the [synthetic example](readout.json). K17 and K29 both appear cloudy cold and clear warm.
The recovered acid fractions put K17 inside the specified window and K29 outside. Reject an optical-only
composition call. Check spatial segregation, recovery and the assumed phase boundaries separately.

Run from the repository root with Python and jq. Score the codes first, then supply the assignment.

```sh
D=docs/delivery/BD-554
panel="$D/counted/readout.json"
blind=$(python3 -IB "$D/thermal.py" "$panel")
printf '%s\n' "$blind" | jq '{blind_sha256, clear_outside_window}'
jq --arg hash "$(printf '%s\n' "$blind" | jq -r .blind_sha256)" '
  .inputs.reveal = {blind_sha256: $hash,
    roles: {K41: "intact", K17: "opened", K68: "pooled", K29: "partial"}}' "$panel" |
  python3 -IB "$D/thermal.py" - | jq '{comparison, clear_outside_window}'
```

The weakest intact cell clears 4.8–5.8 K above the hottest opened cell and 4.5–5.6 K above the
directly pooled control. Both comparisons meet the example's thermal and optical criteria.
The partial control still contradicts the proposed inference from appearance to composition.

* Label each specimen with a unique code and source record. Use `illustrative` for simulations.
  A `batch_record` label is a declaration. The digest covers the parsed inputs and per-code scores.
  It detects changes against a saved result, without proving when the assignments became known.
  Keep the original records and have an independent custodian withhold the assignments.
* Enter each cell by package name. Use the same optical path and a calibrated nominal 32 °C hold.
  The reported temperature interval must contain 32 and lie strictly between 31 and 33 °C.
  Supply unsaturated linear counts with a dark and clear reference and an absolute error per count.
  A visible cold witness needs the entire normalized interval at or below the fixed threshold.
  A clear warm reading must lie strictly above it. `transmission_gap` compares the lowest mixed warm
  transmission with the highest expected visible reading across all primary controls, including cold.
* Enter heating last-crystal bounds in °C or `null` if missing. The intact minimum must reach 33 °C,
  each mixed maximum must stay at or below 31 °C, and each separation must reach 4 K.
  The numerical guard leaves ties within 1e-8 K unresolved. All replicates count. A demonstrated
  failure survives missing data elsewhere. The primary comparison excludes diagnostic controls
  (`partial`, `pure`, `premature`, `no_nucleation`) and retains their individual scores.
* The first ingredient is the acid. For a directly pooled control use two separately weighed aliquots.
  Supply fixed isolated masses, total acid and inventory uncertainty in grams. For a split with stable
  cell masses, `inventory` may instead contain `recipe`, `support` and `inventory_error_g` as in
  `assay_window`. Use the compiler ingredient IDs for `pair` and a separate weighing record per specimen.
  Use `null` for an unassayed cell, and for the inventory when neither cell was assayed.
  Missing recovery supplies no composition evidence. The thermal and optical result grants no
  authority over composition, trigger performance, novelty or practical use.

### Do the opened cells agree with the directly pooled controls?

Set `max_acid_spread` before scoring the codes. This optional limit applies to the largest absolute
difference in bulk acid mass fraction across **every cell of every opened and pooled replicate**.
It covers discrepancies within a specimen as well as between preparations. A value of 0.003 allows
a spread below 0.3 percentage points. This example uses that value only to illustrate the decision.

Run from the repository root. The second assignment deliberately counts the partially mixed
specimen as another opened replicate. For real data, retain the original assignments with an
independent custodian. The blind digest binds the observations, scores and tolerance. It cannot
authenticate the assignment supplied at reveal.

```sh
python3 -IB - <<'PY'
import json, subprocess, sys
from pathlib import Path

root = Path("docs/delivery/BD-554")
panel = json.loads((root / "counted/readout.json").read_text())
panel["inputs"]["max_acid_spread"] = 0.003

def score():
    return json.loads(subprocess.check_output(
        [sys.executable, "-IB", root / "thermal.py", "-"], input=json.dumps(panel), text=True))

blind = score()
roles = {"K41": "intact", "K17": "opened", "K68": "pooled", "K29": "partial"}
panel["inputs"]["reveal"] = {"blind_sha256": blind["blind_sha256"], "roles": roles}
for assignment in ("partial", "opened"):
    roles["K29"] = assignment  # Second assignment is a deliberately planted error.
    result = score()["comparison"]
    spread = result["acid_spread"]
    print(assignment, result["thermal_optical_status"], spread["status"],
          spread["bounds"], spread["lower_pair"])
PY
```

| K29 assignment | Thermal and optical result | Acid spread in percentage points | Composition result |
|---|---|---|---|
| Partial control | Meets | 0 to about 0.2202 | Meets |
| Additional opened replicate, planted error | Meets | About 35.37 to 35.82 | Misses |

In the second case the two cells of K29 alone force the disagreement. Every primary control
still passes the thermal and optical checks. These synthetic results concern bulk composition.
They establish neither spatial uniformity nor the cause of a difference.

Read `comparison.acid_spread` separately from `thermal_optical_status`. Its `bounds` are fractions
rounded outward. The decision uses the rational `exact_bounds` before display rounding. The upper
bound must fall below the limit for `meets`. The lower bound must exceed it for `misses`. A tie or
overlap stays `unresolved`. A missing recovery leaves both cells unrestricted. A demonstrated
failure in another replicate survives. A single assay can still constrain its partner through
the total acid inventory.

With fixed isolated masses, a common band must intersect each cell's allowed range and each
specimen's mass-weighted mean range. The largest lower endpoint minus the smallest upper endpoint,
clipped at zero, gives the minimum spread. For two cells this is attainable. Clip both ranges to
that band, choose an allowed total and distribute the acid between the cells. `minimum_example`
reports one such allocation in package order. The maximum compares upper and lower endpoints of
**distinct** cells. The limiting pairs name the specimen codes and packages. A null package means
the specimen mean.

For weighed feeds the solver bounds the mean over the **same** weighing and acid balance as the
two cell fractions. Their extrema can require different readings. The spread bounds then enclose
the possibilities, `tight` is false and no simultaneous example is claimed. `unresolved_codes`
lists missing inventories and cases where only the numerical guard allowed an inventory match.

### Could one exchange rate explain both clear specimens?

As a falsification check, suppose K17 and K29 started with the same fixed split and each had
59–61 s of liquid contact. The two illustrative observations then contradict a common constant
exchange rate. To reproduce the calculation, keep the initial masses fixed and use the recovered
fractions and loss bounds in the example. This calculation assumes exact total acid conservation.

```sh
D=docs/delivery/BD-554
jq '.inputs | {
  operation: "exchange_series",
  inputs: {
    grams: [[3.796, 45.651], [40.201, 10.352]],
    acid_window,
    trials: (.specimens | {K17,K29} | map_values({
      liquid_s: [59,61], assays: [.cells.A.assay, .cells.B.assay]
    }))
  }
}' "$D/counted/readout.json" | python3 -IB "$D/thermal.py" -
```

K17 needs at least about 2.39 g/s and permits arbitrarily fast exchange. K29 allows at most
about 0.30 g/s. If K29 could have had just 5 s of liquid contact, the ranges overlap.
Measure the time actually spent in liquid contact before attributing the difference to transport.

For exchange rate k, liquid duration t and fixed cell masses a and b, the remaining fraction of
the initial concentration contrast is exp(−kt(1/a + 1/b)). Both assays must agree on one progress
value per specimen. One assay can be `null`. The inverse bounds kt in grams, divides by the
opposite endpoints of the time interval, then intersects all rates. A null upper endpoint means
unbounded. An incompatible series retains the two limiting source labels and every trial.
An optional `acid_window` checks each recovered composition independently of the inferred rate.

Different preparations, loss before isolation or a changing liquid geometry can also break the
fixed-mass model. A selected weighing only describes that selection.

### Does the conflict survive uncertainty in the starting masses?

Yes for the illustrative weighing limits. Even allowing the two preparations to vary independently,
K17 needs at least 2.345 g/s and K29 allows at most 0.308 g/s at 59–61 s. If K17's timing is right,
K29 must have had **less than 7.74 s** of liquid contact for one constant rate to work. Measuring
the opening delay could therefore distinguish a timing explanation from a failure of this model.
These are conditional calculations on synthetic inputs. They establish no property of a device.

Run from the repository root. The example uses the assays alone from the panel and replaces the
fixed inventories with the split's illustrative balance limits. It assumes one balance correction
across the two preparations and no acid loss before isolation.

```sh
python3 -IB - <<'PY'
import json, subprocess, sys
from pathlib import Path

root = Path("docs/delivery/BD-554")
notebook = Path("docs/lab-notebook/thermal-memory")
panel = json.loads((root / "counted/readout.json").read_text())["inputs"]
support = json.loads((root / "counted/split-observations.json").read_text())["sample"]["reports"][0]
support.pop("balance_point")
trials = {code: {"liquid_s": [59, 61], "assays": [
    panel["specimens"][code]["cells"][cell]["assay"] for cell in ("A", "B")
]} for code in ("K17", "K29")}
inputs = {
    "recipe": json.loads((notebook / "extension/split-report.json").read_text()),
    "pair": json.loads((notebook / "routes.json").read_text())["split"]["species"],
    "packages": ["A", "B"], "acid_window": panel["acid_window"], "support": support,
    "shared_calibration": True, "trials": trials
}
for earliest in (59, 7.7, 7.6, 5):
    trials["K29"]["liquid_s"][0] = earliest
    request = json.dumps({"operation": "exchange_series", "inputs": inputs})
    result = json.loads(subprocess.check_output(
        [sys.executable, "-IB", root / "thermal.py", "-"], input=request, text=True))
    print(earliest, result["status"], result["outer_common_g_s"],
          result["trials"]["K29"]["necessary_max_liquid_s"], result["witness"])
PY
```

| Earliest K29 contact duration | What the calculator can establish |
|---|---|
| 59 s | `incompatible`. Even the outer rate ranges are disjoint. |
| 7.7 s | `unresolved`. The outer ranges overlap. The search found no replay. |
| 7.6 s | `witnessed`. About 2.364 g/s works at 60.986 s for K17 and 7.602 s for K29. |
| 5 s | `witnessed`. About 2.967 g/s works at 60 s for K17 and 5.917 s for K29. |

The 7.6 s case needs a closer look. The midpoint readings fail, and testing only corners also
misses a solution. The recovery calculation supplies an interior acid reading for K17. Paired with
a corner for K29, it works at the same scale of 0.999 and offset of −0.002 g. Use the full
numbers in the output to replay it. The table rounds them for display.

Use `support_by_trial` instead of `support` for separately weighed batches. Supply an unselected
weighed-feed report for each trial code, all from the same split recipe and origin, each with its
own weighing digest. A common illustrative support supplies hypothetical ranges only. A single
batch record cannot stand in for several preparations. Within each preparation the two cells
share one calibration. Use the original package and ingredient order for the two assay slots.

Across preparations the default permits independent corrections. Set `shared_calibration` to
`true` if one calibration applies to the whole series. The reports must name the same calibration
source and their scale and offset ranges must overlap. The solver intersects these ranges and
requires one exact scale and offset in every selection. Each preparation still has its own readings.

The recovery calculation first enforces the joint acid balance with zero inventory slack. Write
`r = exp(−kt/H)` for the remaining contrast. Each final fraction is `(1−r)p + r w`, and their
difference is `r(wA−wB)`. Bounds on starting fractions, pooled fraction and reduced mass come
from the balance corners. Intersect both cell constraints and their difference on the **same** r.
The extrema may come from different weighings, so this gives only an outer rate range. For each
trial, divide its upper bound on kt by the largest lower rate bound from the other trials to
obtain `necessary_max_liquid_s`. A null value means no finite ceiling was obtained.

For a positive result the solver tries the input midpoints first. It then adds balance corners and
the weighings from the joint recovery calculation. The `selection` field identifies which worked.
At each weighing it recomputes the admissible exposures from the raw assays and rounds inward.
It intersects the resulting rate intervals across specimens, preserving gaps between alternatives,
and rechecks the returned rate and time for each assay. This finite search can miss other weighings.
A search miss leaves an overlapping case unresolved.

Replay `witness.trials[code].recipe_args` with the corresponding weighing TOML and use
that selection with `exchange`, `witness.exchange_g_s` and the trial's `liquid_s`. The witness
is one modeled possibility. It has no probability weight and supplies no measured rate.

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

For **partial retention**, the weighing report must give a sourced, conditional
`retained_input_fraction` for each affected slot. The thermal reader recomputes its retained
and outgoing masses using the same calibration as the whole article. It checks the support
and each selected observation separately. Leave a slot with zero retention out of
`retained_pcm.slots`. Every listed active slot must contribute positive retained mass.

For a dispensed mass m and a declared fraction q, only qm contributes to the active mixture.
Selective loss therefore changes the mole fractions inside a premix as well as the amount of
active material in the article. The original `dispensed_masses_g` remain available for comparison.
The counted summary reports `mean_net_loss_g` as the sum of `mean_assigned_outgoing_g` and
`mean_unassigned_net_loss_g`. The balance cannot independently establish the declared q values.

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

## Replay a single weighing

To preserve one selection without assigning it a frequency, run the built
`recipe` example from the repository root. This coating example includes a final
article indication. Omit `--article-reading` for feed-only documents.

```sh
data=crates/fchem-formulation/tests/data
recipe_file="$data/recipes/illustrative-2k-pu-a.toml"
weighing="$data/weighings/illustrative-2k-pu-a.toml"
work=$(mktemp -d "${BUILD_SSD:?}/scratch/point.XXXXXXXX") || exit 1
recipe weighed "$recipe_file" "$weighing" --save-point "$work/point.bin" \
  --balance-point 1.01 -0.01 illustrative-selection \
  --feed-reading polyester_diol 70 --feed-reading triol 10 --feed-reading solvent 40 \
  --feed-reading catalyst 0.05 --feed-reading water 0.06 --feed-reading hdi_trimer 41.5 \
  --article-reading 125
recipe weighed "$recipe_file" "$weighing" --check-co2 --replay-point - < "$work/point.bin"
```

The file binds the original recipe and weighing document. Replay checks both, then
recomputes the composition, retention and requested checks from the readings. Use
a new file for each save. A point and a counted sample require their respective
replay flags. The checksum detects damage and provides no proof of origin.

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

## How much rest does each batch need?

This synthetic example tests eight rest times between two 300 s contacts. Require **more than**
9,500 J/m² of extra heat uptake over a matched sensible control on every contact. Also require
**at least** 95% of that batch's first-contact **total** heat uptake. These targets illustrate how
to ask the question. They have no experimental basis.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
D=docs/delivery/BD-554
C="$D/counted"
python3 -IB "$D/cycles.py" blend "$C/recipe.json" "$C/synthetic-cards.json" \
  "$C/finished.json" "$C/protocol.json" --freeze-shift-K 4 \
  --relaxation docs/lab-notebook/cooling-rate/rates.json --empirical "$C/finished-observations.json" \
  --rest-grid-s 120 300 600 900 1200 1800 2400 3600 \
  --minimum-gain-J-m2 9500 --retain-fraction .95 --refine-by 4
```

You can also pipe the replay above into the same command with `--empirical -`. Each candidate rest
replaces the protocol's `rest_s` throughout a fresh run. Each article and its sensible control carry
their own states from contact to rest to reuse. Only the probe is replaced between contacts.

On the supplied grid the first passing rest is **1,200 s**. At 900 s the weakest gain is 9,120 J/m²
and the weakest retention is 93.7%. At 1,200 s, use two of `illustrative-joint-4` limits the gain
at 9,567 J/m². Use two of `illustrative-joint-0` limits retention at 96.2%. Read both labels in
`schedules`. Each row includes the contacts under `by_point_and_use` and each batch's outcome under
`passes_by_point`. The exact `passing_fraction` counts each batch with its stated weight only if it
passes both tests on every use. `shortest_sampled_rest_s` requires every batch to pass and is
`null` if none of the tested rests works for all batches.

The optional `--refine-by` factor (2, 3 or 4) multiplies the article and probe cell counts and divides
both time steps and the transition chart spacing `grid_K` by that factor. Here the finer grid also
selects 1,200 s, though batch 4 now limits **both** metrics. See `refinement.shortest_on_both_s` for
the shortest rest that passes on both grids. This checks sensitivity at two resolutions only.

### Check transition uptake and recharge

Add `--minimum-transition-J-m2 11500 --recharge-fraction .95` to the finished-article command
above. The shortest tested rest that meets **all** targets on both grids increases from 1,200 s
to **2,400 s**. On the original grid the weakest rest releases 85.5% of the stored transition
energy at 1,200 s, 94.7% at 1,800 s and 98.0% at 2,400 s. These are synthetic examples.

Inspect `phase.by_point_and_use` for each contact's heat balance, the separate `rest` balance and
the transition inventory before contact, at release and after rest. See the
[recharge definition and published-foam example](../README.md#how-much-transition-energy-returns-during-rest).
The search keeps `heat_passing_fraction` and `phase.passing_fraction` separate. The combined
`passing_fraction` uses their intersection by observation label. For example, at 1,200 s, changing
the targets to `--retain-fraction .962 --minimum-transition-J-m2 11900` with no recharge target
gives heat success for 3/4 of the weight and transition success for 1/4. No batch meets both.

### When the grid changes the answer

Compare the earlier split and pooled formulations with a different illustrative target.

```sh
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
D=docs/delivery/BD-554
C="$D/counted"
python3 -IB "$D/cycles.py" blend "$C/recipe.json" "$C/synthetic-cards.json" \
  "$C/article.json" "$C/protocol.json" --freeze-shift-K 4 \
  --relaxation docs/lab-notebook/cooling-rate/rates.json --empirical "$C/observations.json" \
  --pooled-control "$C/pooled-recipe.json" "$C/pooled-observations.json" \
  --rest-grid-s 120 300 600 900 --minimum-gain-J-m2 90 --retain-fraction .5 --refine-by 4
```

| Rest (s) | Split passing fraction | Split passing on both grids | Pooled passing on both grids |
|---:|---:|---:|---:|
| 120 | 1 | 0 | 0 |
| 300 | 3/10 | 3/10 | 0 |
| 600 | 9/10 | 9/10 | 0 |
| 900 | 1 | 1 | 0 |

At 120 s the smallest estimated split gain falls from 102 to 84 J/m² on refinement. All five
labels appear in `refinement.schedules[0].changed_points`. Each row's `passing_fraction_on_both`
matches successes by batch before counting them. Only 900 s clears both grids for every split batch.
No tested rest does so for the pooled control. Longer rests can reduce the gain over the control,
so the search tests every listed time. It makes no claim about intervening times or unobserved batches.

Supply 1 to 64 distinct positive rest times and 2 to 20 uses. Without explicit targets, gain must
be positive and uptake must be nonnegative, with positive uptake on the first contact. The work
limit covers all rests, batches, routes, controls and resolutions together. Reduce the grid if
the calculation refuses. All results are **Estimated**. To evaluate actual recovery, measure
repeated contact heat on the same weighed articles and matched controls under the stated load and rest conditions.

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
