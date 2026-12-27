# Staged Milestone Annex (`annex/`)

`annex/` is excluded from the root Cargo workspace (`Cargo.toml` `exclude = [..., "annex"]`) while M0 closes and M1/M2 remain gated under `registries/schedule.toml`.

Contains staged crates ahead of their scheduled milestone opening:
- `fchem-rung-network/`: M1 (`G-WEDGE-00` opens M1; minimal closed-form step-growth network statistics, gel point, Miller–Macosko recursion, scission, DiBenedetto Tg, plateau shear, `j0_network`).
- `fchem-rung-meso/`: M2 (`G-WEDGE-01` opens M2; two-phase conductivity bounds, thermal contact effusivity diagnostics, cellular scaling, foam thermal diagnostics, isothermal & multi-stage capsule PCM recharge).
- `fchem-durability/`: M2 (declared-extent reactive migrant inventories, bound network groups, ten transition kinds, exact water/reaction/transfer accounting and persistent damage records; BD-354 remains partial).
- `fchem-cli/`: the staged `fchem` binary (FW-51.08). One command for the working examples in these crates and in the
  core crates.

Note: M0 accretive capabilities from `origin/main` (`fchem-formula` exact rational reaction solver & isotope conservation; `fchem-molgraph` `Molecule::formula` projection; `fchem-formulation` foam/PCM/bound-PU kernels) live directly inside the active M0 crates under `crates/`.

## Try it

Run these commands from the repository root. The first builds the program, which took 11 minutes on two cores of a build
worker. The second makes the release binary available to the current shell.

```bash
cargo build --release --locked --manifest-path annex/Cargo.toml -p fchem-cli
export PATH="${CARGO_TARGET_DIR:-$PWD/annex/target}/release:$PATH"
```

### First session

```bash
fchem --help
fchem formula balance C3H8 O2 --to CO2 H2O
fchem formulate recipe crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml
fchem formulate weighed crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml \
  docs/examples/recipe_foam_balance.toml --check-co2 --balance-point 1 0 foam \
  --feed-reading polyol_a 70 --feed-reading polyol_b 30 --feed-reading water 1.8 \
  --feed-reading deoa 0.5 --feed-reading surfactant 1 --feed-reading catalysts 0.3 \
  --feed-reading mpcm 15 --feed-reading pmdi 46.4 --article-reading 163
fchem network --illustrative
fchem explain FCHEM-DUR-SERVICE-LIFE
```

The balance gives `C3H8 + 5 O2 → 3 CO2 + 4 H2O`. The coating recipe targets index 105. For that it doses
41.53 g of isocyanate, and the table starts with the grams of every ingredient. The next command
switches to an illustrative foam. Its feed totals 165 g. At a final reading of 163 g the loss is 2 g.

Suppose the limiting reagent is consumed and no material enters after dispensing. Across the assay ranges the
model gives 3.387–4.397 g of generated CO₂. At the low end the other reactants consume isocyanate first.
At the high end water does. At least 1.387 g would have to stay in the foam.
If only CO₂ escaped, 40.96–54.52% would have stayed.
The readings alone cannot tell which gas escaped or how far the reaction went.

The network model reports `Estimated`. The last command explains why the coating screen cannot predict
service life. The [six-step transcript](fchem-cli/tests/first_session.jsonl) lists the expected fields.

### Does a saved answer still hold?

```bash
fchem replay annex/fchem-cli/examples/results/propane-combustion.json
```

Save any answer with `--out-receipt FILE`. `fchem replay FILE` runs its command again and compares the two answers. It says
which values changed. It refuses if an input file is not the one that the answer was computed from.

### Put a long command into a file

```bash
fchem --args annex/fchem-cli/examples/cases/foam-heat.args
```

Some questions need many values. `--args FILE` takes a command, or a part of one, from a text file. The five files in
[`fchem-cli/examples/cases/`](fchem-cli/examples/cases/) hold long commands from the sections below and explain their options. Copy
one, change what you know and run it.

Write the words as you would type them. The command may go over many lines, with or without a backslash at the end. `#` starts a
comment. Text with spaces stands between quotes on one line. Paths in the file start at the folder in which you run `fchem`.
`fchem` reads the file, not a shell, so it takes `~`, `$HOME` and a backslash inside a word as they are.
A saved answer holds the full command, so `fchem replay` does not need the file.

For a coating of your own, `fchem` writes the file from your recipe:

    fchem draft migrate recipe my-recipe.toml > my-coating.args
    fchem --args my-coating.args

The draft names the ingredients. It fills in what follows from the recipe, such as what evaporates, what is a solid and how
many grams of an additive there are. A `?` stands for a number that only you know, and a comment above it says what is meant.
The second command lists the lines with a `?` until none is left. If the recipe has a fault, the file holds a refusal instead of
a command, and the second command shows it. What the draft chose has the source `assumed` or a comment. Check those lines,
because the answer rests on them. The draft needs `--batch-g` if the recipe gives parts instead of grams.

`fchem draft migrate recipe-history` does the same for a coating in use. For a foam there are two drafts: `fchem draft meso foam`
asks how much heat it can hold, and `fchem draft meso foam-coupled-recharge` how much of its cooling is back after a night.

### How much NCO or OH does a pure compound have?

```bash
fchem structure inspect 'O=C=NCCCCCCN=C=O'
fchem structure inspect 'OCC(O)CO'
fchem structure inspect 'OCCNCCO'
fchem structure inspect 'CC(C)(c1ccc(OCC2CO2)cc1)c1ccc(OCC2CO2)cc1' --count 'C1OC1'
```

Hexamethylene diisocyanate has two isocyanate groups and 49.96% NCO. Glycerol has three hydroxyl groups and an OH number of
1828 mg KOH/g. These are the numbers that a recipe file takes as `nco_pct` and `oh_number`. The amine group of
diethanolamine also reacts with isocyanate, so it gets an `eq_weight` for all three groups, 35.05 g/eq. For a commercial lot
use its certificate. The last command counts a group of your own, here the two epoxide rings of an epoxy resin at 170 g each.

### Write your own recipe

```bash
fchem formulate recipe annex/fchem-cli/examples/inputs/slabstock/recipe.toml
```

This is a flexible slabstock foam with invented datasheets: 100 g of polyol, 0.5 g of diethanolamine and 3.5 g of water at
index 105. It takes 45.91 g of TDI. Within both datasheets the index can lie between 104.2 and 105.8. Copy the file, change
one line at a time and run the command again. If something is missing or unknown, the answer says what.

The lines at the top stay as they are, except two. `values` is `"specification"` once the ranges come from real
datasheets. `target_index` says what the index counts: `count_water`, `count_amines` and `count_acids`. Then every
ingredient has a line in `slot`:

| Field | What it says |
|---|---|
| `name` | Your name for it. `compare` and `formulate weighed` use it too. |
| `role` | `polyol`, `isocyanate`, `extender`, `crosslinker`, `catalyst`, `plasticizer`, `water`, `surfactant`, `solvent`, `pcm_capsule`, `filler` or `matrix` |
| `package` | The side of the mixing head, such as `"A"` or `"B"`. Optional. |
| `amount` | Grams, in quotes, such as `"3.5"`. `"from_index"` for the isocyanate that `fchem` is to dose. |
| `smiles` | A pure compound. Water needs none. |
| `grade` | A commercial product. It also needs `spec`, `spec_revision` and `tier`. |
| `spec` | `blake3:` and the digest of the datasheet file. `b3sum FILE` prints it. So everyone can see which datasheet the numbers are from. |
| `spec_revision` | The revision or date on the datasheet |
| `tier` | Whether the datasheet may be passed on: `T-OPEN`, `T-SHAREALIKE`, `T-FACTS` for single facts with their source, or `T-QUARANTINE` for not at all |
| `supplier` | Who sells the grade. Optional, but the core of a capsule needs it if you want to give a scan of the core: both have to name the same supplier. |
| `oh_number` | `[lowest, highest]` in mg KOH/g |
| `acid_number` | `[lowest, highest]` in mg KOH/g |
| `nco_pct` | `[lowest, highest]` in mass percent |
| `eq_weight` | Grams per equivalent, for what an OH number does not cover. `fchem structure inspect` gives it for a pure compound. |
| `nominal` | The value to dose with. It is never taken as the middle of the range. With two ranges in one line, name each: `oh_number_nominal` and `acid_number_nominal`. |
| `volatile` | `true` for what leaves the article as it dries or cures, `false` for what stays. Without this field only a `solvent` leaves. |
| `density` | `[lowest, highest]` in g/cm³, together with `density_temperature_k`, the temperature in K at which it was measured. Optional. |
| `subassembly` | For capsules, in the place of `smiles` or `grade`: the name of the table that describes them, as below |

`entry_basis = { pphp = ["polyol"] }` takes amounts per hundred parts of polyol. The
[second example](../crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml) does that, and holds capsules
of a phase-change material. The same file goes into `fchem compare index`, `gel`, `sol` and `latent`.

Capsules and the process come after the ingredients:

```toml
[subassembly.capsules]
core = { smiles = "CCCCCCCCCCCCCCCCCC" }
shell = { grade = "MADE-UP-SHELL", spec = "blake3:08a3f6f8fb3b5207a84b87bbeeb0ff571cb05a408f876051e1db6596f55e134d", spec_revision = "made-up", tier = "T-OPEN" }
core_mass_fraction = [0.80, 0.90]
core_mass_fraction_nominal = 0.85

[route]
ops = ["premix polyol+water", "add tdi", "free-rise", "cure 24 h 296 K"]
```

`core` and `shell` are each a `smiles` or a `grade` with its datasheet, and `core_mass_fraction` is the share of the core in the
mass of a capsule. The capsules also need a line in `slot`, with `role = "pcm_capsule"` and `subassembly = "capsules"`. Only the
commands that calculate a foam need `[route]`. Each step begins with one of these words:

