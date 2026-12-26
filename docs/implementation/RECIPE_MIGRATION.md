# User-recipe network and migration

The staged `recipe_network_migration` command connects a user-supplied `fchem.recipe.v1` file to physical PU
binding, ideal step-growth network statistics, a sourced mobile inventory and species-resolved release into a
perfect sink. It retains the original recipe, ingredient cards, formulation/candidate identities, process route
and physical batch. The same path accepts a recipe on stdin.
`fchem migrate recipe` takes the same arguments, but reads the recipe from a file only.

Every transport assignment and physical premise is explicit. Results remain **Estimated and unadmitted**.

## Run the complete synthetic coating control

From the repository root:

```bash
python3 - <<'PY'
import json
import subprocess

with open("docs/examples/recipe_network_migration_args.json", encoding="utf-8") as source:
    arguments = json.load(source)
subprocess.run([
    "cargo", "run", "--locked", "--manifest-path", "annex/Cargo.toml",
    "-p", "fchem-rung-meso", "--example", "recipe_network_migration", "--",
    *arguments,
], check=True)
PY
```

The [argument list](../examples/recipe_network_migration_args.json) is a replayable CLI invocation, not a second
recipe schema. It uses the existing illustrative two-component PU coating recipe, explicit supported equivalent
selections, conversion support [0.95, 1], synthetic precursor diffusivities and a 1000 s finite-slab query at 300 K.
Its 1 mm film has one perfect absorbing face and one sealed face; all charged mass is assumed retained.

This control assigns 20–40 g of the 40 g solvent charge to a mobile bin. Its 0–20 g immobile remainder is explicitly
declared and coupled to that mobile mass. The 0.05 g catalyst charge is explicitly retained and immobile. These
are illustrative premises, not measurements or a qualified account of a processed coating. Under these inputs,
the reported total transfer is approximately 0.714–1.432 g; the unresolved inventory remains a range.

Get the complete bounded argument grammar with:

```bash
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-meso \
  --example recipe_network_migration -- --help
```

## Supply a different recipe and transport model

Network and transport declarations precede `--bound-pu`. The final section starts with `--recipe FILE` and uses
the existing physical recipe-binding grammar. Replace `FILE` with `-` to read one bounded UTF-8 recipe document
from stdin. Ratio recipes require `--batch-g`; gram recipes already carry their physical scale.

