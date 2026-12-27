# Recipe-bound PCM recharge with thermal feedback

`recipe_coupled_recharge` connects an authored formulation, its conserved PCM
core, separately identified crystallization and melting DSC records, and a
population thermal history. It computes heat released during recharge and the
capacity available to absorb heat on a later melting scan. A single command
retains the recipe, capsule identity, original material supports, explicit
physical selection, class sources, bath history and numerical diagnostics.

This is an **Estimated, unadmitted calculation conditional on the selected
physical realization**. It combines the existing common-temperature solver with
recipe accounting. It neither propagates the full physical uncertainty through
the nonlinear thermal history nor establishes experimental validation, intact
shells, phase identity or cycling durability.

## Run the authored synthetic control

The argument file
[`recipe_coupled_recharge_args.json`](../examples/recipe_coupled_recharge_args.json)
is an editable JSON array of command arguments. It names the actual illustrative
recipe file and provides every physical, thermal, population and numerical
input. JSON is only a convenient way to preserve spaces and source strings;
the command itself accepts the same ordinary argument list.

From the repository root:

```sh
python3 - <<'PY'
import json
import subprocess
from pathlib import Path

args = json.loads(Path('docs/examples/recipe_coupled_recharge_args.json').read_text())
subprocess.run([
    'timeout', '850', 'cargo', 'run', '-j', '1', '--locked', '--manifest-path', 'annex/Cargo.toml',
    '-p', 'fchem-rung-meso', '--example', 'recipe_coupled_recharge', '--',
    *args,
], check=True)
PY
```