| Step | What follows the word |
|---|---|
| `mix`, `premix`, `disperse`, `add`, `blend` | What goes in, as one word, or nothing. It is a note for people: `fchem` does not compare it with the ingredients. |
| `apply` | The thickness in µm and `wet` or `dry`: `apply 60 µm wet` |
| `cure`, `flash`, `condition`, `post-cure`, `postcure` | A time in `s`, `min`, `h` or `d`, a temperature in K and, if you know it, the relative humidity: `cure 24 h 296 K 0.5 RH` |
| `free-rise`, `foam`, `mould-rise`, `cut`, `crush` | Nothing |

### How many grams of each ingredient does a batch need?

```bash
fchem formulate recipe crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml --batch-g 500
```

Foam recipes are written in parts per hundred parts of polyol. `--batch-g` gives the grams for a batch of this size, with the
isocyanate dose that the target index asks for. This made-up foam needs 212.99 g of the first polyol, 5.48 g of water and
139.14 g of isocyanate. For a recipe with a part A and a part B, the answer also has the grams of each part.

Write the same batch size as `programmed_total_g` into the weighing record, and `fchem formulate weighed` checks your readings
against these grams. A recipe that is in grams already stands for one batch, and that check takes only its own size.

### Check what you weighed

```bash
fchem formulate weighed annex/fchem-cli/examples/inputs/slabstock/recipe.toml \
  annex/fchem-cli/examples/inputs/slabstock/weighed.toml --check-command
```

The recipe above aims for index 105. This invented batch got 45.5 to 45.6 g of TDI, not 45.91 g, and a little more water. With
the error of the balance and both datasheets, its index is between 102.2 and 105.1 (`pu.achieved_index`).
`command_match` says `incompatible`: no error of the balance that the file allows turns these readings into the recipe.

For your own batch copy `weighed.toml`, write in your readings and leave out `formulation_id` and `programmed_total_g`. The
answer then gives you both lines, which go above the first `[table]`. They tie the record to the ingredients and amounts
of the recipe as it is now, but not to the ranges from the datasheets. So add them on the day you weigh, and keep a copy
of the recipe file with the record.

### Can any recipe meet these limits?

```bash
fchem formulate limits annex/fchem-cli/examples/inputs/foam-limits.toml
fchem formulate limits annex/fchem-cli/examples/inputs/foam-limits.toml --lowest cost_per_g
```

The example lists four synthetic ingredients (`polyol`, `water`, `pmdi`, `mpcm`), what each gram brings
(`oh_eq_per_g`, `nco_eq_per_g`, `cost_per_g`, `latent_j_per_g`), and five limits: mass shares (`share`), per-gram
averages (`average`), and the isocyanate index (`ratio` with `scale = "100"`). Pass `-` to read from standard input.

Recipes exist: `mpcm` must lie between 15% and 25% of the mass (the 30 J/g latent floor raises its 10% share floor),
`cost_per_g` spans 4.60208 to 5.5 (`48667/10575` to `11/2` in JSON), and `--lowest cost_per_g` gives the cheapest
exact recipe inside every limit. Tighten `cost_cap` to `max = "4"` and the command certifies impossibility via Farkas
duality, naming the conflicting limits, how far each must move, and whether moving one limit alone is enough. Every
printed recipe and every impossibility certificate passes the independent `fchem-admit` verifier before output.
With more ingredients or longer numbers the exact fractions can outgrow 128 bits. The ranges are then rounded outwards,
and the certificate says `rounded_bounds`.

This is exact linear arithmetic over the declared limits only, and says nothing about whether such a foam or coating
mixes, cures, stays stable, or performs in service.

### Where can a repeat unit join the next one?

```bash
fchem polymer inspect psmiles '*CCO*'
fchem polymer inspect bigsmiles '{[][<]CCO[>];[<]C,[>]O[]}'
```

Both show `[<]CCO[>]`. The site on carbon can join a `[>]` site and the site on oxygen can join a `[<]` site. The
second example also lists two possible end groups. The `[]` at each end of the braces means there is no bond to an
outside fragment. Keep the quotes, especially for non-directional sites such as `[$]`.

In JSON, `fragments` gives each typed graph, its attachment sites and the atom bonded to each site. Use the
`typed_key` to compare fragments across drawings. Equal repeat units tell you neither how long the chains are
nor how the units are arranged. To ask how much of the material is in short chains, supply a distribution.

### How many chains are below a cutoff, and how much do they weigh?

```bash
fchem polymer mwd annex/fchem-cli/examples/inputs/oligomer.gpc --below-g-mol 200
```

The example has equal numbers of chains at 100 and 200 g/mol. Strictly below 200 g/mol there are half the
chains and a third of the mass. The slice at the cutoff stays out. Change the first line to `weight` and the
same two amounts now mean equal masses. Then two thirds of the chains carry half the mass below 200 g/mol.

Use a file or `-` for standard input. Start with `number` or `weight` and the slice unit, for example
`weight kDa`. The units are `g/mol`, `kDa` and `kg/mol`. A basis alone means g/mol. Name the calibration
standard on line 2, even if you have a numeric lot ID. A row of numbers there could be a lost first slice.
Give one mass and relative amount per line, separated by a space or tab. Use increasing masses of at least
10 g/mol after conversion and nonnegative amounts, at least one positive. Write ordinary decimals with a
point and up to 12 fractional digits. Export masses directly, without taking a logarithm. The limit is 256 KiB.

**Check the unit before reading a low-mass fraction.** In this invented trace, the first slice is 10 kDa.

```bash
fchem polymer mwd annex/fchem-cli/examples/inputs/standard-kda.gpc --below-g-mol 1000
```

No chain falls below 1000 g/mol. Remove `kDa` from the header and the same numbers mean 10 to 200 g/mol.
Every chain now falls below the cutoff. Both averages shrink by a factor of 1000 but the dispersity stays
at 5621/2880. An unmarked file cannot tell you which unit the instrument used. Check the export settings.
Cutoffs and reported molar masses always use g/mol, even when the two files use different slice units.

Without options the command gives the number average `mn`, weight average `mw` and dispersity `mw / mn`.
To check whether the ranking depends on your cutoff, add `--against second.gpc`. Both files must name
the same calibration standard. Their amount bases may differ. Use `-` for either one.

Try `weight`, `polystyrene`, `100 2` and `1000 10` on separate lines in the second file. Against the example,
the second trace has **more chains** below 200 g/mol (2/3 versus 1/2) but **less mass** (1/6 versus 1/3).
The first trace leads on both measures at 1000 g/mol. The number ranking therefore crosses.

`comparison.number` and `comparison.mass` give the order across all strict cutoffs. Each reported lead
gives the largest excess, both fractions and the earliest positive slice mass that witnesses that excess
as a cutoff. A slice at the cutoff is excluded. Zero amounts have no effect. Two traces can even agree
on both averages and cross twice. For instance, number amounts 1 and 3 at 100 and 300 g/mol have the
same averages as amounts 3 and 1 at 200 and 400 g/mol (250 and 280 g/mol).

The JSON gives exact fractions for the supplied slices. Matching labels do not verify a shared calibration.
These results cannot tell how much of a coating will migrate, dissolve or transfer to a finger.

### Can the long chains separate even when the averages agree?

Both invented traces below have the same number average (250 g/mol) and weight average (280 g/mol).
The first has one short chain at 100 g/mol for every three at 300 g/mol. The second has three at
200 g/mol for each one at 400 g/mol. Give each trace the same solvent at 1% polymer by volume.

```bash
fchem polymer solution annex/fchem-cli/examples/inputs/two-chains.gpc \
  --segment-g-mol 100 --solvent-segments 1 --polymer-volume 0.01 --chi 2.1 --source 'invented solution'
fchem polymer solution annex/fchem-cli/examples/inputs/longer-tail.gpc \
  --segment-g-mol 100 --solvent-segments 1 --polymer-volume 0.01 --chi 2.1 --source 'invented solution'
```

The first feed stays mixed in this model. The second splits. Holding the chain proportions fixed would
miss this difference. Even the curvature at the feed is positive in both cases. The second feed can lower
its energy by putting more of the 400 g/mol chains into a polymer-rich region.

Locate the change for the second feed by giving a range and an absolute width.

```bash
fchem polymer solution annex/fchem-cli/examples/inputs/longer-tail.gpc \
  --segment-g-mol 100 --solvent-segments 1 --polymer-volume 0.01 \
  --chi 2..2.25 --locate-limit 0.001 --source 'invented solution'
```

The second feed is stable through χ = 2.0380859375 and splits from χ = 2.0390625.
The same calculation for the first file gives 2.197265625 and 2.1982421875.
At 80% polymer by volume the ordering reverses. The linked guide gives both comparisons.

The trial shows one way to lower the energy. To find the equilibrium amounts in the model,
repeat the first two commands with `--phases`. In the second feed the polymer-rich phase occupies
about 0.111% of the volume and carries about 22.57% of the 400 g/mol chains. For the material balance,
see [Where the chains go](../docs/implementation/CHAIN_FRACTIONATION.md). Check real phase volumes and
chain distributions after equilibration. The assumptions and a stability calculation by hand are in
[Chain lengths in a solvent](../docs/implementation/POLYMER_SOLUTION.md).

### Can one diffusivity explain a film’s weight gain?

This synthetic film gains about 4 mg after a step from 0% to 75% relative humidity. First check how fast
its mass is still changing. Then ask whether one diffusivity fits **all** the readings at once.

```bash
fchem polymer uptake annex/fchem-cli/examples/inputs/humidity-step.mass
fchem polymer uptake annex/fchem-cli/examples/inputs/humidity-step.mass --fit
```

Both late intervals pass the chosen rate limit. The fit also needs a separate equilibrium mass range.
For this fixed 100 µm film with one exposed face it gives about 10⁻¹² m²/s. A film of the same thickness
exposed on both sides would require a quarter of that value for the same readings. See
[Water uptake after a humidity step](../docs/implementation/FILM_UPTAKE.md) for the file format,
assumptions and a pair of readings that can fit individually but fail together.