| Input | Meaning |
|---|---|
| `--conversion LOW HIGH KIND SOURCE` | Independent sourced conversion support; recorded process commands do not determine achieved conversion |
| `--scission LOW HIGH KIND SOURCE` with `--scission-model uniform-independent-ab` | Optional declared fraction of initially formed A–B bonds deleted before transport; preserves original conversion and precursor mass |
| `--functionality` and `--functionality-mixture` | Existing network population declarations for the recipe slots |
| `--select-equivalents SLOT COUNT` | Explicit supported realization when an ingredient's PU equivalent count is uncertain; original card support stays attached |
| `--select-nominals` | Replaces all `--select-equivalents` flags. Evaluate the [labelled assays](../../annex/fchem-rung-network/CONTRACT.md#binding-the-pu-recipe) at the physical batch size. Missing ranged-assay labels refuse. Moisture and transport declarations remain separate. |
| `--residual-water SLOT GRAMS` | Explicit attribution of residual water already inside an ingredient; an uncertain moisture support requires an explicit selection, including a selected zero |
| `--water-network` | Existing explicit disposition of participating water in the network |
| `--film-basis retained-batch SOURCE` | Premise that the entire original physical batch remains in the film. This or `dried-batch` is required |
| `--film-basis dried-batch SOURCE` with `--evaporated SLOT SOURCE` | Premise that the named ingredients have left completely before the film is calculated, such as a solvent. Repeat `--evaporated` for each. Only for ingredients outside the network |
| `--inventory-source SOURCE` | Provenance of the combined mobile-inventory declaration |
| `--network-bin SLOT FUNCTIONALITY BIN D_LOW D_HIGH KIND D_SOURCE` | Sourced transport assignment for each generated slot/functionality population, including a population with zero sol |
| `--water-bin BIN D_LOW D_HIGH KIND D_SOURCE` | Separate transport assignment when participating water generates a network population |
| `--excluded-bin SLOT BIN MASS_LOW_G MASS_HIGH_G D_LOW D_HIGH KIND D_SOURCE` | Mobile mass support for one network-excluded physical slot, limited by its retained recipe mass |
| `--immobile-remainder SLOT SOURCE` | Required source for any potentially positive retained remainder outside that slot's mobile bin |
| `--diffusion-semantics fick-mutual polymer mass-per-current-volume` | Typed diffusion observable, reference frame and concentration basis |
| `--bin-support BIN T_LOW T_HIGH C_LOW C_HIGH STATE SOURCE` | Applicable temperature, concentration and material-state domain for every bin |
| `--bin-assumption BIN FRAGMENT_ASSUMPTION NONREACTING_SOURCE` | Explicit precursor-fragment approximation and nonreacting premise for every bin |
| `--model early-time` | Requires `--max-fourier-number`; queries beyond that declared support refuse |
| `--model finite-slab` | Conserved release through depletion; rejects an accompanying early-time Fourier cutoff |
| `--area-m2`, `--thickness-m`, `--temperature-k`, `--time-s`, `--state`, `--face` | Physical geometry and query; no fixture geometry is injected |
| `--fixed-domain INITIAL_J J_LOW J_HIGH MAX_RELATIVE_STRAIN SOURCE` | Declared kinematic support for the fixed-domain approximation |
| `--experiment-source SOURCE` | Source for the sink geometry and experiment assumptions |
| `--point` | Optional operation that refuses an underidentified inventory |

All numeric arguments are exact rationals. Diffusivity uses m²/s, concentration uses kg/m³, excluded-slot masses
use grams, time uses seconds and temperature uses kelvin. `KIND` is `specification`, `measurement` or
`illustrative`; the supplied source text is retained but its document is not independently authenticated.
The model defaults to `early-time` if omitted, still requiring an explicit Fourier cutoff.

The final recipe-binding section requires an explicit residual-moisture declaration, separate from commanded
water slots. For a ranged residual-moisture support, select and attribute the network realization with
`--residual-water SLOT GRAMS`; omitting it must not silently select a dry endpoint. An exact zero support needs
no residual-water attribution. `--exclude SLOT REASON` declares PU chemical inactivity. The corresponding transport disposition
must also be supplied; chemical inactivity cannot silently make an ingredient immobile. Unknown, duplicate,
missing or extra population/bin assignments refuse.

## Follow declared network damage into migration

The same recipe can now be evaluated after sourced random bond scission. Add both declarations before
`--bound-pu`; for example, insert this argument list into the synthetic control above:

```python
position = arguments.index("--bound-pu")
arguments[position:position] = [
    "--scission", "0.1", "0.2", "illustrative",
    "Synthetic fraction of initially formed A-B bonds cleaved before transport",
    "--scission-model", "uniform-independent-ab",
]
```

The declared fraction applies uniformly and independently to the initially formed A–B bonds. Original chemical
conversion remains in the recipe/network binding; surviving occupied-bond probabilities are reported separately.
The resulting precursor-resolved sol shares, including their shared total, feed the existing mobile-inventory and
transport calculations. All precursor mass remains in the physical batch. Zero scission reproduces the original
inventory; complete scission makes the participating precursor inventory soluble in this ideal topology model.

`network.scission` retains the source, original conversion, fraction cleaved, occupied-bond supports and reverse-gel
threshold. Conversion and damage ranges form a declared Cartesian support, without asserting statistical
independence. The inventory remains an outer relaxation of the resulting correlations. Every fragment-bin,
diffusivity and nonreacting premise must apply to this post-scission state.

This is a sensitivity to a supplied damage state. No exposure-time law, selective hydrolysis, reaction products,
mass loss, new bonds or molecular fragment-size distribution is inferred. Transport begins after the declared
damage; the network does not continue degrading during the sink calculation. Supplying only one scission flag,
an unsupported model, an unsourced/commanded fraction or a fraction outside [0,1] refuses.

## Read the result and preserve the mass basis

A successful run emits one `fchem.recipe-network-migration.v1` JSON record and exits 0. Help also exits 0; a typed
refusal exits 2. The main fields are:

| Field | Retained information |
|---|---|
| `bound_pu` | Original recipe report, ingredient cards, exact physical binding and PU balance |
| `physical_binding` | Batch and film mass, what has evaporated, participating precursor mass, excluded-slot mass accounting and process route |
| `network` | Original network binding, conversion support, gel/sol statistics, population-to-bin maps and numerical diagnostics |
| `mobile_inventory` | Typed diffusion cards, per-bin mass supports, shared chemical-sol total, full-film sol fraction and underidentification status |
| `transport` | Selected model and assumptions, per-bin and total transfer, remaining mobile mass, accumulation per area and assay recommendation |
| `film_density` | Film mass divided by area × thickness, in kg/m³. Arithmetic on the inputs, to compare with a datasheet, not a predicted density |

The **participating precursor mass** scales the network sol shares. The **whole physical batch**, without what has
evaporated, supplies the film reference mass. These are different bases whenever solvent, catalyst or another slot lies outside the
network. The command preserves both, enforces each excluded slot's mass cap and reports its coupled relationship
`retained mass = mobile mass + immobile remainder`. Independent marginal interval endpoints must not be combined
as though they were independent physical states.

The network-to-inventory box and shared sol total are an explicit outer relaxation of conversion correlations.
No midpoint is selected. Original property ranges remain visible, but the selected equivalent-count realization
does not propagate their complete joint uncertainty. An unresolved mobile split produces accumulation bounds and
an assay recommendation; `--point` refuses that inventory.

## Supported physical scope

The film is the entire charged batch, or that batch without the ingredients that are declared to have evaporated
completely. This workflow does not calculate how fast or how far a solvent evaporates, and it does not derive CO2 loss,
drying, external ingress or aliquot scaling. A smaller physical batch must be supplied through the
original recipe binding; changing only the film denominator is not available.

Both transport models assume initially uniform nonreacting species, constant supported mutual diffusivities,
one absorbing face, an opposite sealed face and the declared fixed-domain approximation. Diffusion support must
cover the relevant concentration range through depletion. Precursor attribution is a transport approximation,
not an identified molecular fragment distribution. No partition coefficients, moving-domain evolution,
empirical model admission, product prediction or tack verdict are supplied by this command.

See the [network-to-inventory contract](../../annex/fchem-rung-meso/CONTRACT.md#recipe-bound-network-to-mobile-inventory)
for shared constraints and the [mobile-species migration description](SR0.md#mobile-species-migration) for the
underlying transport models. The separate finite-film solver supports selected profile/receiver scenarios; this
recipe command uses the two bounded perfect-sink models described above.