Every material and kinetic value in this control is explicitly synthetic. The
DSC records exercise the caller-declared measurement-card API; no physical DSC
measurement was acquired or authenticated. Success emits one valid JSON record
with schema `fchem.recipe-coupled-recharge.v1`. Typed refusals exit 2.
`fchem meso foam-coupled-recharge` takes the same arguments. With `--format json` the record is in
the `payload` field of a `fchem.cli-envelope.v1` response. For a prescribed bath or an
[isolated receiver](FINITE_BATH_RECHARGE.md#what-can-the-pad-absorb-after-the-receiver-warms-up),
[`exposure.py recharge`](../delivery/BD-554/README.md#start-with-a-partially-recharged-article)
accepts the complete response or the example program's direct record.

The physical batch is the recipe's complete final article after its declared
CO2 loss. The control selects zero escaped CO2, a capsule core share of 0.85,
a crystallization heat of 100 J/g core and a sensible specific capacity of
10 J/(g K). The original supports remain present: core share [0.8, 0.9],
crystallization heat [90, 110] J/g core, and sensible capacity [8, 12] J/(g K).
There is no automatic midpoint or nominal selection.

Independent mass and energy accounting gives:

| Quantity | Synthetic control |
|---|---:|
| Conserved capsule mass | 15 g |
| Selected core mass | 12.75 g |
| Selected shell mass | 2.25 g |
| Full crystallization exotherm | 1,275 J |
| Separate melting DSC reference | [180, 190] J/g core |
| Full later-melting capacity at this selected core loading | [2,295, 2,422.5] J |
| Sensible heat capacity | Selected final article mass × 10 J/(g K) |

The two size classes carry equal shares of the crystallization energy but have
separately declared melting shares of 1/4 and 3/4. They have fixed linear growth
durations of 90 s and 120 s. The first stage is adiabatic for 60 s; the next
continues for 60 s against a cooler bath with finite conductance. In the executed
control, available next-melt capacity rises from approximately [142.53, 150.45] J
to [398.75, 420.91] J. These are synthetic model results, not material measurements.
The original class state and unfinished growth persist between the stages.

## Bind the two calorimetric branches independently

Before `--foam`, supply:

```text
--population-binding CAPSULE_SLOT EXPECTED_CAPSULE_ID RECHARGE_CYCLE SPECIMEN_STATE MELTING_TRANSFER_ASSUMPTION
--crystallization-dsc J/g-core LOW HIGH SOURCE REVISION DOC_BLAKE3 TIER crystallization SCAN_K_PER_MIN CYCLE HISTORY CORE_COMPONENT
--crystallization-transfer ASSUMPTION
--specific-sensible-capacity LOW HIGH KIND SOURCE
--sensible-capacity-assumption ASSUMPTION
--physical-point ESCAPED_CO2_G CORE_SHARE CRYSTALLIZATION_J_PER_G_CORE SENSIBLE_J_PER_G_K SOURCE
--melting-share CLASS EXACT_SHARE
```

`--melting-share` appears exactly once for every coupled class. Its shares sum
exactly to one, independently of the crystallization-energy shares in `--class`.
The melting-transfer assumption declares why those classes and the queried
cycle may use the supplied full-transition melting reference. The separate
crystallization-transfer assumption declares applicability of the exotherm
throughout the sub-melting history. Neither transfer is inferred from the other.

After `--foam`, use the existing strict recipe/PU/foam grammar, including a
separate `--core-dsc` **melting** reference. Both cards must describe the ordered
core of the same capsule, including its specification revision. The binding
checks the full recipe and capsule identity, both DSC revisions, branch, scan
rate, reference cycle and history. A stale capsule ID or wrong DSC branch
refuses before a trajectory is produced.

The complete common-temperature body domain is also the declared applicability
of the constant sensible capacity. The sensible-capacity assumption must name
the whole final article, including inert shell, matrix and retained gas. Latent
heat is accounted separately and must not be folded into this input.

A physical selection is evaluated inside the original joint composition support.
Crystallization heat and sensible capacity selections must lie within their
original property bounds. The original objects and exact selections remain in
the result. Choose exactly one source of the composition. Use `--physical-point`
for direct input, `--thermal-point` to reuse a selected foam composition, or
`--segment-point` for a [shared gas, loading and heat selection](#select-a-point-on-a-joint-melting-segment).

## Carry a foam reaction into recharge

If you already have a foam `--reaction-point`, the command can calculate the
escaped gas from that allocation and use the resulting article mass throughout
recharge. Supply only the crystallization heat, sensible specific capacity and
their selection source before `--foam`. The foam argument list must supply
either `--reaction-point` or `--point`.

```text
--thermal-point CRYSTALLIZATION_J_PER_G_CORE SENSIBLE_J_PER_G_K SOURCE
--foam
  --reaction-point WATER_DEMAND_EQ NONWATER_DEMAND_EQ SUPPLIED_NCO_EQ WATER_EXTENT_MOL RETAINED_CO2_FRACTION CORE_SHARE
  ...
```

For a synthetic example, insert these lines after loading `args` in the
first command above. Keep the remaining arguments unchanged.

```python
i = args.index("--retained-co2-fraction")
args[i + 1] = "0"  # Allow retention from 0 to 1 in this example.
i = args.index("--physical-point")
args[i:i + 3] = ["--thermal-point"]  # Keep the two thermal values and source.
i = args.index("--foam") + 1
args[i:i] = ["--reaction-point", "240/1201", "0.175", "0.335", "0.09", "0.5", "0.85"]
```

The selected water reaction generates 0.09 × 44.009 = 3.96081 g CO₂ and
retains half. Only the escaped 1.980405 g leaves the article. That loss
reduces the sensible heat capacity by 19.80405 J/K at the selected 10 J/(g K).
The retained core still supplies 1,275 J of crystallization heat. Inspect
`foam.point.reaction` for the stream balance and `selected_realization` for
the mass used by the thermal model.

Pass this JSON directly to the [foam contact example](../delivery/BD-554/README.md#from-a-foam-reaction-to-the-next-contact)
to compare a finite probe with a fixed hot face. Both start from the final bath temperature and
use the recovered melting inventory once. The recipe path needs no balance record.
The same reader can [search the recorded bath stages](../delivery/BD-554/README.md#which-tested-rest-is-long-enough)
or start at one earlier stage with `--after-stage adiabatic`. Retain the entire Rust report for either use.

For the same composition without an allocation, substitute
`--point 1.980405 0.85` for the entire `--reaction-point` group. This supplies
only a gas loss and core share. Both paths retain the full melting reference.
An independent `--dsc-point-j-g-core` is refused.

## Select a point on a joint melting segment

Use this path when a single coordinate relates escaped CO₂, capsule core
share and melting heat. Insert the following after loading the **original**
synthetic arguments above, before calling `subprocess.run`.

```python
i = args.index("--physical-point")
args[i:i + 3] = ["--segment-point", "1/2"]  # Keep cooling heat, specific capacity and source.
i = args.index("--retained-co2-fraction")
args[i + 1] = "0"  # Allow retention anywhere from zero to one.
i = args.index("--foam") + 1
args[i:i] = ["--joint-latent-segment", "0", "0.8", "190", "2", "0.9", "180",
             "8", 'SYNTHETIC paired "states"']
```

Each endpoint gives escaped grams, core mass share and J/g core on the melting
branch. The last two arguments set the enclosure subdivision count and source.
The coordinate `t` in `[0,1]` selects each input by linear interpolation. It
does not interpolate energy, assign probabilities or imply a reaction allocation.
Both endpoints must lie inside the original supports even when selecting only one.
Omit `--point`, `--reaction-point` and other thermal selections.

At `t = 1/2` the article loses 1 g of gas and retains 15 × 0.85 = 12.75 g of
core. The selected full melt is 12.75 × 185 = 2,358.75 J. Averaging the two
endpoint energies would give 2,355 J. Cooling still uses the **separate**
100 J/g crystallization selection, giving 1,275 J before kinetic limits.
The original 2,160–2,565 J range remains in `thermal_inventory.original_full_melting_capacity`.
The command reports the segment under `foam.latent_budget.joint_segment` and
the selection under `selected_realization.melting_segment`.

Use the emitted JSON in the [contact replay](../delivery/BD-554/README.md#from-a-foam-reaction-to-the-next-contact).
The two melting endpoints in that replay coincide for a selected heat. They do
not describe uncertainty across the segment. To compare other realizations,
repeat the entire cooling and heating calculation at each coordinate.

## Supply the complete coupled history

All class, temperature-law, growth, bath and numerical flags use the same grammar
as [`coupled_recharge`](COUPLED_RECHARGE.md), placed before `--foam`. In particular,
finite growth uses `--growth per-class` and a sourced `--class-growth` declaration
for every class. Missing slow classes or growth cards are never normalized away.

Two standalone flags are forbidden here:

- `--crystallization-energy-j`: the recipe derives this as selected conserved
  core mass × the selected crystallization DSC heat.
- `--heat-capacity-j-k`: the recipe derives this as selected final article mass ×
  the selected sensible specific capacity.

The derived inputs have `Derived` origin, retain their recipe calculation, and
must match the values used by the coupled population. Independently typed totals
cannot shadow the original inventory.

The current thermal solver supports sourced point radii, hazard coefficients,
reference temperatures, temperature scales, growth durations and bath controls.
Finite growth is linear over one constant duration valid throughout the body
domain. The initial population is fully remelted; the complete history stays
below the declared melting onset. Internal thermal gradients, later remelting,
leakage, damage, population changes and temperature-dependent growth require
other providers.

## Read the result

The `foam` record retains the original recipe, route, gas-loss support,
composition and melting DSC input. `selected_realization` contains exact selected
values and all four physical masses. `thermal_inventory` shows the derived
exotherm and sensible capacity alongside the original and selected latent
budgets. `melting_dsc`, `crystallization_dsc` and `binding` preserve both records
and their distinct applicability declarations.

`coupled` contains the original classes, temperature laws, growth sources,
numerical controls and chronological thermal traces. Each `stage_capacities`
entry maps the corresponding class fractions into the separate next-melt
inventory, in total J and J/g final article. Available capacity is

\[
Q_{\mathrm{melt}}\sum_p w^{\mathrm{melt}}_p X_p.
\]

Unrecharged capacity includes both never-nucleated material and the unfinished
part of already growing capsules. It uses each class's complete uncrystallized
fraction, not survival alone. The common melting DSC reference remains a shared
factor in the capacity-balance residual; two displayed interval projections
must not be treated as independent physical realizations.

Capacity intervals use the melting DSC range for direct and reaction points
and one selected heat for a segment point. Both include arithmetic rounding
conditional on the computed class fractions. Global numerical error and
physical uncertainty remain unquantified. The thermal solver reports
local step-doubling estimates and independent sensible/latent/boundary energy
residuals separately. There are no scientific operation grants.

## Recharge a counted sample of weighed articles

Use a single recipe, a weighing record with a retained capsule and melting
scan, and a common bath history. Keep the population, crystallization scan,
specific heat support and numerical options from the example above. Omit
`--physical-point` and replace the entire `--foam` tail with the following
arguments. Repeat the count and complete selection together for each label.

```text
--empirical SOURCE
  --count N --balance-point SCALE OFFSET_G ARTICLE_READING_G CORE_SHARE CRYSTALLIZATION_J_PER_G_CORE SENSIBLE_J_PER_G_K LABEL
    --feed-reading SLOT INDICATED_G ...
  ...
--weighed-article RECIPE.toml WEIGHING.toml [--check-command] [--check-co2]
```

Supply 1 to 64 distinct labels, each with a positive integer count up to
4,294,967,295 and exactly one reading for every dispensed slot. The same
scale and offset apply to the feed and finished article in each row. All
selections must satisfy the declared supports. The optional command check
asks whether the weighing support admits the programmed masses. It leaves
the selected histories unchanged.

For a record with PU accounting, `--check-co2` reports the minimum net loss beyond the
water reaction's stoichiometric ceiling in `composition.co2_check`. The coupled report
repeats the calculation at each observation's own weighing in `composition.selected_co2_check`.
Both ceilings use the declared upper moisture and NCO assays and allow all generated CO₂
to escape. Zero excess is inconclusive. A missing `[pu]` table refuses the check for the entire sample.

Each selected row also reports `if_limiting_reagent_exhausted`. At that row's calibrated masses
the calculation ranges over the declared assays and competing active-H demand. If generation is
at least G grams and net loss is L grams with no additions, at least max(0, G − L) grams must remain.
For CO₂-only loss, the retained fraction is 1 − L/g for positive generated masses g ≥ L.
The report returns `null` for this fraction if that set is empty. These conditional balances do
not alter the thermal history or provide a measured gas yield.

The [illustrative weighing](../examples/recipe_coupled_weighing.toml) is the
exact synthetic record used by the two-article control. Run it from the
repository root with the same class, scan and bath inputs as above.

```sh
python3 - <<'PY'
import json
import subprocess
from pathlib import Path

args = json.loads(Path("docs/examples/recipe_coupled_recharge_args.json").read_text())
recipe = args[args.index("--recipe") + 1]
args = args[:args.index("--foam")]
p = args.index("--physical-point")
del args[p:p + 6]
args[args.index("--controls") + 6] = "20000000"
args += ["--empirical", 'synthetic "count"']
slots = "polyol_a polyol_b water deoa surfactant catalysts pmdi mpcm".split()
for n, scale, capsule, heat, label in [("1", "1", "10", "10", "a"), ("3", "1.5", "11", "8", "b")]:
    args += ["--count", n, "--balance-point", scale, "0", "50", "0.85", "100", heat, label]
    for slot in slots:
        args += ["--feed-reading", slot, capsule if slot == "mpcm" else "10"]
args += ["--weighed-article", recipe, "docs/examples/recipe_coupled_weighing.toml", "--check-command", "--check-co2"]
subprocess.run([
    "timeout", "850", "cargo", "run", "-j", "1", "--locked", "--manifest-path", "annex/Cargo.toml",
    "-p", "fchem-rung-meso", "--example", "recipe_coupled_recharge", "--", *args,
], check=True)
PY
```

The first test compares the history and capacity to separate single-article
runs. The second applies both checks to the example record and compares the
stage means with the same sample without PU accounting. Here the isocyanate
limits CO₂ generation. The two net losses are 30 g and 46.5 g, while their
water-derived CO₂ ceilings are about 1.65 g and 2.47 g.

```sh
timeout 850 cargo test -j 1 --locked --manifest-path annex/Cargo.toml \
  -p fchem-rung-meso --test recipe_coupled_recharge_cli \
  counted_recharge:: -- --nocapture
```

The control gives the 50 g article one occurrence and the 75 g article
three. The exact mean capsule fractions are 115/864 of feed and 43/200 of
finished mass. For stage capacity `Q`, the mean specific capacity in J/g is
`(Q₁ / 50 + 3 × Q₂ / 75) / 4`. Pooling energy and mass would give the heavier
article extra weight.

`fchem.counted-article-coupled-recharge.v1` retains each labelled report in
`observations`. At each bath-stage end, `stage_means` gives the count-weighted
temperature, cumulative crystallization heat and available next-melt energy
in J and J/g. The intervals account for arithmetic and the retained melting
support conditional on the computed paths. They give no population coverage
or experimental validation. The result is Estimated and carries no grants.

The solver runs once per label in sorted order, sharing one `MAX_WORK`
allowance. A count changes the weight only. An invalid row or exhausted
allowance returns a typed refusal for the entire sample without partial means.

Feed the complete JSON report to the [next heating exposure](../delivery/BD-554/README.md#can-a-finite-probe-melt-the-recovered-inventory).
The reference follows each article from its final bath temperature through contact with a fixed hot
face or a cooling probe. It accepts the original observation counts and both melting endpoints.

## How long should the second bath last?

Run the [same counted example](../examples/counted-pad.args) from the repository root with
the staged CLI. Choose a fresh output path. The response includes both stages for both articles.

```sh
D=docs/delivery/BD-554
fchem --args docs/examples/counted-pad.args > coupled-counted.json
python3 -IB "$D/exposure.py" duty coupled-counted.json "$D/counted/reheat.json" 50 --flux-step 1
```

To compare a longer second bath, change both duration bounds in `--stage cooled 60 60` in a
local argument file to the same number of seconds and run both commands with fresh paths.
Keep the initial 60 s adiabatic stage. Each row below asks about a **separate 1,200 s use**
starting at the second endpoint. The source can reach 340 K. The controller offers integer
settings from 1 to 50 W/m².

| Second bath | Total rest | Sufficient through | First excluded | Work used across both articles |
|---:|---:|---:|---:|---:|
| 60 s | 120 s | 28 W/m² | 30 W/m² | 1,040,222 |
| 240 s | 300 s | 29 W/m² | 33 W/m² | 2,189,602 |
| 900 s | 960 s | 35 W/m² | 42 W/m² | 5,146,521 |
| 1,800 s | 1,860 s | 37 W/m² | 46 W/m² | 6,367,100 |

The settings between those columns are unresolved. For a 35 W/m² demand, the 240 s bath
is too short and 900 s is the first **listed** bath that suffices in the model. This comparison
cannot locate the shortest adequate rest between samples. The
[melting scan targets](../delivery/BD-554/README.md#would-measuring-melting-heat-more-precisely-settle-the-duty)
explain why a more precise melting heat alone may leave a load unresolved.

All four histories fit the same 20,000,000 work allowance. For linear growth at a fixed class
duration, a group of births still growing throughout a step releases a fraction proportional to
its total mass and elapsed growth time. The solver retains the first time moment too, so it can
account for the remaining growth without subtracting nearly equal inventories. It keeps the
underlying intervals for any step crossing a maturation time. Group formation, visits and opening
at the maturation front count toward work. The original interval count still limits storage.
These work counts refer to this implementation and the synthetic inputs above.

## How much flux can the pad take on the next use?

The [next-use calculation](../delivery/BD-554/README.md#which-listed-rest-covers-the-next-use)
takes a prescribed or finite bath report, directly or in the staged CLI envelope. It checks every selected
article and rest, then tests a common inward heat flux against a source-temperature ceiling.
The counted example and its [heating model](../delivery/BD-554/counted/reheat.json) give a
different decision at 28 W/m² after 60 and 120 seconds. The 50 g pad rules out the earlier rest.
Both articles meet the conditional bound after the second stage.

```sh
D=docs/delivery/BD-554
python3 -IB "$D/exposure.py" duty coupled-counted.json "$D/counted/reheat.json" 28 --flux-step 1
```

Start a separate heating experiment from each endpoint. No heating trajectory feeds back into the
next bath. The [overnight example](../../annex/fchem-cli/examples/cases/pad-overnight.args) also works
with its own [next use](../delivery/BD-554/counted/overnight-use.json) and no weighing record.

## Library path and verification

`pcm_coupled_inventory::PcmRecipeThermalInventory::from_budgets` retains the
original inputs and validates the selected inventory. Its derived energy and
capacity inputs can prepare a `CoupledPopulation`; `couple` refuses unrelated
or stale totals. `BoundCoupledPcmRecharge::coupled_recharge` returns the complete
thermal result and a capacity record for every bath-stage end.

Focused tests cover independent mass arithmetic; separate exotherm and melting
weights; the no-feedback analytical limit; batch scaling; wrong recipe/capsule
and scan identities; out-of-support selections; incomplete allocations; and
shadow-input refusal. The authored finite-growth command checks unrecharged
capacity independently, including material still growing, retains flag-like and
escaped sources, and runs the actual recipe file. Existing instantaneous,
finite-growth and prescribed-history checks remain separate. No admission bead
or full G-RUNG-61 qualification is claimed by these tests.