### What can two neighbouring molecules tell us?

Estimate the melting point of a straight-chain acid with 14 carbons, counting the acid carbon. The
temperatures for the 12- and 16-carbon acids below are illustrative. For real inputs, use comparable
solid forms at ambient pressure and give each melting point in kelvin.

```bash
fchem screen melting acid:14 --reference acid:12=317 --reference acid:16=336
```

The estimate is **327.53 K**. Moving each input by up to 0.50 K gives 327.02 to 328.03 K, rounded to
hundredths. That range describes sensitivity to the two inputs. The rule itself can miss by more. In an
[earlier comparison](../docs/delivery/FW-73/NEIGHBOUR.md) of 20 acids and alcohols with even carbon counts,
18 estimates were within 3 K and the largest error was 5.03 K. The comparison included this acid.
Neither number bounds the error for a new sample.

### Does the gas pressure start above or below the ideal value?

The first correction to ideal gas pressure depends on the second virial coefficient, B₂. Try two
structures with computed dimer energies.

```bash
fchem screen virial 'N#N' --kelvin 400
fchem screen virial '[H][H]' --kelvin 30
```

At 400 K the nitrogen example gives **−2.30 cm³/mol**. Changing the electronic basis gives **+3.94**.
The sign is sensitive to the calculation. Hydrogen at 30 K gives **−55.22 cm³/mol** and stays negative
across the MP2 controls. The Boyle temperature is the zero of B₂ in the model.

Both are estimates for rigid pairs. The original fluid forecasts missed their joint target.
[Pair energies and the separate liquid–vapor study](../docs/implementation/PAIR_VIRIAL.md)
explains the controls and shows where the predicted number of phases changes.

### Which crystal melts last?

```bash
fchem screen fusion annex/fchem-cli/examples/inputs/two-solids.json --origin synthetic --source 'invented phases'
```

The [invented phase functions](fchem-cli/examples/inputs/two-solids.json) give **312.5 K** for the last
crystal, beta, and **7,500 J/mol** for its fusion. Alpha would melt at 300 K in isolation, but beta
becomes more stable first. The molecules' graph identifies the substance. The file supplies all the
energies, so this example says nothing about the real melting point of hexanoic acid.

[Compare phase functions](../docs/implementation/FUSION.md) shows what changes if two crystals can
persist to the last melt and how to use a thermodynamic integration path.

### Which mixture has the lowest last-melt temperature?

```bash
fchem screen liquidus annex/fchem-cli/examples/inputs/four-solids.json --origin synthetic --source 'invented mixture'
```

The four invented phase curves are identical. Each pure component melts at 300 K. Split 100 equal
**mole** portions into 25 of each component and the last crystals disappear near 232.891 K in the
ideal model. At the 235 K target no ingredient may exceed 26 portions. Requiring 30 of one
ingredient therefore rules out that target. Each row shows how to check another allocation.

[Design a mixture](../docs/implementation/LIQUIDUS.md) explains how uncertain energies can leave
the target undecided. This example assumes an ideal liquid and separate pure crystals. Neither
the invented curves nor this mixing assumption describes a tested formulation.

### How much is still crystalline?

```bash
fchem screen liquidus annex/fchem-cli/examples/inputs/partial-melt.json --origin synthetic --source 'invented mixture' --fractions
```

Limit the first ingredient to ten portions. The best recipe is now 10 + 30 + 30 + 30.
At 235 K no allowed recipe can melt completely. The chosen one is **48.29% liquid by mole**
in the ideal model. All ten portions of the first ingredient dissolve. About 17.24 portions of
each other ingredient remain crystalline. [Check the balance](../docs/implementation/PHASE_FRACTIONS.md)
and see when the temperature leaves the amount undecided.

### When would the first drop appear?

```bash
fchem screen liquidus annex/fchem-cli/examples/inputs/partial-melt.json --origin synthetic --source 'invented mixture' --fractions --solidus
```

The same recipe starts to melt near **232.891 K**. The first liquid contains 25% of each component by mole.
Only ten portions of the first ingredient are available, so that liquid can account for at most 40 portions
at the boundary. The actual amount there can be anywhere from zero to 40. At 235 K more material has melted.
The last crystals disappear near 239.950 K, about 7.06 K above the [first melt](../docs/implementation/SOLIDUS.md).

### Will this mixture take up more heat than the separate ingredients?

```bash
fchem screen liquidus annex/fchem-cli/examples/inputs/partial-melt.json --origin synthetic --source 'invented mixture' --fractions --heat-from 210K
```

From 210 K to 235 K, the pooled recipe absorbs about **5794 J per mole of feed**. Its separate
ingredients remain solid and have zero heat capacity in this synthetic example. The comparison
reverses if you warm the same charge from 235 K to 310 K. The pooled material has already used
some of its melting heat by the start. [Compare the two windows](../docs/implementation/MIXTURE_HEATING.md)
and check what the input phase data include.

### What does that recipe weigh?

```bash
fchem screen liquidus annex/fchem-cli/examples/inputs/partial-melt.json --origin synthetic --source 'invented mixture' --fractions --heat-from 210K --batch-g 100
```

For a 100 g charge the first ingredient contributes 10% of the molecules and about **7.405 g**.
The two heaviest molecules are isomers and each contributes about 32.6 g. The early heat advantage
is about **71.45 J/g** of feed. The [weighing guide](../docs/implementation/WEIGH_A_MIXTURE.md)
explains the ranges, isotope labels and the difference between grams of feed and grams of liquid.

### Could a change in mixing energy change the answer?

```bash
fchem screen liquidus annex/fchem-cli/examples/inputs/regular-liquid.json --origin synthetic --source 'invented regular liquid' --fractions
```

The first ingredient can supply at most 30 of 100 mole portions. In this invented binary
liquid a positive interaction of 2000 J/mol makes mixing less favorable. The best split is
30/70 and the last crystal disappears near **283.483 K**. At 278 K only **73.44%** of the
feed is liquid by mole. Change `liquid_interaction_J_mol` to `[-2000, -2000]` and the
same recipe melts completely by 278 K. Give the entire range `[-2000, 2000]` and the
answer is unresolved. [Check the assumptions](../docs/implementation/REGULAR_LIQUID.md)
before using a regular solution for a real mixture.

### What if I have the energies of individual states?

```bash
fchem screen fusion annex/fchem-cli/examples/inputs/levels.json --origin synthetic --source 'invented cells'
fchem screen liquidus annex/fchem-cli/examples/inputs/level-mixture.json --origin synthetic --source 'invented cells'
```

The first example uses a crystal with one state and a liquid with three. At **334.836 K**
the liquid and crystal have equal free energy. Melting absorbs about **2894.56 J/mol**.
A different liquid can melt at exactly the same temperature and absorb a third more heat.

The second example gives two ingredients the same set of cell energies. A cell of the second
ingredient contains twice as many molecules. Even in an ideal liquid this changes the best
split from 50/50 to **38/62** in equal mole portions. Only that split meets the 199 K target.
Both examples use invented states. [Work through the sums](../docs/implementation/CELL_FUSION.md)
to see how to normalize a cell and check the effect of pressure.

### What have others measured?

```bash
fchem catalog query
fchem catalog query --property thermal_conductivity
```

The repository holds 344 values from four open-access articles on polyurethanes and phase-change foams. The first command
lists the properties with their lowest and highest values. The second shows 15 thermal conductivities, from
0.035 to 0.086 W/(m K), each with its sample, method and table in the article. The spread is shown where the article states
one.

### Which foam takes up more heat?

The first two commands compare a rival foam with the reference over 30 minutes. Both numbers describe the rival's
phase-change material: the middle of its melting range in °C, and its fusion heat in J per gram of that material, not of
foam. The two errors are absolute half-widths in K and J/g. `fchem` asks for an error or a supercooling that you leave
out. Give a 0 to see what would hold if the value were exact.

```bash
fchem decide touch contact 26.19 113.4 --errors 0.20 2
fchem decide touch contact 23.5 88 --errors 0.1 1
fchem decide touch recharge 27.10 100 --errors 0 0 --supercooling 4 --supercooling-error 0.10
```

Both rivals lead at the center values. For the first, the difference in heat uptake spans
−0.136805 to +1.060156 kJ/m², so either foam could lead. For the second, the entire range favors the rival
(+0.225298 to +0.918899 kJ/m²). The last command asks whether a foam gives back 90% of its fusion heat in
eight hours. Even with an exact melting point and fusion heat, a supercooling of 4 ±0.10 K leaves the answer open, from
86.997% to 95.158%.

These are `Estimated` comparisons for [one assumed slab model](../docs/delivery/FW-73/ACCURACY.md) of a foam with 10 % by
mass of phase-change material.
The ranges include the largest interpolation discrepancies observed in model checks. The model's error
against a real foam is unknown. Explore the same examples in the [offline chart](../docs/delivery/FW-73/decision.html).

### How much heat does a foam of my own take up?

The commands above know one assumed foam. This one takes yours. Give its thickness, conductivity and density as they are under
your weight: a foam pressed to half its thickness is twice as dense. Then come its heat capacity, the phase-change material in
it, the temperatures and the resistance of the cover. All values here are invented:

```bash
fchem meso touch --thickness-mm 25 --conductivity 0.039 --density 118.2 --heat-capacity 1.62 \
  --pcm-share 0.1 --melting 26 28.6 --fusion-heat 150 \
  --start 22 --skin 34 --resistance 0.03 --source 'invented foam'
```

After one minute this foam has taken up 8.5 kJ/m², and 6.9 if nothing in it melted. So the phase-change material adds a
quarter at first touch, when only 7 % of it has melted. After half an hour it is 62.3 instead of 44.5 kJ/m². For a foam without
such a material leave out `--pcm-share`, `--melting` and `--fusion-heat`.

These are `Estimated` values from [one-dimensional heat conduction](fchem-cli/CONTRACT.md#the-heat-that-a-foam-of-ones-own-takes-up).
The answer states its numerical error. It cannot know how far your values are off, so repeat the question with the ends of
their ranges.

### Does the mixture help on first touch?

An equilibrium advantage can take time to appear. Try this invented foam with 30% active core by mass. The first
material is 80% of the core, so it accounts for 24% of the foam. Give the two pure melting points in kelvin and
the contact temperatures in °C.

```bash
fchem meso touch --thickness-mm 1 --conductivity 0.04 --density 100 --heat-capacity 1.5 \
  --pcm-share 0.3 --ideal-pair 0.8 --first A 150 320 200 --second B 150 295 200 \
  --start 20.85 --skin 36.85 --resistance 0.03 --seconds 1 5 30 180 --source 'invented pair'
```

The separate B cores start melting just 1 K above the foam's initial temperature. They take up more heat at
one second. The pool still has more heat available to it, and leads by 180 seconds. Read the [paired contact
calculation](../docs/implementation/PAIR_TOUCH.md) for the heat balance and the assumptions behind this reversal.

### Can one foam do both?

A foam that melts at a lower temperature takes up more heat while you sit on it, and may not recharge overnight. This
command asks for both at once. It reads a record of the two lots, their values and the errors:

```bash
fchem decide touch joint annex/fchem-cli/examples/inputs/duty/assumed-lots.toml
```

Every value in that example is invented. For them the answer is `Satisfied`: with any melting point, fusion heat and
supercooling in the ranges, the foam takes up more heat than the reference and gives back more than 90% overnight. The
product verdict stays `Indeterminate`, because nobody has set a limit for a product and no measurement has validated the
model.

Copy the file and enter your own values. If one is missing, the command names the measurement that you need. An estimate
from `fchem screen melting`, saved with `--out-receipt`, can stand in for a melting point: add `--screen RESULT.json` and
say in the record how far the lot may be from the pure crystal.

### How much heat does the scan miss?

A melting sample can finish absorbing heat while a slow calorimeter is still catching up. Try this synthetic
10 mg coupon with a 30 s instrument lag.

```bash
fchem meso dsc gf02a heating --pcm-fraction 0.3 --mass-mg 10 --area-mm2 100 \
  --rate-k-min 10 --through-k 313.15 --lag-s 30 --gain 1
```

Compare `reading.window_J_g_core` with `reading.full_J_g_core`. Set `--lag-s 0` for an ideal instrument or
`--through-k 303.15` to stop as soon as the last core material melts. The ideal result is 200 J per gram of core,
60 J per gram of coupon, or 600 mJ for the sample. The matrix contributes sensible heat only.

Add `--format json` for every power sample, the baseline and the exact reduction intervals. The
[virtual DSC guide](../docs/implementation/VIRTUAL_DSC.md) explains the assumptions. Keep these synthetic
values separate from the measurements needed for a real foam.

### How much melting heat survives cycling?

A 10 mg coupon absorbs 100 mJ in its first melting scan. After 50 thermal cycles the remaining
8 mg absorb 80 mJ. Dividing each reading by the mass left at the time gives 10 J/g both times.
For the original coupon the second heat is 8 J/g, so **80% of the melting heat remains**.

```bash
fchem durability retention docs/examples/pcm-retention.toml
```

Inspect the two synthetic power traces in [the input](../docs/examples/pcm-retention.toml).
Both use one calibration, so its uncertainty cancels in the ratio. With independent calibrations
the same readings give about 78.42–81.62%. See [the cycling guide](../docs/implementation/PCM_RETENTION.md)
for the assumptions, units and how to enter your own scans.

A smaller total can hide a larger signal at the warm end. The [two-peak example](../docs/delivery/FW-82/return-scan.toml)
also loses 20% overall. Between 301 and 303 K its area grows from 25 to 60 mJ.

```bash
fchem durability retention docs/delivery/FW-82/return-scan.toml --between-k 301 303
```

The same band on the first scan is the reference for `retained_in_band`, here 2.4.
[See the three denominators](../docs/implementation/PCM_RETENTION.md#what-remains-if-the-contact-starts-warm).
A [common thermometer correction](../docs/implementation/PCM_RETENTION.md#could-the-thermometer-change-which-visit-gives-more-heat)
can reverse the sign of the change. Add `--offset-k MIN MAX` to check the full range of corrections.
The programmed scan does not measure the heat that reaches skin.

### How much heat can a foam hold?

Some of a foam recipe leaves as CO₂, and in the capsules only the core melts. This command works out what is left of the
batch and how much heat a gram of it can take up. It needs the recipe file and a melting scan (DSC) of the core:

```bash
fchem meso foam --water-reaction exhaust-limiting-reagent --loss-model co2-only \
  --retained-co2-fraction 0 0 illustrative 'made up: all of it escapes' \
  --whole-batch-at-foam 3 'everything is in the mixer before the rise' \
  --core-dsc J/g-core 190 210 'made up' r1 \
    efefefefefefefefefefefefefefefefefefefefefefefefefefefefefefefef \
    T-QUARANTINE melting 10 2 'made up: second heating' molecule CCCCCCCCCCCCCCCCCC \
  --bound-pu --recipe crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml --batch-g 1000 \
  --residual-water-g 0 0 illustrative 'made up: dry ingredients' \
  --exclude surfactant 'no reactive groups' --exclude catalysts 'no reactive groups' \
  --exclude mpcm 'closed capsules'
```

[`foam-heat.args`](fchem-cli/examples/cases/foam-heat.args) holds this command and explains its options. For your own recipe,
start with the [draft](#put-a-long-command-into-a-file) that `fchem draft meso foam` prints.

One kilogram of ingredients gives 973 to 980 g of foam. Each gram can take up 14.2 to 17.7 J while the core melts. The
ranges come from the datasheets, the scan and the open question of which groups react first.

The heat is an upper limit: every capsule survives and every core melts completely. It does not say how fast the foam takes
the heat up. `3` is the step of the recipe's route in which the foam rises, counted from 0. The long number is the BLAKE3
hash of the scan's file, here a placeholder. Leave out `--core-dsc` for a foam without capsules.

### How much of its cooling does a foam get back overnight?

The core has to solidify before the foam can cool again. Solidifying gives off heat, the heat warms the foam, and a warmer
foam solidifies more slowly. This command calculates both together. The example is a thin 100 g pad with 10 g of core, under
a blanket in a room at 295 K (22 °C):

```bash
fchem meso coupled-recharge --initial-state fully-remelted \
  --growth instantaneous \
  --heat-capacity-j-k 150 150 illustrative 'made up: 100 g at 1.5 J/(g K)' \
  --initial-temperature-k 295 295 illustrative 'made up' \
  --temperature-domain 285 299 \
  --melting-onset-k 300 300 illustrative 'made up' \
  --relaxation-ratio 0.05 0.05 illustrative 'made up' \
  --relaxation-limit 0.1 \
  --thermal-assumption 'a thin pad has one temperature' \
  --crystallization-energy-j 2000 2000 illustrative 'made up: 10 g of core at 200 J/g' \
  --energy-allocation 'one kind of capsule' \
  --class capsules 1 0.000005 0.000005 illustrative 'made up' 'intact and completely melted' \
  --hazard capsules 0.000005 295 295 illustrative 'made up' 1 1 illustrative 'made up' 285 299 0.000001 0.00001 'the rate falls by a factor of e per kelvin' \
  --volume-rate capsules 1/600 1/600 illustrative 'made up' \
  --surface-rate capsules 0 0 illustrative 'left out' \
  --nucleant-rate capsules 0 0 illustrative 'left out' \
  --stage 'first hour' 3600 3600 illustrative 'made up' 295 295 illustrative room 0.2 0.2 illustrative 'made up: under a blanket' \
  --stage 'rest of the night' 25200 25200 illustrative 'made up' 295 295 illustrative room 0.2 0.2 illustrative 'made up: under a blanket' \
  --controls 60 0.000001 0.000001 0.000001 0.000001 1000000
```

[`recharge-overnight.args`](fchem-cli/examples/cases/recharge-overnight.args) holds this command and explains its options.

After an hour 69.8% of the core is solid, and the pad is 1.4 K warmer than the room. Without the heat that the core gives off,
it would be 99.8%. By morning all of it is solid.

Every value here is made up. How fast real capsules solidify is an input (`--volume-rate`, `--hazard`), and `fchem` does not
know it for any product. The model gives the whole pad one temperature, which does not hold inside a thick foam. It covers no
melting: if the surroundings take up too little heat to rule that out, the command refuses and names both heat flows. For
surroundings that warm up too, give them a heat capacity with `--bath-capacity-j-k`. `fchem meso coupled-recharge --help`
lists the options, and the [guide](../docs/implementation/COUPLED_RECHARGE.md) explains the equations.

### From the recipe to the next morning

This command does both steps for a foam from its recipe file: what is left of the batch, and how much of its cooling is back
after the night. No number has to be carried over by hand. The example casts a 100 g pad from the recipe above and leaves it
under the same blanket:

```bash
fchem meso foam-coupled-recharge \
  --population-binding mpcm fchem:ingredient:54ec90cb7f71cc39dd1fc5869330aa62bf041288c2693ed558b88a853637c3d0 2 \
    'the whole pad, its core melted during the day' 'made up: it takes up the same heat in this cycle' \
  --crystallization-dsc J/g-core 190 210 'made up' r1 \
    cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd \
    T-QUARANTINE crystallization 10 2 'made up: cooling after the second heating' molecule CCCCCCCCCCCCCCCCCC \
  --crystallization-transfer 'made up: the scan holds for this night' \
  --specific-sensible-capacity 1.4 1.6 illustrative 'made up' \
  --sensible-capacity-assumption 'the same from 285 to 299 K' \
  --physical-point 2.3 0.85 200 1.5 'one value from each range' \
  --melting-share capsules 1 \
  --initial-state fully-remelted --growth instantaneous --initial-temperature-k 295 295 illustrative 'made up' \
  --temperature-domain 285 299 --melting-onset-k 300 300 illustrative 'made up' \
  --relaxation-ratio 0.05 0.05 illustrative 'made up' --relaxation-limit 0.1 \
  --thermal-assumption 'a thin pad has one temperature' \
  --energy-allocation 'one kind of capsule' \
  --class capsules 1 0.000005 0.000005 illustrative 'made up' 'intact and completely melted' \
  --hazard capsules 0.000005 295 295 illustrative 'made up' 1 1 illustrative 'made up' 285 299 0.000001 0.00001 'the rate falls by a factor of e per kelvin' \
  --volume-rate capsules 1/600 1/600 illustrative 'made up' \
  --surface-rate capsules 0 0 illustrative 'left out' \
  --nucleant-rate capsules 0 0 illustrative 'left out' \
  --stage 'first hour' 3600 3600 illustrative 'made up' 295 295 illustrative room 0.2 0.2 illustrative 'made up: under a blanket' \
  --stage 'rest of the night' 25200 25200 illustrative 'made up' 295 295 illustrative room 0.2 0.2 illustrative 'made up: under a blanket' \
  --controls 60 0.000001 0.000001 0.000001 0.000001 1000000 \
  --foam --water-reaction exhaust-limiting-reagent --loss-model co2-only \
  --retained-co2-fraction 0 0 illustrative 'made up: all of it escapes' \
  --whole-batch-at-foam 3 'everything is in the mixer before the rise' \
  --core-dsc J/g-core 190 210 'made up' r1 \
    efefefefefefefefefefefefefefefefefefefefefefefefefefefefefefefef \
    T-QUARANTINE melting 10 2 'made up: second heating' molecule CCCCCCCCCCCCCCCCCC \
  --bound-pu --recipe crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml --batch-g 100 \
  --residual-water-g 0 0 illustrative 'made up: dry ingredients' \
  --exclude surfactant 'no reactive groups' --exclude catalysts 'no reactive groups' \
  --exclude mpcm 'closed capsules'
```

[`pad-overnight.args`](fchem-cli/examples/cases/pad-overnight.args) holds this command and explains its options. For your own
recipe, start with the [draft](#put-a-long-command-into-a-file) that `fchem draft meso foam-coupled-recharge` prints. It
fills in the id of the capsules, the CO₂ and the step in which the foam rises.

The pad weighs 97.7 g and holds 7.76 g of core. After an hour 77.2% of the core is solid. Each gram of the pad can then take
up 11.6 to 12.9 J when it is used again. By morning it is 15.1 to 16.7 J.

`--physical-point` picks one case from the ranges: the grams of CO₂ that left, the core share, the heat of freezing and the
specific heat. The command refuses a value that the recipe or a scan rules out. It also needs two scans of the core, one of
melting and one of freezing, because the two heats can differ. The id after `mpcm` names the capsules. `fchem formulate recipe`
prints it. If the core, the shell or the core share of the capsules changes, the old id is refused. Then check whether both
scans still belong to these capsules: `fchem` only compares which molecule the core is made of. For a pad that you have
weighed, use `--weighed-article RECIPE RECORD`. The [guide](../docs/implementation/RECIPE_COUPLED_RECHARGE.md) explains
both forms.

### Compare recipes and check a service-life request

```bash
fchem compare index crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml \
  annex/fchem-cli/examples/inputs/illustrative-2k-pu-index-108.toml
fchem durability screen data/journeys/j-b-02-coating-refusal/tasks/TASK-J-B-02-01.req
```

The durability question is refused. Exit code 2 is expected here. The result lists the measurements
that would help answer it. It asks for a service life, and no test in a chamber gives one. A question about the state after
an exposure passes the screen if one of your tests was at the temperature of use or colder:
`annex/fchem-cli/examples/inputs/after-exposure.req` is one, and `fchem durability screen --help` shows the layout. Give
temperatures in kelvin. If only tests below 200 K clear a question, `fchem` asks you to confirm the unit with `--kelvin`.

The built-in coating plan applies to probe tack. For latent heat retention, the screen suggests measuring the same
coupon before and after the declared cycles with PROT-DSC-03. Those scans answer a checkpoint question only.
For mixed or other observables, use `--plan PLAN` to supply a plan that covers the properties you asked about.

`compare` asks whether the datasheets can tell two recipes apart. These two aim for index 105 and 108. From separate
lots the datasheet ranges leave the order open. No single assay would settle it, so the result names two to measure
together. If both batches draw every ingredient from the same lots, the second recipe is always higher. Add
`--shared SLOT` for each such ingredient.

Advice to measure something holds for the amounts already in the batch. Both files dose the isocyanate with
`from_index`, so a new assay in a file changes its dose too. Write the grams into the file first.

`compare latent` asks the same about the heat that phase-change capsules can store per gram, from the ranges of your DSC
scans. It gives an upper limit for each recipe. It does not say which one feels cooler.

`compare sol` asks which coating keeps more loose material after the cure: molecules that nothing ties to the network and
that a solvent could wash out. State how many groups each ingredient has and how far the cure went.

```bash
fchem compare sol crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml \
  annex/fchem-cli/examples/inputs/illustrative-2k-pu-index-108.toml \
  --functionality polyester_diol=2 --functionality triol=3 --functionality hdi_trimer=3 \
  --conversion 0.95,0.99 --same-conversion --water-network bifunctional-linker
```

Here 95 to 99% of the scarcer groups have reacted, equally far in both batches. The first recipe keeps at most 0.66%
loose material and the second 0.01 to 0.92%, so the order is open again. From the same lots, the second keeps more. The
answer is `Estimated`, for an ideal network without loops.

These percentages are shares of the ingredients that can react. A plasticizer or a surfactant without reactive groups is
loose too, and all of it. `dry_film.loose_share` counts these additives as well. It is a share of the whole film after the
solvent has evaporated, with fillers and capsules. A solvent that stays needs `volatile = false` in the recipe file, and
any other additive that leaves needs `volatile = true`. If the two ranges do not overlap, the answer says which film keeps
more. With 12 g of a plasticizer in the second recipe, for example, 9 to 10% of its film would be loose.

### Can this coating gel and still leave too much soluble material?

In the [illustrative J-B-01 recipe](../data/journeys/j-b-01-network/recipes/network.toml), the balance dispenses
41.53 g of isocyanate. Suppose between 84% and 100% of the scarcer groups react. Ask whether the coating gels and
at most 2% of the reacting mass stays soluble. The 2% is a limit for this example.

```bash
fchem network formed data/journeys/j-b-01-network/recipes/network.toml \
  --functionality polyester_diol=2 --functionality triol=3 --functionality hdi_trimer=3 \
  --water-network bifunctional-linker --conversion 0.84,1 --sol-max 0.02 --locate-conversion
```

Every allowed batch gels in the ideal model. The sol test gives a different answer. At 90% conversion, the nominal
assays give about 1.86% sol, but some combinations of permitted assays put it above 2%. At 95% conversion the entire
assay range meets this example limit. Use `--conversion 0.90,0.90` to check a single conversion.

The guide reports the conversions through which every batch fails and from which every batch passes. Compare
**both ends** of a measured conversion interval with those cutoffs. Where they leave the question open, measure the
actual group assays and [check what successive washes remove](../docs/delivery/FW-82/EXTRACTION.md).
Omit both `--sol-max` and `--locate-conversion` for bounds alone. A real coating can have loops and side
reactions. [The model and its checks](../docs/implementation/NETWORK_FORMED.md) explain why even a small sol
fraction leaves tack and service life open.

### When does it gel, if the datasheet gives only averages?

A datasheet gives the average number of groups per molecule of a polyol, but not the kinds of molecule behind it. An average of
3 can be a pure triol, or as many molecules with two groups as with four, and these gel at different conversions. This command
covers every mixture that has the averages you state:

```bash
fchem network gel-range --input annex/fchem-rung-network/examples/inputs/ambiguity-gel.input
```

In this made-up example the first gel appears once 65.5 to 70.7% of the polyol's groups have reacted (`threshold.root`). At 70%
the answer is `SomeMembers`: some of those mixtures have gelled and others have not. An assay that rules out the molecules with
four groups would settle it. With the line `exclude | a | tetrol | an assay found none` only 70.7% remains.

For your own ingredients copy the file. `fchem network gel-range --help` explains its lines. Name every kind of molecule that
can be in there, because the answer covers no others. `group-ratio` counts the groups of `a` for each group of `b`: with the
polyol as `a`, an index of 105 is `100/105`. The model has no loops, and a real batch with loops gels later.

### Read a tack test

A coating that turns sticky shows it in a probe-tack test: a probe touches the film and is pulled off. The first command
gives the peak stress and the work of one recorded pull-off. The second counts the specimens of a small panel that were
above a limit, wet and after drying.

```bash
fchem tack trace annex/fchem-durability/examples/inputs/withdrawal.tack
fchem tack panel annex/fchem-durability/examples/inputs/tack-panel/panel.exposure \
  annex/fchem-durability/examples/inputs/tack-panel/a-wet.tack \
  annex/fchem-durability/examples/inputs/tack-panel/a-dry.tack \
  annex/fchem-durability/examples/inputs/tack-panel/b-wet.tack
```

A trace holds one line per sample, the separation in metres and then the force in newtons: `sample=0.002,2` is 2 N at 2 mm.
Tension is positive, so change the signs if your machine writes it as negative. `2.0E-03` is a number too. Convert the
units of your machine first. To start your own, copy `withdrawal.tack` and replace its lines.

Leave out what the machine recorded after the probe came free. Its force is noise around zero there, and the half above zero
counts as work. If the readings scatter by 0.05 N (standard deviation), 20 mm of free travel add about 3 J/m² for a probe of
1 cm², even if the coating hardly sticks. The answer says how much of the work was added after the force was first back at zero,
and about how much of a real pull a cut there would lose. It also says if the highest force is so close to the noise that noise
alone can reach it.

The first and the last sample must not be above zero or, if the trace states bounds of the calibration, not above the lowest
`baseline_offset_n`. If one is, the refusal says at which samples you can cut, or that there is none.

The traces are made up. One of the two specimens was above the limit of 20 J/m² when wet. The second may have been: the
force calibration leaves its work between 20 and 40 J/m², and nobody measured it dry. So the count is 1 to 2 of 2, and
the result lists the visits that leave it open.

For a panel of your own copy `tack-panel/panel.exposure`, and `tack-panel/a-wet.tack` for each pull-off. A panel needs the
bounds of the calibration in every trace, which `withdrawal.tack` does not have. Write `origin=declared-measurement` into
the schedule and each trace, and the bounds of your own certificate into each trace: the example is made up. Times are in
seconds since the exposure began: 7 days are 604800. A `visit` line names the specimen, the inspection, the place on the
specimen and the `trace_source` of its trace, and the trace says the same. A pull-off that was not made gets a `missing`
line with the reason. `fchem tack trace --help` and `fchem tack panel --help` explain the lines.

If one calibration error applies to **every** pull, append `--shared-force-gain` to the panel command. The extra
rows count specimens over the limit at either visit, at the dry visit, and at both visits, in that order. In the
example the only possible rows are `[1,0,0]`, `[2,0,0]`, `[2,1,0]` and `[2,1,1]`. Recover B’s dry reading to settle
the dry count. Even a perfect force calibration cannot answer that question on its own.

The limit is the one in the schedule. Nobody has set one for a product, and a panel says nothing about years of use.

### How likely had a part failed by then?

You inspected coated parts twice, and each time a tenth of them was sticky. How many were sticky at least once? That
depends on whether they were the same parts. A file with the parts, the inspections and what they found answers it:

```bash
fchem durability crossing annex/fchem-durability/examples/inputs/tack-crossing.exposure
```

The numbers in this file are made up. It follows each part through both inspections: 1% had failed both times, 9% only the
first time and 9% only the second. So a part had failed at least once with a probability of 19%. If you only know the two
shares, replace the lines from `law` on:

```text
law=marginals
probabilities=0.1,0.1
```

Then the answer is 10 to 20%, and `next` says what would narrow it. With `event=terminal` you ask about the parts that are
sticky at the time asked about, and with `event=persistent` about those that stay so for a while. `rule=continuous` also
counts what may have happened between the inspections. `fchem durability crossing --help` explains every line.

This is no service life. The answer holds for the parts and the exposure in the file, up to its end. It takes your shares as
they are: no failure among 10 parts does not mean a probability of 0.

### Would mixing the two core materials help?

Compare the same two feeds in one mixed core and in separate capsules. These invented components each melt with
200 J/g. The first makes up 10% to 90% by mass. Only the starting temperature changes between these two calls.

```bash
fchem meso melt-window --first A 100 300 200 --second B 100 320 200 \
  --first-share 0.1 0.9 --kelvin 250 310 --source 'invented pair'
fchem meso melt-window --first A 100 300 200 --second B 100 320 200 \
  --first-share 0.1 0.9 --kelvin 295 310 --source 'invented pair'
```

At 250 K both feeds start solid. Mixing gains about 20 to 157 J/g across the range. The biggest gain occurs
near 21.53% A, where the last B crystal melts at 310 K. At 295 K the sign depends on the recipe. An even mix is
already liquid, while the separate capsules still have 100 J/g to take up. Each row compares the same recipe
both ways. The liquid amounts and heats use the combined core mass.

Read `A 100 300 200` as 100 g/mol, 300 K and 200 J/g. A value of 200000 J/kg in a datasheet goes in as `200`.
If even one heat is off by a factor of 1000, the ranking can reverse. See the
[unit checks](../docs/implementation/MELT_WINDOW.md#grams-or-kilograms) for both feeds and the heating targets.

The [calculation](../docs/implementation/MELT_WINDOW.md) assumes one ideal liquid and pure crystals. It
leaves out sensible heat and the shell. Use matched heating scans to check the comparison. A cooling experiment
and a second heating are needed to find out how much heat comes back.

### Which quantities can I weigh to cover two heating windows?

Start with the same invented pair. For a 100 g batch, weigh both feeds in 1 g steps. Each weighing can miss
by up to 0.5 g in either direction. Ask for at least 110 J/g from 250 to 310 K and 65 J/g from 310 to 330 K.

```bash
fchem meso melt-recipes --first A 100 300 200 --second B 100 320 200 \
  --batch-g 100 --step-g 1 --error-g 0.5 --window 250 310 110 --window 310 330 65 \
  --source 'invented pair'
```

In one mixed core, set A to **13 or 14 g** and B to the balance. In separate capsules, **56 through 67 g**
of A cover both targets. Before 310 K the mixed liquid can dissolve B, so less A is needed. Too much A
uses up the heat needed in the second window. Try `--error-g 2` and every mixed setting can fall short.

Read `low` and `high` as inclusive **step counts for A**. Multiply by the step size for grams. The
[worked example](../docs/implementation/MELT_RECIPES.md) shows how to audit each band with `meso melt-window`.
These are equilibrium estimates. A cooling pad still needs a timed contact test and a recharge measurement.

### Does a blend stay one phase?

A plasticizer that the polymer cannot hold separates, and the surface can turn sticky. Give the relative chain lengths, the
interaction parameter χ per segment and the mixture by volume:

```bash
fchem meso phase-stability --segments 1000 4 --chi 0.3 --feed 0.6 0.4 --source 'made-up polymer and plasticizer'
```

This blend splits. The polymer keeps 22.4% plasticizer, and 22.6% of the volume separates as almost pure plasticizer. With a
range such as `--chi 0.25..0.35` the bounds cover every value in it. They hold for the declared Flory-Huggins energy, not for
a real blend, so the result is `Estimated`. The model has no crosslinks. A network holds less plasticizer than the same
polymer without them.

### What can leave a coating that has not cured completely?

Ingredients that found no partner during the cure stay loose. They can move to the surface and make it sticky. From the
recipe and the cure this command works out how much is loose, and how much of it leaves the film. The example is 300 g of a
made-up two-part coating on 5.5 m², which gives a film of 50 µm, and 30 days:

```bash
fchem migrate recipe --film-basis retained-batch 'made up: nothing evaporates' \
  --inventory-source 'the recipe and the cure below' --select-nominals \
  --conversion 0.8 0.95 illustrative 'made up: share of the groups that have reacted' \
  --functionality polyol 3 'a triol' --functionality isocyanate 3 'a trimer' \
  --area-m2 5.5 --thickness-m 0.00005 --temperature-k 300 --time-s 2592000 \
  --state cured --face top --fixed-domain 1 1 1 0 'does not swell' \
  --model finite-slab --experiment-source 'made up: a cloth takes up all that arrives' \
  --diffusion-semantics fick-mutual polymer mass-per-current-volume \
  --network-bin polyol 3 loose-polyol 1/100000000000000000 1/1000000000000000 illustrative 'made up' \
  --bin-support loose-polyol 290 310 0 100 cured 'made up' \
  --bin-assumption loose-polyol 'moves as a whole molecule' 'no longer reacts' \
  --network-bin isocyanate 3 loose-isocyanate 1/100000000000000000 1/1000000000000000 illustrative 'made up' \
  --bin-support loose-isocyanate 290 310 0 100 cured 'made up' \
  --bin-assumption loose-isocyanate 'moves as a whole molecule' 'no longer reacts' \
  --bound-pu --recipe annex/fchem-rung-meso/tests/data/recipe-network-migration/illustrative-ratio.toml --batch-g 300 \
  --residual-water-g 0 0 illustrative 'made up: dry ingredients'
```

[`coating-sink.args`](fchem-cli/examples/cases/coating-sink.args) holds this command and explains its options.

If 80 to 95% of the groups have reacted, 0.015 to 1.6% of the film is loose. In 30 days 11 to 94% of that leaves. The range
is so wide because the diffusion coefficient is only known to lie between 10⁻¹⁷ and 10⁻¹⁵ m²/s. Together that is 0.0009 to
0.80 g from each square metre.

Sweat or sunlight can break bonds again. To cut a tenth of them, add
`--scission 0.1 0.1 illustrative 'made up' --scission-model uniform-independent-ab` before `--bound-pu`. Then it is
0.031 to 3.0 g from each square metre.

The batch, the area and the thickness are three separate options, and together they give the film a density. The answer shows
it as `film_density`, here 1091 kg/m³. Compare it with the datasheet. If it is far off, check the three numbers.

`retained-batch` counts the whole batch as film. If the recipe has a solvent that has evaporated, write
`--film-basis dried-batch 'why'` and `--evaporated solvent 'why'` instead, and at the end `--exclude solvent 'no groups'`.
Here `solvent` is the name of the ingredient in your recipe file. An ingredient that stays in the film but never joins the
network, such as a plasticizer, needs `--exclude` too. State how much of it can move and how fast with `--excluded-bin`, or
that it cannot move with `--immobile-remainder`. `--batch-g` is still the whole batch, as it was before anything evaporated.

If a part of the solvent is still in the film, use `retained-batch`. Write into the recipe file only as much solvent as is
left, lower `--batch-g` by the grams that have evaporated, and treat the rest of the solvent like the plasticizer.

For your own recipe, start with the [draft](#put-a-long-command-into-a-file) that `fchem draft migrate recipe` prints.

The cure, the diffusion coefficients and the broken bonds are inputs, and all of them are made up here. The cloth on the film
takes up everything that arrives, so nothing else on the same film can take up more. `fchem` does not say whether the surface
feels sticky.

### Where does the loose part of a coating go in use?

A film is rarely alone for its whole life. This command follows the loose part from the recipe through a list of
surroundings, one after the other. Here the coating from above lies under a foil for 30 days. Then the foil comes off,
and a cloth lies on the film for another 30 days:

```bash
fchem migrate recipe-history --film-basis retained-batch 'made up: nothing evaporates' \
  --inventory-source 'the recipe and the cure below' --select-nominals \
  --conversion 0.8 0.95 illustrative 'made up: share of the groups that have reacted' \
  --functionality polyol 3 'a triol' --functionality isocyanate 3 'a trimer' \
  --diffusion-semantics fick-mutual polymer mass-per-current-volume \
  --network-bin polyol 3 loose-polyol 1/100000000000000000 1/1000000000000000 illustrative 'made up' \
  --bin-support loose-polyol 290 310 0 100 cured 'made up' \
  --bin-assumption loose-polyol 'moves as a whole molecule' 'no longer reacts' \
  --network-bin isocyanate 3 loose-isocyanate 1/100000000000000000 1/1000000000000000 illustrative 'made up' \
  --bin-support loose-isocyanate 290 310 0 100 cured 'made up' \
  --bin-assumption loose-isocyanate 'moves as a whole molecule' 'no longer reacts' \
  --bound-pu --recipe annex/fchem-rung-meso/tests/data/recipe-network-migration/illustrative-ratio.toml --batch-g 300 \
  --residual-water-g 0 0 illustrative 'made up: dry ingredients' \
  --film --area-m2 5.5 --thickness-m 0.00005 --cells 32 --temperature-k 300 --state cured \
  --geometry-source 'made up: one even coat' --fixed-domain 1 1 1 0 'does not swell' \
  --time-s 2592000 --time-control 1 43200 0.001 1e-6 1e-12 1e-12 100000 \
  --select loose-polyol most 1/1000000000000000 'the least complete cure, and one coefficient from the range' \
  --stable-gamma loose-polyol 1 1 illustrative 'made up: stays mixed with the film' \
  --sealed loose-polyol substrate 'the part below lets nothing through' \
  --reservoir loose-polyol top counterface 0.000275 0 1 0.000001 'made up: a foil as thick as the film' \
  --select loose-isocyanate most 1/5000000000000000 'the least complete cure, and one coefficient from the range' \
  --stable-gamma loose-isocyanate 1 1 illustrative 'made up: stays mixed with the film' \
  --sealed loose-isocyanate substrate 'the part below lets nothing through' \
  --reservoir loose-isocyanate top counterface 0.000275 0 1 0.000001 'made up: a foil as thick as the film' \
  --history --change-boundary top 'the foil comes off, and a cloth lies on the film' \
  --sink loose-polyol top counterface 'made up: takes up all that arrives' \
  --sink loose-isocyanate top counterface 'made up: takes up all that arrives' \
  --end-boundary --advance 2592000
```

[`coating-in-use.args`](fchem-cli/examples/cases/coating-in-use.args) holds this command and explains its options.
You can also write small numbers with an exponent: `1e-17` is the same as `1/100000000000000000`.

`--select` picks one case from the ranges. `most` takes the largest amount that the cure can leave loose, which is 4.69 g
here, and `least` the smallest. The foil is as thick as the film and holds the loose part as well as the film does, so it
cannot take up more than half. In 30 days it takes up 1.99 g, and 2.70 g stay in the film. The cloth then takes up 1.77 g,
and 0.93 g are left.

The table gives these amounts in kg for each substance: `film_mass_kg` is in the film, `top_mass_kg` is in what lies on
it now, and `retired_mass_kg` left with the foil. After `--history` you can also change the temperature
(`--change-conditions`), give new diffusion coefficients (`--change-transport`) or replace a part of what lies on the film
(`--replace-receiver`). The last one needs a `--reservoir` there, such as the foil. A `--sink`, such as this cloth, never
fills up. Without `--history` the command stops after the foil. The
[guide](../docs/implementation/RECIPE_FILM_HISTORY.md) explains all of them. `film_density` is the same check as above. All
coefficients here are made up, and `fchem` does not say whether the surface feels sticky.

### What is left in a film after washing and drying?

Small molecules move out of a coating into whatever touches it. Here a film soaks for an hour, half of the liquid is replaced
with fresh liquid, and it soaks for another half hour. Then the liquid is drained and the film dries for two hours.

```bash
fchem migrate film --ledger annex/fchem-durability/examples/inputs/hydrolysis.ledger \
  --transport annex/fchem-durability/examples/inputs/hydrolysis-film-history.transport
```

The table says where each substance is at the end: in the film (`bulk_mol`), above it (`top_mol`), in the liquid that was
replaced (`wiped_by_face_mol`) and in the liquid that was drained (`retired_by_face_mol`). The last two give the substrate side
first and the top side second. Of the 0.00015 mol of acid, 0.000115904 mol is still in the film, and the two liquids took
0.0000135934 and 0.0000205024 mol. `fchem` predicts none of this from the chemistry: the diffusion and partition coefficients
are inputs, and here they are made up. The [history guide](../docs/implementation/MOLAR_FILM_HISTORY.md) explains the file.

### Score a sealed forecast

```bash
fchem score annex/fchem-cli/examples/inputs/score/forecasts/synthetic__bulk-density__model.json \
  annex/fchem-cli/examples/inputs/score/observations.toml annex/fchem-cli/examples/inputs/score/SEAL.toml
```

Every number in this example is made up. `score` first checks that the forecast and its two baselines are the sealed
ones. Then it scores all three against the observations, and lower is better. The simplest baseline (`NULL-0`) wins here,
with a mean 90% interval score of 60 kg/m³ against 113.3 for the model. No outside party witnessed the seal, and the
result says so.

In a terminal each result prints as a table that leads with the answer. Pipe it, or add `--json`, for one JSON
line with every input, digest and derivation. `fchem VERB --help` shows a verb's flags and an example that runs.

Every result says `NoClaim`, `Estimated` or `Refused`, and `not admitted`. Nothing here is validated against a
measurement. The [crate contract](fchem-cli/CONTRACT.md) lists what the staged build leaves out.

## Build on a Mac

If `cargo` on your Mac sends its builds to Linux workers through `rch`, the build command above gives you a program that
does not run there. Use this one:

```bash
python3 planning/tools/fchem_mac.py
```

A worker compiles the current commit for Apple silicon, and your Mac links the program. The script then asks it every
recorded question. It puts the program where the command above would, but only if every answer matches the one recorded
on Linux, byte for byte. Changes that you have not committed are not included. The build takes about half an hour once a
worker is free, and up to an hour on a slow one. With a long queue it can take hours until a worker is free.

## Check the examples

From the repository root, inspect the first six steps or list every staged example without compiling anything.

```bash
bash .fchem_session.sh --check --transcript
annex/fchem-cli/scripts/e2e.sh --check
```

With a local executable, replay the six steps and check the numbers. The longer check also exercises every
documented verb, the examples in both README files and the expected refusals in an empty working directory
with a private home directory.

```bash
fchem_bin="${CARGO_TARGET_DIR:-annex/target}/release/fchem"
bash .fchem_session.sh --transcript --bin "$fchem_bin"
annex/fchem-cli/scripts/e2e.sh --bin "$fchem_bin"
```

The longer check saves the raw output of each step and `timing.jsonl` in a fresh directory under `BIG_SCRATCH`
or `TMPDIR`. If neither is set, pass `--out` with a new path. The scripts reject a named binary revision that
differs from the checkout. A build with no embedded revision reports `unrecorded`. Its executable digest
identifies the exact bytes tested.

Run `annex/fchem-cli/scripts/e2e.sh --self-test` to exercise the driver without starting a build.
The wrapper runs `planning/tools/fchem_e2e.py`. Relative paths for `--bin` and `--out` start in the
directory where you invoked the script.

The check validates every result against the shared envelope contract and reports how many commands
have their own schema. When the checkout publishes per-command schemas, the binary must return those
same definitions. The bundled Python validator checks them offline. If you install `jsonschema` and
`referencing`, the check also runs a Draft 2020-12 validator with local references only.

## Run the staged kernels

The annex is an independent Cargo workspace with a checked-in lockfile. It uses the
current core crates by path and the same exact FrankenSim Git revision as the root
workspace. Run from the repository root with `--manifest-path annex/Cargo.toml`:

```bash
cargo test --locked --manifest-path annex/Cargo.toml --workspace --all-targets
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-network --example j0_network
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-network --example network -- --help
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-meso --example j0_thermal
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-meso --example j0_foam_recharge -- --time 600
```

These examples return one JSON line, with sourced inputs, units and typed refusals.
Successful calculations and help exit 0; refusals exit 2. The root workspace and
schedule remain unchanged: a runnable staged kernel does not open M1/M2 or admit a
physical claim. Model results remain `Estimated` and unadmitted.

The mesoscale crate uses the interval type, π bracket and bounded decay from
`fchem_elements::enclosure`. Recipe reports hash the original UTF-8 documents. The
route transcript retains its own versioned digest even when a command has no
compiled route. These paths keep direct FrankenSim dependencies within the §41.4
owners. Film integration tests evaluate their independent analytic references with
host math at the existing tolerances. They provide no cross-ISA replay guarantee.

| Capability | Entry point | Scope |
|---|---|---|
| Recipe to gel point, sol fraction and chemical network statistics | `j0_network`, `network` | Declared equal-reactivity, tree-like A–B step growth; includes water accounting and excluded feed |
| Chemical, trapped-entanglement and temporary plateau members | `network` with optional entanglement flags | Explicit linear-precursor contour fractions, sourced precursor plateau and junction constraint factor, matching dry-volume and thermal/frequency reference |
| Random-bond scission and reverse gel | `j0_network -- --scission LOW HIGH`, `network` | Independent cleavage of initially formed A–B bonds; no hydrolysis kinetics inferred |
| Conversion-dependent glass transition | `cure_tg` | Sourced DiBenedetto endpoint parameters and a declared single-phase applicability domain |
| Gel and soluble fraction over one recipe’s full assay ranges | `fchem network formed` | Ideal A–B network, fixed dose, optional sol limit and conversion cutoffs |
| Gel conversion of two ingredients known only by averages | `ambiguity_gel`, `fchem network gel-range` | Every mixture of the declared kinds of molecule with the declared molar-mass and functionality moments; exact bounds, ideal network; one exact group ratio, no water |
| Whether a mixture stays one phase | `phase_stability`, `migration::{phase_tpd, coexistence}` | Binary or ternary Flory–Huggins feed with declared segment counts and interactions; proves a split or global stability over their ranges, including splits a local spinodal check misses, or refuses `FCHEM-CLM-BOUND-UNPROVEN`; for two components, bounds on both phases and their shares of the volume |
| Water uptake from a humidity step | `fchem polymer uptake` | Late mass rates and optional apparent Fick mutual diffusivity for one fixed film |
| Dilute gas second virial | `fchem screen virial` | Rigid N₂ and H₂ pair integrals, numerical Boyle temperature and model controls |
| Final fusion at fixed pressure | `fchem screen fusion` | Possible final crystals, temperature and molar heat ranges from phase functions or cell energies |
| First and last melt of a mixture | `fchem screen liquidus` | Choose whole mole portions and bound first melt, last melt and phase amounts for 2–16 ideal components or a binary regular liquid |
| Mixing two phase-change materials | `fchem meso melt-window` | Equilibrium heat between two temperatures, pure crystals and an ideal liquid, with separate capsules as a control |
| Weighing a charge against several heat targets | `fchem meso melt-recipes` | All whole-step settings covering each heating minimum throughout both weighing errors |
| Heat that one layer takes up from skin | `touch`, `fchem meso touch` | One layer with a melting range, complete heating scan or fixed binary recipe. Constant skin temperature and contact resistance, insulated back and estimated numerical error |
| Probability that a coated part has failed by a given time | `coating_crossing`, `fchem durability crossing` | From inspected shares or histories; exact value or bounds, first, terminal or lasting failure; no sampling error, no service life |
| Conductivity, thermal contact and cellular scaling | `thermal`, `foam_thermal`, `j0_thermal` | Each member preserves its declared regime and refuses unsupported extrapolation |
| Population recharge and chronological memory | `recharge`, `recharge_history`, `j0_recharge` | Nucleation, finite growth, slow tails and prescribed thermal stages; no invented capsule-integrity estimate |
| Population crystallization with thermal feedback | `coupled_recharge`, `pcm_coupled::coupled_recharge` | Experimental common-temperature subset with instantaneous or sourced finite linear growth; separate nucleation/growth states, retained cohorts across bath changes, sourced exotherm and sensible capacity, finite bath conductance and numerical energy audit |
| Recharge against a warming finite receiver | `finite_bath_recharge`, `pcm_coupled::coupled_recharge_finite_bath` | One sourced constant-capacity receiver retained across contact stages; specimen/receiver temperatures and separate energy ledgers evolve together; sub-ulp receiver changes remain visible |
| Recipe-bound coupled recharge and next-melt capacity | `recipe_coupled_recharge`, `pcm_coupled_inventory::PcmRecipeThermalInventory` | Prescribed or retained finite receiver; separate crystallization/melting DSC records; original recipe/weighing supports, conserved core exotherm, whole-article sensible capacity and independently allocated next-melt capacity; bound checkpoint continuation |
| Recipe-bound available PCM melting capacity | `recipe_foam_recharge`, `j0_foam_recharge`, `pcm_inventory::BoundPcmRecharge` | User recipes, sourced population/stage cards, full formulation/capsule/DSC binding, total J and J/g final article, and original inventory retained across stages |
| Species-resolved film release through depletion | `migration --model finite-slab`, `j0_network_migration --model finite-slab` | Constant mutual diffusion, one absorbing face and one sealed face, conserved bin inventories and constrained uncertainty |
| User recipe to network, mobile inventory and film release | `recipe_network_migration`, `fchem migrate recipe` | Original physical batch and recipe/route identities; optional sourced random-scission state, explicit precursor maps, excluded-slot mobile/immobile accounting, supported mutual diffusion and shared sol uncertainty |
| User recipe to finite film profiles and contacting receivers | `recipe_film_migration`, `fchem migrate recipe-history` | Same original recipe/network/scission inventory; explicit selected profiles, both face boundaries, finite partition receivers and new external ingress; original support/source declarations cannot be overwritten |
| Recipe-derived cleaner, wash, drying and renewed exposure histories | `recipe_film_history`, `fchem migrate recipe-history` | Original recipe and actual finite-film state retained; explicit receiver, boundary, temperature and D/Gamma phase changes; removed/retired/introduced mass closes on one ledger and advances share one attempt budget |
| Wetting, receiver changes and subsequent drying | `film_history` with `--change-boundary` blocks | Actual film profile and flux history retained; retired liquid/sink/vapour material and introduced receiver charges close separately on both faces |
| Temperature cycles with the same contacting receivers | `film_history` with `--change-conditions` blocks | Imposed uniform temperature and sourced K/h changes preserve live amounts; complete face/species declarations, original constant-D domain and explicit fixed-geometry premise |
| Temperature histories with independently sourced diffusion phases | `film_history` with `--change-transport` blocks | New D/Gamma supports and explicit selections, both retained faces, whole-trajectory domain checks, unchanged physical inventory and cumulative ledgers |
| Reactive migrant histories from a file or stdin | `migrant_ledger --input PATH|-` | Exact molar reactions and binding, six free reservoirs plus bound groups, one water inventory, explicit laws/reversibility, separate persistent damage and full JSON-lines balances |
| Reaction checkpoint to molecular film transport | `migrant_film --ledger PATH|- --transport PATH|-` | Exact checkpoint binding, neutral molecular diffusion in mol, finite receivers, explicitly retained material and numerical species/element/isotope balances |
| Reacted molecular profiles through extraction, carrier replacement and drying | `migrant_film` with an ordered `history` tail | Current profiles and the shared water inventory continue; removed and retired material stay accounted, new charges are explicit, and original reaction receipts and damage remain unchanged |
| Booked bond loss to surviving network statistics | `migrant_ledger` with explicit `network` and `bond-population` declarations | One bound group per initially formed A–B edge, uniform independent deletion, exact census binding, original-precursor sol/strand statistics and reverse-gel threshold |
| Booked cleavage to damaged-state permanent shear | `migrant_ledger` with `plateau` cards/queries | Checkpoint-bound dry reference, measured Tg and applicability, existing affine/phantom network mechanics, optional explicitly mapped retained mass; no automatic lifetime or tack |

`network --help` describes the entanglement declarations; the network
[contract](fchem-rung-network/CONTRACT.md#trapped-entanglements-and-relaxing-response)
states the equations and reference-volume requirements. The meso
[contract](fchem-rung-meso/CONTRACT.md) describes each thermal and recharge model.
The built-in journeys are illustrative or explicitly synthetic controls, not
acquired measurements or qualified recipes.

The [coupled recharge guide](../docs/implementation/COUPLED_RECHARGE.md) supplies
an explicit synthetic recalescence and cooling history. This stages part of the
M3 thermal-feedback research lane without opening its schedule or admission
gates. Its crystallization exotherm is a separately sourced input; the existing
recipe-bound melting capacity is not silently reused as released heat.
The [recipe finite-receiver guide](../docs/implementation/RECIPE_FINITE_BATH_RECHARGE.md)
connects that conserved inventory to an evolving thermal receiver, including
jointly weighed articles and counted observations.

## Reactive migrant histories

Run a user-authored inventory and ordered transitions with the staged durability
command. For example, this declared hydrolysis control consumes 0.2 mmol of
ester and water, then transfers 0.05 mmol of the acid product to a wipe:

```sh
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-durability \
  --example migrant_ledger -- \
  --input annex/fchem-durability/examples/inputs/hydrolysis.ledger
```

The [input guide](fchem-durability/examples/README.md) documents the file/stdin
format and includes cleaner extraction followed by drying, reversible network
binding, and all six mobile reservoirs. Each JSON line preserves the declared
sources, laws, direction, exact extent and resulting inventory; the final record
includes separate transfer/binding/reaction balance rows and persistent residue.
Extents are supplied inputs, not predicted kinetics. The [durability contract](fchem-durability/CONTRACT.md)
states the conservation rules, limits and remaining coupling/admission work.

The [molar exposure-history guide](../docs/implementation/MOLAR_FILM_HISTORY.md)
connects that exact checkpoint to successive extraction and drying stages.
Its synthetic example preserves the evolving film profile while changing the
contacting environment. Carrier replacement adds none of the tracked molecules;
a fresh charge of tracked water requires an explicit new boundary declaration.

An optional network declaration connects the booked loss of explicitly mapped
initial A–B bonds to the existing scission solver. The
`network-scission.ledger` example follows two hydrolysis extents through the
conditional reverse-gel point while retaining water and all reaction products.
It requires an exact initial bond census and an explicit uniform-independent
deletion premise. Precursor-internal or pendant cleavage, binding, repair and
unclassified changes to the mapped network refuse. Network sol shares retain
the original precursor mass basis; they do not establish actual extractables.

## Shared recipe and process adapters

`support/formulation/` keeps the example grammar connected to the current
`FormulationSpec`, PU, foam and DSC APIs. A formulation identity is always computed
from the current typed recipe; opaque grades never stand in for molecular water.
Unsupported partial nonvolatile fractions and legacy inline polymer moments refuse
instead of silently changing the recipe.

Detailed process declarations now bind to the core version-2 `ProcessRoute`:
mixing duration/speed, foam pressure/duration, cut dimensions, explicit package
inputs, exact split fractions, consume-once merges and environmental setpoint
knots all contribute to the route and candidate identities. `DeclaredRoute`
retains its separate transcript identity too. Whole-feed application and cure
routes that already had a complete version-1 encoding keep those original bytes.
These records specify commanded actions and material flow; they do not establish
that a batch executed the route or predict its achieved state.
