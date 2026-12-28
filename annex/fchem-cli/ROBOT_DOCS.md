# `fchem` for programs

`fchem robot-docs` prints this page, and `fchem robot-docs VERB` prints one section. The page is generated from the verb
table, the schemas in `schemas/` and the output of the examples. `tests/robot_docs.rs` fails when it is out of date.

- **Output:** one line of JSON (`fchem.cli-envelope.v1`) unless standard output is a terminal. `--format json` and
  `--format table` choose. The answer is in `payload`.
- **Long commands:** `fchem --args FILE` takes a command, or a part of one, from a text file with comments. The answer holds
  the full command. `annex/fchem-cli/examples/cases/` has five such files. For your own recipe file `fchem draft
  VERB RECIPE [--batch-g GRAMS]` prints one with a `?` for each missing number; `--batch-g GRAMS` is required for
  parts (`pphp`) recipes (for example, `fchem draft meso foam crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml --batch-g 900`).
  VERB is `migrate recipe`, `migrate recipe-history`, `meso foam` or `meso foam-coupled-recharge`.
- **Schema:** `fchem --schema VERB` prints the JSON Schema of that verb's results. `fchem --schema` prints the part that
  all verbs share.
- **Exit codes:** 0 is a result, 1 a usage or file error, 2 a refusal with a reason, and 3 a run over its limits.
- **Refusals:** `refusal.code` is stable. `refusal.what` says why and `refusal.fix` says what would help. A verb returns no
  code that its section does not list. The list covers all the code that the verb calls, so some codes may never occur.
  `fchem explain CODE` quotes the catalogue.
- **Claim classes:** `NoClaim` is exact bookkeeping or stored metadata. `Estimated` is the output of a model. No result of
  this build is admitted, so none is `Verified` or `Validated`.
- **Examples:** they run from the repository root and show the table. The JSON also has the inputs, digests and
  derivations.

## `fchem formula parse`

Read a formula and list its atoms and charge.

```text
fchem formula parse FORMULA
```

- **Claim class:** `NoClaim`
- **Regime:** composition bookkeeping over element symbols, isotope labels and charge
- **Uncertainty:** none: exact integer and rational arithmetic
- **Reads:** its arguments only
- **Payload:** `schema`, `ok`, `canonical`, `atoms`, `charge`, `scope`, `authority`, `colour`, `grants`, `limitations`
- **Refuses with:** `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-OVERFLOW`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem formula parse 'CuSO4·5H2O'
fchem formula parse
NoClaim | not admitted | annex:fchem

Passport: declared nothing | form none | domain not-applicable | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}

Regime: composition bookkeeping over element symbols, isotope labels and charge
Uncertainty: none: exact integer and rational arithmetic

canonical  H10O9SCu
charge     0

atoms
  symbol  isotope    count
  H       not given  10
  O       not given  9
  S       not given  1
  Cu      not given  1

scope
  - composition identity only

limitations
  - Equal composition does not establish equal molecular structure or a physical species identity.
  - Isotope labels are syntactic; no nuclide existence or mass is inferred.
```

## `fchem formula reaction`

Check that signed coefficients conserve atoms and charge.

```text
fchem formula reaction COEFFICIENT FORMULA [COEFFICIENT FORMULA ...]
```

- **Claim class:** `NoClaim`
- **Regime:** composition bookkeeping over element symbols, isotope labels and charge
- **Uncertainty:** none: exact integer and rational arithmetic
- **Reads:** its arguments only
- **Payload:** `schema`, `ok`, `certificate`, `scope`, `authority`, `colour`, `grants`, `limitations`
- **Refuses with:** `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-OVERFLOW`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem formula reaction -2 H2 -1 O2 2 H2O
fchem formula reaction
NoClaim | not admitted | annex:fchem

Passport: declared nothing | form none | domain not-applicable | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}

Regime: composition bookkeeping over element symbols, isotope labels and charge
Uncertainty: none: exact integer and rational arithmetic

scope
  - element and charge conservation only

limitations
  - A bookkeeping certificate does not establish kinetics, thermodynamics, physical feasibility or molecular identity.
  - Isomers are indistinguishable by composition in this calculation; isotope-bearing reactions are refused.

The JSON output (--format json) has more detail, also on: certificate
```

## `fchem formula balance`

Find the unique whole-number coefficients of a reaction.

```text
fchem formula balance REACTANT ... --to PRODUCT ...
```

- **Claim class:** `NoClaim`
- **Regime:** composition bookkeeping over element symbols, isotope labels and charge
- **Uncertainty:** none: exact integer and rational arithmetic
- **Reads:** its arguments only
- **Payload:** `schema`, `ok`, `reactants`, `products`, `distinct_isotope_labels`, `certificate`, `scope`, `authority`, `colour`, `grants`, `limitations`
- **Refuses with:** `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem formula balance C3H8 O2 --to CO2 H2O
fchem formula balance
NoClaim | not admitted | annex:fchem

Passport: declared nothing | form none | domain not-applicable | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}

Regime: composition bookkeeping over element symbols, isotope labels and charge
Uncertainty: none: exact integer and rational arithmetic

distinct_isotope_labels  0

reactants
  canonical  coefficient
  H8C3       1
  O2         5

products
  canonical  coefficient
  CO2        3
  H2O        4

scope
  - element and charge conservation only

limitations
  - Coefficients are the unique strictly positive primitive integers on the declared sides; ambiguous reactions are refused.
  - A bookkeeping certificate does not establish kinetics, thermodynamics, physical feasibility or molecular identity.
  - Isotope labels are conserved as declared; no nuclide existence, isotope mass or physical isotope distribution is inferred.

The JSON output (--format json) has more detail, also on: certificate
```

## `fchem structure inspect`

Formula, molar mass and reactive groups of a SMILES, with the numbers of the pure compound for a recipe.

```text
fchem structure inspect SMILES [--count SMARTS ...]
```

- **Claim class:** `NoClaim`
- **Regime:** graph bookkeeping under the aromaticity, hydrogen and pattern conventions of fchem-molgraph, and PU-CONV-1 for the numbers of a recipe
- **Uncertainty:** the range of the standard atomic weights, carried through by exact interval arithmetic
- **Reads:** its arguments only
- **Payload:** `schema`, `canonical_smiles`, `molecule`, `formula`, `charge`, `molar_mass`, `mass_basis`, `groups`, `heavy_atoms`, `separate_parts`, `ring_sizes`, `stereo_stated`, `stereo_open`, `limitations`
- **Refuses with:** `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-ISOTOPE-CONVENTION`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-GRAPH-SIZE-CAP`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-IO-SMARTS-UNSUPPORTED`, `FCHEM-IO-SMILES-STEREO-AMBIG`, `FCHEM-IO-SMILES-SYNTAX`, `FCHEM-IO-SMILES-VALENCE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem structure inspect O=C=NCCCCCCN=C=O
fchem structure inspect
NoClaim | not admitted | annex:fchem

Passport: declared nothing | form none | domain not-applicable | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}

Regime: graph bookkeeping under the aromaticity, hydrogen and pattern conventions of fchem-molgraph, and PU-CONV-1 for the numbers of a recipe
Uncertainty: the range of the standard atomic weights, carried through by exact interval arithmetic

canonical_smiles  C(=NCCCCCCN=C=O)=O
formula           C8H12N2O2
charge            0
molar_mass        168.1817 to 168.2043 g/mol
mass_basis        standard atomic weights
heavy_atoms       12
separate_parts    1
ring_sizes        none
stereo_stated     0
stereo_open       0

groups
  group       count  equivalent_mass          recipe_field  recipe_value                     pattern
  isocyanate  2      84.0908 to 84.1022 g/eq  nco_pct       49.9595 to 49.9662 mass percent  [NX2]=[CX2]=[OX1]

limitations
  - This describes the structure as written. It does not say that a substance exists, is pure or is in a bottle.
  - The numbers for a recipe are those of the pure compound. For a commercial lot use its certificate.
  - Only the patterns shown are counted. Silanols, oximes, amidines, amino groups beside a C=N in a ring of five such as in 2-aminothiazole, anhydrides and ionised groups are not, although some of them react with isocyanate or base.
  - An eq_weight is for isocyanate: each nitrogen that has hydrogen counts once. An epoxy resin uses every hydrogen on nitrogen, so its hydrogen equivalent weight is lower.
  - Alcohols, phenols, thiols and amines react with isocyanate at very different rates.
  - count is the number of different sets of atoms that match the pattern, so overlapping groups each count.
  - stereo_open counts centers with four neighbours and C=C or C=N bonds that the structure leaves open. It does not see sulfoxides, phosphines and allenes, and in a cage it can count centers that have no other form.

The JSON output (--format json) has more detail, also on: molecule, groups (part)
```

## `fchem polymer inspect`

Read the repeat units, attachment sites and stated end groups of one polymer string.

```text
fchem polymer inspect bigsmiles|psmiles TEXT
```

- **Claim class:** `NoClaim`
- **Regime:** one BigSMILES object with explicit terminals or one PSMILES repeat unit with two sites
- **Uncertainty:** the graphs as read, with no claim about the material in a sample
- **Reads:** its arguments only
- **Payload:** `schema`, `notation`, `terminals`, `fragments`, `limitations`
- **Refuses with:** `FCHEM-IO-BIGSMILES-DESC`, `FCHEM-IO-GRAPH-SIZE-CAP`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-IO-SMILES-STEREO-AMBIG`, `FCHEM-IO-SMILES-SYNTAX`, `FCHEM-IO-SMILES-VALENCE`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem polymer inspect bigsmiles '{[][<]CCO[>];[<]C,[>]O[]}'
fchem polymer inspect
NoClaim | not admitted | annex:fchem

Passport: declared nothing | form none | domain not-applicable | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}

Regime: one BigSMILES object with explicit terminals or one PSMILES repeat unit with two sites
Uncertainty: the graphs as read, with no claim about the material in a sample

notation         bigsmiles
terminals.left   []
terminals.right  []

fragments
  role    graph      components  site_count
  repeat  [<]CCO[>]  1           2
  end     [<]C       1           1
  end     [>]O       1           1

limitations
  - [] has no outside bond. End groups include outer fragments and are listed once per typed key. With no end rows the end groups are unstated.
  - [$] joins [$] and [<] joins [>]. Site and atom positions count atoms and descriptors together from 1 in each displayed graph.
  - Each typed key in JSON identifies one graph with its site types. The list gives no sequence, proportions, chain architecture, molar-mass distribution or material properties.

The JSON output (--format json) has more detail, also on: fragments (part)
```

## `fchem polymer mwd`

Number and weight averages and strict low-mass fractions in a GPC trace, with a comparison across all cutoffs.

```text
fchem polymer mwd FILE|- [--below-g-mol MASS] [--against FILE|-]
```

- **Claim class:** `NoClaim`
- **Regime:** discrete molar masses in g/mol and relative amounts by number or weight
- **Uncertainty:** exact arithmetic on the supplied slices, without instrument or calibration uncertainty
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** `schema`, `ok`, `basis`, `calibration`, `slices`, `mn`, `mw`, `dispersity`, `unit`, `below` (sometimes), `comparison` (sometimes)
- **Refuses with:** `FCHEM-IO-MWD-INVALID`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-OVERFLOW`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem polymer mwd annex/fchem-cli/examples/inputs/oligomer.gpc --below-g-mol 200
fchem polymer mwd
NoClaim | not admitted | annex:fchem

Passport: declared nothing | form none | domain not-applicable | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}

Regime: discrete molar masses in g/mol and relative amounts by number or weight
Uncertainty: exact arithmetic on the supplied slices, without instrument or calibration uncertainty

basis                  number
calibration            polystyrene
slices                 2
unit                   g/mol
mn                     150
mw                     ≈166.667
dispersity             ≈1.11111
below.cutoff_g_mol     200
below.number_fraction  0.5
below.mass_fraction    ≈0.333333

The JSON output (--format json) has more detail.
```

## `fchem polymer uptake`

Check late mass changes after a humidity step and optionally bound one diffusivity for the entire film record.

```text
fchem polymer uptake FILE|- [--fit]
```

- **Claim class:** `Estimated`
- **Regime:** for the fit, water alone in a fixed uniform film with constant surface concentration and polymer-frame Fick mutual diffusion
- **Uncertainty:** independent reading ranges and one thickness range. No allowance for errors in the model
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** The help for this command: `schema`; `schema`, `origin`, `specimen`, `source`, `temperature_k`, `initial_rh`, `final_rh`, `thickness_um`, `exposed_faces`, `readings`, `change_mg`, `late_start_s`, `late_intervals`, `max_abs_rate_mg_s`, `worst_abs_rate_mg_s`, `meets_rate_limit`, `reading`, `equilibrium`, `model`, `fit`, `limits`
- **Payload of a refusal:** `schema`, `origin`, `specimen`, `source`, `temperature_k`, `initial_rh`, `final_rh`, `thickness_um`, `exposed_faces`, `readings`, `change_mg`, `late_start_s`, `late_intervals`, `max_abs_rate_mg_s`, `worst_abs_rate_mg_s`, `meets_rate_limit`, `reading`, `equilibrium`, `model`, `fit`, `limits`
- **Refuses with:** `FCHEM-CLM-BOUND-UNPROVEN`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-NOT-EQUILIBRATED`, `FCHEM-RUNG-DIFFUSION-KIND`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem polymer uptake annex/fchem-cli/examples/inputs/humidity-step.mass --fit
fchem polymer uptake
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain not-checked | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{water-vapour-step}
What would help: lab.sheet PROT-SORP-01

Regime: for the fit, water alone in a fixed uniform film with constant surface concentration and polymer-frame Fick mutual diffusion
Uncertainty: independent reading ranges and one thickness range. No allowance for errors in the model

specimen                  invented clear film on an impermeable support
origin                    synthetic
temperature_k             298.15
initial_rh                0
final_rh                  0.75
change_mg                 3.992997 to 4.006997
late_intervals            2
worst_abs_rate_mg_s       ≈6.74833e-7
max_abs_rate_mg_s         0.000002
reading                   Every late interval meets the stated rate limit. This alone cannot establish the final mass.
fit.apparent_mutual_m2_s  ≈9.9613e-13 to ≈1.00388e-12 m^2/s
fit.scope                 Apparent Fick mutual diffusivity over the entire step, polymer frame, mass per current volume. Outer bounds can include gaps. No self diffusivity, isotherm, swelling or chemical inference.

readings
  time_s  mass_mg
  0       99.995 to 100.005
  25      100.223676 to 100.227676
  100     100.449352 to 100.453352
  625     101.126379 to 101.130379
  2500    102.246934 to 102.250934
  10000   103.723039 to 103.727039
  20000   103.974682 to 103.978682
  36000   103.99755 to 104.00155
  44000   103.997937 to 104.001937
  50000   103.997986 to 104.001986
  56000   103.997997 to 104.001997

limits
  - The masses refer to the corrected film. A change in mass alone does not identify water. Neither material identity nor the measurement errors have been independently checked.

The JSON output (--format json) has more detail, also on: source, thickness_um, exposed_faces, readings (part), late_start_s, meets_rate_limit, equilibrium, model, fit (part)
```

## `fchem polymer solution`

Check whether a solvent and the chain lengths in a GPC trace can lower their energy by separating.

```text
fchem polymer solution FILE|- --segment-g-mol MASS --solvent-segments N --polymer-volume PHI --chi LOW[..HIGH] [--locate-limit WIDTH | --phases] --source TEXT
```

- **Claim class:** `Estimated`
- **Regime:** uncrosslinked chains of one chemistry with equal specific volume and a single solvent
- **Uncertainty:** the full stated interaction range, with fixed chain masses and amounts and no model or calibration error estimate
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** `schema`, `verdict`, `fixed_shape`, `local_curvature`, `spinodal_chi`, `fixed_shape_spinodal_chi`, `feed`, `chains`, `trial`, `limitations`; limit: `schema`, `verdict`, `stable_through_chi`, `splits_from_chi`, `requested_width`, `spinodal_chi`, `bisections`, `boxes_checked`, `feed`, `chains`, `trial`, `limitations`; phases: `schema`, `verdict`, `fixed_shape`, `local_curvature`, `spinodal_chi`, `fixed_shape_spinodal_chi`, `feed`, `chains`, `trial`, `limitations`, `phases`
- **Refuses with:** `FCHEM-CLM-BOUND-UNPROVEN`, `FCHEM-IO-MWD-INVALID`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-OVERFLOW`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem polymer solution annex/fchem-cli/examples/inputs/two-chains.gpc --segment-g-mol 100 --solvent-segments 1 --polymer-volume 0.01 --chi 2.1 --source 'invented solution'
fchem polymer solution
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain not-checked | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{flory-huggins}
What would help: no step is known (NoKnownIdentifyingAction)

Regime: uncrosslinked chains of one chemistry with equal specific volume and a single solvent
Uncertainty: the full stated interaction range, with fixed chain masses and amounts and no model or calibration error estimate

verdict                   stable
fixed_shape               stable
feed.polymer_volume       0.01
feed.chi                  2.1
local_curvature           positive
spinodal_chi              ≈18.3622
fixed_shape_spinodal_chi  ≈20.5051

chains
  mass_g_mol  volume  mode_share
  100         0.001   ≈0.0357143
  300         0.009   ≈0.964286

limitations
  - Only the stated Flory-Huggins model at the supplied conditions. The calibration label cannot establish absolute chain masses or the interaction.
  - mode_share is the share of a small increase in polymer volume in the direction of least curvature. Positive curvature alone cannot establish global stability.
  - A trial lowers the energy relative to the feed tangent. Its composition gives neither the final phases nor their amounts.

The JSON output (--format json) has more detail, also on: feed (part), chains (part)
```

## `fchem formulate pu`

Isocyanate dose for a polyurethane recipe given on the command line.

```text
fchem formulate pu --polyol NAME GRAMS OH_LO OH_HI ... --water GRAMS --nco LO HI --index INDEX
```

- **Claim class:** `NoClaim`
- **Regime:** equivalent and mass bookkeeping under the conventions the payload names
- **Uncertainty:** declared input ranges, carried through by exact interval arithmetic
- **Reads:** its arguments only
- **Payload:** `schema`, `ok`, `scope`, `authority`, `origin`, `basis`, `acid_convention`, `water_accounting`, `convention`, `quantities`, `receipts`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem formulate pu --polyol diol 70 108 116 --polyol triol 10 320 340 --water 0.06 --nco 21.5 22.1 --index 105
fchem formulate pu
NoClaim | not admitted | annex:fchem

Passport: declared nothing | form none | domain not-applicable | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}

Regime: equivalent and mass bookkeeping under the conventions the payload names
Uncertainty: declared input ranges, carried through by exact interval arithmetic

origin                                 computed
basis                                  commanded grams; pphp evaluated on a 100 g polyol batch
acid_convention                        excluded_declared
water_accounting                       explicitly_declared
quantities.hydroxyl_equivalents        ≈0.191783 to ≈0.205329 eq
quantities.water_equivalents           ≈0.00666112 eq
quantities.additional_equivalents      0 eq
quantities.acid_equivalents            0 eq
quantities.total_active_h_equivalents  ≈0.198444 to ≈0.21199 eq
quantities.required_nco_equivalents    ≈0.208367 to ≈0.22259 eq
quantities.nco_equivalent_weight       ≈190.122 to ≈195.428 g/eq
quantities.required_isocyanate_mass    ≈39.6151 to ≈43.5003 g

scope
  - conditional arithmetic

The JSON output (--format json) has more detail, also on: convention, receipts
```

## `fchem formulate recipe`

Compile a recipe file: how much of each ingredient, the balances and the index range it can reach.

```text
fchem formulate recipe FILE|- [--batch-g GRAMS]
```

- **Claim class:** `NoClaim`
- **Regime:** equivalent and mass bookkeeping under the conventions the payload names
- **Uncertainty:** declared input ranges, carried through by exact interval arithmetic
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** `schema`, `ok`, `origin`, `scope`, `authority`, `admitted`, `input`, `formulation_id`, `entry_basis`, `slots`, `batch` (sometimes), `bases`, `basis_steps`, `route`, `candidate_design_id`, `target_index`, `balance_nominal`, `balance_range`, `achieved_index_nominal`, `achieved_index_range`, `compilation_receipts`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DATA-COMPOSITION-ENCLOSURE`, `FCHEM-DATA-MARGINAL-COMPOSITION`, `FCHEM-GYM-WITNESS-SCOPE`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-ID-UNKNOWN-COMPOSITION`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-GRAPH-SIZE-CAP`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-IO-SMILES-STEREO-AMBIG`, `FCHEM-IO-SMILES-SYNTAX`, `FCHEM-IO-SMILES-VALENCE`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-TAIL-UNBOUNDED`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem formulate recipe crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml
fchem formulate recipe
NoClaim | not admitted | annex:fchem

Passport: declared nothing | form none | domain not-applicable | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}

Regime: equivalent and mass bookkeeping under the conventions the payload names
Uncertainty: declared input ranges, carried through by exact interval arithmetic

slots
  name            commanded_amount.value  commanded_amount.unit  package  role         commanded_amount.mode
  catalyst        0.05                    g                      A        catalyst     exact_command
  hdi_trimer      ≈41.531                 g                      B        isocyanate   from_index_at_labelled_nominals
  polyester_diol  70                      g                      A        polyol       exact_command
  solvent         40                      g                      A        solvent      exact_command
  triol           10                      g                      A        crosslinker  exact_command
  water           0.06                    g                      A        water        exact_command

target_index.value                                   105
target_index.count_water                             yes
target_index.count_acids                             no
achieved_index_nominal.quantity                      105 index
achieved_index_range.quantity                        ≈100.247 to ≈110.078 index
balance_range.acid_convention                        excluded_declared
balance_range.quantities.hydroxyl_equivalents        ≈0.191783 to ≈0.205329 eq
balance_range.quantities.water_equivalents           ≈0.00666112 eq
balance_range.quantities.additional_equivalents      0 eq
balance_range.quantities.acid_equivalents            0 eq
balance_range.quantities.total_active_h_equivalents  ≈0.198444 to ≈0.21199 eq
balance_range.quantities.required_nco_equivalents    ≈0.208367 to ≈0.22259 eq
balance_range.quantities.nco_equivalent_weight       ≈190.122 to ≈195.428 g/eq
balance_range.quantities.required_isocyanate_mass    ≈39.6151 to ≈43.5003 g
bases.feed.total                                     ≈161.641
bases.feed.amount_unit                               g
bases.feed.fractions.catalyst                        ≈0.000309328
bases.feed.fractions.hdi_trimer                      ≈0.256933
bases.feed.fractions.polyester_diol                  ≈0.433059
bases.feed.fractions.solvent                         ≈0.247462
bases.feed.fractions.triol                           ≈0.0618655
bases.feed.fractions.water                           ≈0.000371193
bases.package-A.total                                120.11
bases.package-A.amount_unit                          g
bases.package-A.fractions.catalyst                   ≈0.000416285
bases.package-A.fractions.polyester_diol             ≈0.582799
bases.package-A.fractions.solvent                    ≈0.333028
bases.package-A.fractions.triol                      ≈0.083257
bases.package-A.fractions.water                      ≈0.000499542
bases.package-B.total                                ≈41.531
bases.package-B.amount_unit                          g
bases.package-B.fractions.hdi_trimer                 1
bases.solids.total                                   ≈121.641
bases.solids.amount_unit                             g
bases.solids.fractions.catalyst                      ≈0.000411046
bases.solids.fractions.hdi_trimer                    ≈0.341423
bases.solids.fractions.polyester_diol                ≈0.575464
bases.solids.fractions.triol                         ≈0.0822091
bases.solids.fractions.water                         ≈0.000493255

scope
  - conditional arithmetic

The JSON output (--format json) has more detail, also on: origin, admitted, input, formulation_id, entry_basis, slots (part), basis_steps, route, candidate_design_id, balance_nominal, balance_range (part), compilation_receipts
```

## `fchem formulate weighed`

Check one weighed batch against its recipe.

```text
fchem formulate weighed RECIPE RECORD [--check-command] [--check-co2] [options]
```

- **Claim class:** `NoClaim`
- **Regime:** equivalent and mass bookkeeping under the conventions the payload names
- **Uncertainty:** declared input ranges, carried through by exact interval arithmetic
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** one weighing: `schema`, `ok`, `admitted`, `basis`, `origin`, `source`, `formulation_id`, `recipe_blake3`, `weighing_record_blake3`, `calibration`, `support`, `method`, `residual_gap`, `corrected_total`, `normalization`, `slots`, `pu` (sometimes), `article` (sometimes), `co2_check` (sometimes), `command_match` (sometimes); a counted sample: `source`, `counts`, `sample`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DATA-COMPOSITION-ENCLOSURE`, `FCHEM-DATA-MARGINAL-COMPOSITION`, `FCHEM-GYM-WITNESS-SCOPE`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-ID-UNKNOWN-COMPOSITION`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-GRAPH-SIZE-CAP`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-IO-SMILES-STEREO-AMBIG`, `FCHEM-IO-SMILES-SYNTAX`, `FCHEM-IO-SMILES-VALENCE`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-TAIL-UNBOUNDED`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem formulate weighed crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml crates/fchem-formulation/tests/data/weighings/illustrative-2k-pu-a.toml --check-command --check-co2
fchem formulate weighed
NoClaim | not admitted | annex:fchem

Passport: declared nothing | form none | domain not-applicable | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}

Regime: equivalent and mass bookkeeping under the conventions the payload names
Uncertainty: declared input ranges, carried through by exact interval arithmetic

admitted                                          no
basis                                             dispensed-feed
origin                                            illustrative
source                                            illustrative coating batch A
calibration.source                                illustrative common balance
calibration.scale                                 0.99 to 1.01
calibration.offset                                -0.01 to 0.01 g
support                                           one shared scale and offset; box of net indications
method                                            exact-monotone-ratio-extrema
residual_gap                                      0
corrected_total                                   159.5379 to 163.6901 g
normalization.class                               AffineOverPositiveAffine
normalization.offset_over_scale                   ≈-0.010101 to ≈0.010101 g
normalization.total_over_scale_min_g              ≈161.149
pu.method                                         shared-calibration-linear-fractional-extrema
pu.convention                                     PU-CONV-1
pu.programmed_mass_index                          ≈100.247 to ≈110.078 index
pu.achieved_index                                 ≈99.013 to ≈111.335 index
pu.active_h_lower_bound_eq                        ≈0.194518
pu.residual_gap                                   0
article.basis                                     whole-finished-article
article.admitted                                  no
article.method                                    shared-calibration-loss-and-retention-extrema
article.residual_gap                              0
article.source                                    illustrative whole coating after conditioning
article.feed_source                               illustrative coating batch A
article.calibration_source                        illustrative common balance
article.indicated                                 124 to 126 g
article.corrected_mass                            122.75 to 127.27 g
article.unassigned_net_loss                       34.8079 to 38.4401 g
article.remainder_fraction_projection             ≈0.917989 to ≈0.921186
co2_check.model_status                            Estimated
co2_check.admitted                                no
co2_check.used_in_prediction                      no
co2_check.assumption                              PU-CONV-1, two NCO per water, water first, unrestricted escape
co2_check.status                                  water-co2-alone-insufficient
co2_check.excess_loss_lower_g                     ≈34.6872
co2_check.net_loss_g                              34.8079
co2_check.co2_ceiling_g                           ≈0.12068
co2_check.max_water_extent_mol                    ≈0.00274216
co2_check.scale                                   0.99
co2_check.offset_g                                -0.01
co2_check.water_g                                 0.0494
co2_check.residual_water_upper_g                  0
co2_check.isocyanate_g                            40.976
command_match.all_slots_individually_compatible   yes
command_match.status                              compatible
command_match.feasible_scale                      1
command_match.witness.scale                       1
command_match.witness.offset_g                    0
command_match.witness.indicated_g.catalyst        0.05
command_match.witness.indicated_g.hdi_trimer      ≈41.531
command_match.witness.indicated_g.polyester_diol  70
command_match.witness.indicated_g.solvent         40
command_match.witness.indicated_g.triol           10
command_match.witness.indicated_g.water           0.06

normalization.groups
  group      members                                             feed_fraction           residual_gap
  package-A  catalyst, polyester_diol, solvent, triol, water     ≈0.742237 to ≈0.744178  0
  package-B  hdi_trimer                                          ≈0.255822 to ≈0.257763  0
  solids     catalyst, hdi_trimer, polyester_diol, triol, water  ≈0.751534 to ≈0.753444  0

slots
  slot            programmed_g  indicated       fraction_projection
  catalyst        0.05          0.05 g          ≈0.000246367 to ≈0.000372672
  hdi_trimer      ≈41.531       41.4 to 41.6 g  ≈0.255822 to ≈0.257763
  polyester_diol  70            69.9 to 70.1 g  ≈0.431889 to ≈0.434398
  solvent         40            39.9 to 40.1 g  ≈0.246556 to ≈0.248466
  triol           10            9.9 to 10.1 g   ≈0.0611433 to ≈0.0626126
  water           0.06          0.06 g          ≈0.000308115 to ≈0.000434679

article.retained
  slot      retention_source                fraction_projection
  catalyst  assume all catalyst retained    ≈0.000316684 to ≈0.000484646
  triol     assume all triol mass retained  ≈0.0784976 to ≈0.0815264

command_match.projections
  slot            corrected           contains_programmed
  catalyst        0.0395 to 0.0605 g  yes
  hdi_trimer      40.976 to 42.026 g  yes
  polyester_diol  69.191 to 70.811 g  yes
  solvent         39.491 to 40.511 g  yes
  triol           9.791 to 10.211 g   yes
  water           0.0494 to 0.0706 g  yes

command_match.scope
  - exact programmed feed masses under one shared calibration

The JSON output (--format json) has more detail, also on: formulation_id, recipe_blake3, weighing_record_blake3
```

## `fchem formulate limits`

Decide whether any recipe meets linear limits, give exact ranges or extrema, or certify an irreducible conflict.

```text
fchem formulate limits FILE|- [--lowest NAME | --highest NAME]
```

- **Claim class:** `NoClaim`
- **Regime:** linear mass-fraction shares, averages per gram, and ratios with strictly positive denominator sums; no claim that any recipe mixes, cures, stays stable, or performs in service
- **Uncertainty:** none from the file, whose numbers count as exact; ranges are exact, or rounded outwards if the certificate says rounded_bounds, and fchem-admit checks them
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** feasible: `schema`, `ok`, `status`, `scope`, `recipe`, `extremum` (sometimes), `ingredient_ranges`, `amount_ranges`, `ratio_ranges`, `certificate`, `notes`; infeasible: `schema`, `ok`, `status`, `scope`, `conflicts`, `certificate`, `notes`
- **Refuses with:** `FCHEM-CLM-VERIFIER-DENY`, `FCHEM-GYM-WITNESS-SCOPE`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-OVERFLOW`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem formulate limits annex/fchem-cli/examples/inputs/foam-limits.toml
fchem formulate limits
NoClaim | not admitted | annex:fchem

Passport: declared nothing | form none | domain not-applicable | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}

Regime: linear mass-fraction shares, averages per gram, and ratios with strictly positive denominator sums; no claim that any recipe mixes, cures, stays stable, or performs in service
Uncertainty: none from the file, whose numbers count as exact; ranges are exact, or rounded outwards if the certificate says rounded_bounds, and fchem-admit checks them

status  feasible

recipe
  ingredient  share
  mpcm        0.15
  pmdi        ≈0.305278
  polyol      ≈0.534722
  water       0.01

ingredient_ranges
  name    range
  mpcm    0.15 to 0.25
  pmdi    ≈0.261868 to ≈0.364948
  polyol  ≈0.396204 to ≈0.55792
  water   0.01 to 0.015

amount_ranges
  name            range
  cost_per_g      ≈4.60208 to 5.5
  latent_j_per_g  30 to 50
  nco_eq_per_g    ≈0.00196401 to ≈0.00273711
  oh_eq_per_g     ≈0.00202491 to ≈0.00266223

ratio_ranges
  name       range
  nco_index  95 to 105

scope
  - illustrative four-ingredient cooling foam mass-fraction limits

notes
  - Exact linear arithmetic over the declared mass-fraction limits only; no claim that any listed recipe mixes, cures, stays stable, or performs in service.

The JSON output (--format json) has more detail, also on: ratio_ranges (part), certificate
```

## `fchem compare index`

Whether one recipe always has the higher index, or which assay could tell.

```text
fchem compare index A.toml B.toml [--shared SLOT | --shared SLOT_A=SLOT_B]...
```

- **Claim class:** `NoClaim`
- **Regime:** equivalent bookkeeping under the conventions the files name; lots are separate unless declared shared
- **Uncertainty:** the stated ranges, with shared lots counted once; bounds are exact. Weighing error is not included
- **Reads:** the files you name
- **Payload:** `schema`, `quantity`, `answer`, `verdict`, `advice`, `ranges`, `ranges_overlap`, `ratio`, `ratio_means`, `difference`, `witnesses`, `assays`, `next_measurements`, `shared_lots`, `if_one_lot_each`, `stated_as_one_value`, `formulation_ids`, `assumptions`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DATA-COMPOSITION-ENCLOSURE`, `FCHEM-DATA-MARGINAL-COMPOSITION`, `FCHEM-GYM-WITNESS-SCOPE`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-ESTIMAND-MISMATCH`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-ID-SOURCE-AMBIGUOUS`, `FCHEM-ID-UNKNOWN-COMPOSITION`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-GRAPH-SIZE-CAP`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-IO-SMILES-STEREO-AMBIG`, `FCHEM-IO-SMILES-SYNTAX`, `FCHEM-IO-SMILES-VALENCE`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-TAIL-UNBOUNDED`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem compare index crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml annex/fchem-cli/examples/inputs/illustrative-2k-pu-index-108.toml
fchem compare index
NoClaim | not admitted | annex:fchem

Passport: declared nothing | form none | domain not-applicable | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}

Regime: equivalent bookkeeping under the conventions the files name; lots are separate unless declared shared
Uncertainty: the stated ranges, with shared lots counted once; bounds are exact. Weighing error is not included

answer                      The files do not settle which recipe has the higher isocyanate index.
advice                      No single assay can settle it. Measure A:polyester_diol OH number and A:triol OH number together. This holds only while the dose stays at about 41.5309 g of hdi_trimer in recipe A and about 42.7175 g of hdi_trimer in recipe B. A file with from_index works its dose out again from a new assay, so write the grams there first. If both batches use one lot of each common ingredient, add --shared hdi_trimer --shared polyester_diol --shared triol: Recipe B has the higher isocyanate index for every value the files allow.
ranges.A.lo                 100.2465
ranges.A.hi                 110.078
ranges.A.exact_lo           ≈100.247
ranges.A.exact_hi           ≈110.078
ranges.B.lo                 103.1106
ranges.B.hi                 113.2231
ranges.B.exact_lo           ≈103.111
ranges.B.exact_hi           ≈113.223
ranges.unit                 index
ratio_means                 index of A divided by index of B
ratio.lo                    0.8853
ratio.hi                    1.0676
ratio.exact_lo              ≈0.885389
ratio.exact_hi              ≈1.06757
difference.bounds.lo        -12.9766
difference.bounds.hi        6.9673
difference.bounds.exact_lo  ≈-12.9766
difference.bounds.exact_hi  ≈6.96729
witnesses[0].A              100.2465
witnesses[0].B              113.223
witnesses[0].exact_ratio    ≈0.885389
witnesses[1].A              110.0779
witnesses[1].B              103.1106
witnesses[1].exact_ratio    ≈1.06757

assays
  assay                       unit          lo    hi    could_settle  settling_share_of_range  settles_when
  A:polyester_diol OH number  mg KOH/g      108   116   no            0                        none
  A:triol OH number           mg KOH/g      320   340   no            0                        none
  A:hdi_trimer NCO content    mass percent  21.5  22.1  no            0                        none
  B:polyester_diol OH number  mg KOH/g      108   116   no            0                        none
  B:triol OH number           mg KOH/g      320   340   no            0                        none
  B:hdi_trimer NCO content    mass percent  21.5  22.1  no            0                        none

witnesses[0].at
  assay                       value  unit
  A:polyester_diol OH number  116    mg KOH/g
  A:triol OH number           340    mg KOH/g
  A:hdi_trimer NCO content    21.5   mass percent
  B:polyester_diol OH number  108    mg KOH/g
  B:triol OH number           320    mg KOH/g
  B:hdi_trimer NCO content    22.1   mass percent

witnesses[1].at
  assay                       value  unit
  A:polyester_diol OH number  108    mg KOH/g
  A:triol OH number           320    mg KOH/g
  A:hdi_trimer NCO content    22.1   mass percent
  B:polyester_diol OH number  116    mg KOH/g
  B:triol OH number           340    mg KOH/g
  B:hdi_trimer NCO content    21.5   mass percent

assumptions
  - Every true value lies inside its stated range.
  - Ingredients are separate lots unless --shared says otherwise.
  - Masses are the commanded ones. Weighing error is not included.
  - The settling results are for an exact assay. The whole error range of a real one must clear the limit.
  - The settling share is a share of the stated range, not a probability.

The JSON output (--format json) has more detail, also on: quantity, verdict, ranges_overlap, difference (part), next_measurements, shared_lots, if_one_lot_each, stated_as_one_value, formulation_ids
```

## `fchem compare gel`

Whether one recipe always gels at the higher conversion, or which assay could tell.

```text
fchem compare gel A.toml B.toml --functionality [A:|B:]SLOT=F ... [--water-network bifunctional-linker] [--shared SLOT | --shared SLOT_A=SLOT_B]...
```

- **Claim class:** `Estimated`
- **Regime:** equal reactivity, random A-B bonds, no loops; lots are separate unless declared shared
- **Uncertainty:** the stated ranges, with shared lots counted once; the error of the model is not estimated
- **Reads:** the files you name
- **Payload:** `schema`, `quantity`, `answer`, `verdict`, `advice`, `ranges`, `ranges_overlap`, `ratio`, `ratio_means`, `difference`, `witnesses`, `assays`, `next_measurements`, `shared_lots`, `if_one_lot_each`, `stated_as_one_value`, `formulation_ids`, `model`, `declared_functionality`, `assumptions`
- **Refuses with:** `FCHEM-CLM-BOUND-UNPROVEN`, `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DATA-COMPOSITION-ENCLOSURE`, `FCHEM-DATA-MARGINAL-COMPOSITION`, `FCHEM-GYM-WITNESS-SCOPE`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-ESTIMAND-MISMATCH`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-ID-SOURCE-AMBIGUOUS`, `FCHEM-ID-UNKNOWN-COMPOSITION`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-GRAPH-SIZE-CAP`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-IO-SMILES-STEREO-AMBIG`, `FCHEM-IO-SMILES-SYNTAX`, `FCHEM-IO-SMILES-VALENCE`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-TAIL-UNBOUNDED`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-PLATEAU-PREMISE`, `FCHEM-RUNG-SLOT-SEMANTICS`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem compare gel crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml annex/fchem-cli/examples/inputs/illustrative-2k-pu-index-108.toml --functionality polyester_diol=2 --functionality triol=3 --functionality hdi_trimer=3 --water-network bifunctional-linker
fchem compare gel
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Ordinal | domain not-checked | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{ideal-network}
What would help: lab.sheet PROT-RHEO-01

Regime: equal reactivity, random A-B bonds, no loops; lots are separate unless declared shared
Uncertainty: the stated ranges, with shared lots counted once; the error of the model is not estimated

answer                     The files do not settle which recipe has the higher gel conversion.
advice                     No single assay can settle it. Measure A:polyester_diol OH number and A:triol OH number together. This holds only while the dose stays at about 41.5309 g of hdi_trimer in recipe A and about 42.7175 g of hdi_trimer in recipe B. A file with from_index works its dose out again from a new assay, so write the grams there first. If both batches use one lot of each common ingredient, add --shared hdi_trimer --shared polyester_diol --shared triol: Recipe B has the higher gel conversion for every value the files allow.
ranges.A.lo                0.6243
ranges.A.hi                0.6539
ranges.A.exact_lo_squared  ≈0.389802
ranges.A.exact_hi_squared  ≈0.427515
ranges.B.lo                0.6331
ranges.B.hi                0.6632
ranges.B.exact_lo_squared  ≈0.400939
ranges.B.exact_hi_squared  ≈0.43973
ranges.unit                conversion of active hydrogens
ratio_means                squared gel conversion of A divided by that of B
ratio.lo                   0.8864
ratio.hi                   1.0663
ratio.exact_lo             ≈0.886457
ratio.exact_hi             ≈1.06629
witnesses[0].A             0.6243
witnesses[0].B             0.6631
witnesses[0].exact_ratio   ≈0.886457
witnesses[1].A             0.6538
witnesses[1].B             0.6332
witnesses[1].exact_ratio   ≈1.06629

assays
  assay                       unit          lo    hi    could_settle  settling_share_of_range  settles_when
  A:polyester_diol OH number  mg KOH/g      108   116   no            0                        none
  A:triol OH number           mg KOH/g      320   340   no            0                        none
  A:hdi_trimer NCO content    mass percent  21.5  22.1  no            0                        none
  B:polyester_diol OH number  mg KOH/g      108   116   no            0                        none
  B:triol OH number           mg KOH/g      320   340   no            0                        none
  B:hdi_trimer NCO content    mass percent  21.5  22.1  no            0                        none

witnesses[0].at
  assay                       value  unit
  A:polyester_diol OH number  116    mg KOH/g
  A:triol OH number           340    mg KOH/g
  A:hdi_trimer NCO content    21.5   mass percent
  B:polyester_diol OH number  108    mg KOH/g
  B:triol OH number           320    mg KOH/g
  B:hdi_trimer NCO content    22.1   mass percent

witnesses[1].at
  assay                       value  unit
  A:polyester_diol OH number  108    mg KOH/g
  A:triol OH number           320    mg KOH/g
  A:hdi_trimer NCO content    22.1   mass percent
  B:polyester_diol OH number  116    mg KOH/g
  B:triol OH number           340    mg KOH/g
  B:hdi_trimer NCO content    21.5   mass percent

assumptions
  - Every true value lies inside its stated range.
  - Ingredients are separate lots unless --shared says otherwise.
  - Masses are the commanded ones. Weighing error is not included.
  - The settling results are for an exact assay. The whole error range of a real one must clear the limit.
  - The settling share is a share of the stated range, not a probability.

The JSON output (--format json) has more detail, also on: quantity, verdict, ranges_overlap, next_measurements, shared_lots, if_one_lot_each, stated_as_one_value, formulation_ids, model, declared_functionality
```

## `fchem compare sol`

Whether one recipe always leaves more uncured material, or which measurement could tell.

```text
fchem compare sol A.toml B.toml --functionality [A:|B:]SLOT=F ... --conversion [A:|B:]LO,HI ... [--same-conversion] [--water-network bifunctional-linker] [--shared SLOT | --shared SLOT_A=SLOT_B]...
```

- **Claim class:** `Estimated`
- **Regime:** equal reactivity, random A-B bonds, no loops; lots and conversions are separate unless declared shared
- **Uncertainty:** the stated ranges, with shared lots counted once; the error of the model is not estimated
- **Reads:** the files you name
- **Payload:** `schema`, `quantity`, `answer`, `verdict`, `advice`, `ranges`, `ranges_overlap`, `difference`, `witnesses`, `assays`, `next_measurements`, `shared_lots`, `same_conversion`, `if_one_lot_each`, `stated_as_one_value`, `formulation_ids`, `model`, `declared_functionality`, `dry_film`, `not_in_the_network`, `assumptions`
- **Refuses with:** `FCHEM-CLM-BOUND-UNPROVEN`, `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DATA-COMPOSITION-ENCLOSURE`, `FCHEM-DATA-MARGINAL-COMPOSITION`, `FCHEM-GYM-WITNESS-SCOPE`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-ESTIMAND-MISMATCH`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-ID-SOURCE-AMBIGUOUS`, `FCHEM-ID-UNKNOWN-COMPOSITION`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-GRAPH-SIZE-CAP`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-IO-SMILES-STEREO-AMBIG`, `FCHEM-IO-SMILES-SYNTAX`, `FCHEM-IO-SMILES-VALENCE`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-TAIL-UNBOUNDED`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-PLATEAU-PREMISE`, `FCHEM-RUNG-SLOT-SEMANTICS`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem compare sol crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml annex/fchem-cli/examples/inputs/illustrative-2k-pu-index-108.toml --functionality polyester_diol=2 --functionality triol=3 --functionality hdi_trimer=3 --conversion 0.95,0.99 --same-conversion --water-network bifunctional-linker
fchem compare sol
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Ordinal | domain not-checked | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{ideal-network}
What would help: lab.sheet PROT-SOL-01

Regime: equal reactivity, random A-B bonds, no loops; lots and conversions are separate unless declared shared
Uncertainty: the stated ranges, with shared lots counted once; the error of the model is not estimated

answer                         The files do not settle which recipe has the higher sol fraction.
advice                         No single measurement can settle it, whatever it shows. If both batches use one lot of each common ingredient, add --shared hdi_trimer --shared polyester_diol --shared triol: Recipe B has the higher sol fraction for every value the files allow.
ranges.A.lo                    0.0000
ranges.A.hi                    0.0066
ranges.A.attained              yes
ranges.B.lo                    0.0001
ranges.B.hi                    0.0092
ranges.B.attained              yes
ranges.unit                    mass fraction of the reactive ingredients
difference.bounds.lo           -0.0069
difference.bounds.hi           0.0036
difference.bounds.attained     yes
dry_film.loose_share.A         0.0004 to 0.0070
dry_film.loose_share.B         0.0005 to 0.0096
dry_film.loose_share.unit      mass fraction of the dry film
dry_film.additives.A.catalyst  0.0004
dry_film.additives.B.catalyst  0.0004
witnesses[0].A                 0.002235 to 0.002236
witnesses[0].B                 0.009107 to 0.009108
witnesses[1].A                 0.006541 to 0.006542
witnesses[1].B                 0.002998 to 0.002999

assays
  assay                       unit                            lo    hi    could_settle  settling_share_of_range  open_share_of_range  settles_when
  A:polyester_diol OH number  mg KOH/g                        108   116   no            0.0000                   0.0000               none
  A:triol OH number           mg KOH/g                        320   340   no            0.0000                   0.0000               none
  A:hdi_trimer NCO content    mass percent                    21.5  22.1  no            0.0000                   0.0000               none
  B:polyester_diol OH number  mg KOH/g                        108   116   no            0.0000                   0.0000               none
  B:triol OH number           mg KOH/g                        320   340   no            0.0000                   0.0000               none
  B:hdi_trimer NCO content    mass percent                    21.5  22.1  no            0.0000                   0.0000               none
  A+B:conversion              fraction of the scarcer groups  0.95  0.99  no            0.0000                   0.0000               none

witnesses[0].at
  assay                       value  unit
  A:polyester_diol OH number  116    mg KOH/g
  A:triol OH number           340    mg KOH/g
  A:hdi_trimer NCO content    21.5   mass percent
  B:polyester_diol OH number  108    mg KOH/g
  B:triol OH number           320    mg KOH/g
  B:hdi_trimer NCO content    22.1   mass percent
  A+B:conversion              0.95   fraction of the scarcer groups

witnesses[1].at
  assay                       value  unit
  A:polyester_diol OH number  108    mg KOH/g
  A:triol OH number           320    mg KOH/g
  A:hdi_trimer NCO content    22.1   mass percent
  B:polyester_diol OH number  116    mg KOH/g
  B:triol OH number           340    mg KOH/g
  B:hdi_trimer NCO content    21.5   mass percent
  A+B:conversion              0.95   fraction of the scarcer groups

assumptions
  - Every true value lies inside its stated range.
  - Ingredients are separate lots unless --shared says otherwise, and each batch has its own conversion unless --same-conversion is given.
  - Masses are the commanded ones. Weighing error is not included.
  - The sol fraction is a share of the reactive ingredients and water. Fillers, capsules and additives without reactive groups are left out.
  - Water keeps its whole mass in the network. The carbon dioxide that leaves is not subtracted.
  - The bounds are proved by interval arithmetic for this model. A real network has loops and side reactions, so its sol fraction differs.
  - The settling results are for an exact measurement. The whole error range of a real one must clear the limit.
  - The settling share is a share of the stated range, not a probability. The open share was not decided either way.

The JSON output (--format json) has more detail, also on: quantity, verdict, ranges_overlap, difference (part), next_measurements, shared_lots, same_conversion, if_one_lot_each, stated_as_one_value, formulation_ids, model, declared_functionality, not_in_the_network, dry_film (part)
```

## `fchem compare latent`

Whether one capsule recipe always stores more heat per gram, or which input could tell.

```text
fchem compare latent A.toml B.toml --capsule-heat|--core-heat [A:|B:]SLOT=LO,HI ... [--shared SLOT | --shared SLOT_A=SLOT_B]...
```

- **Claim class:** `Estimated`
- **Regime:** every capsule survives and every core melts fully; lots are separate unless declared shared
- **Uncertainty:** the stated ranges, with shared lots counted once; heat that stays unused is not estimated
- **Reads:** the files you name
- **Payload:** `schema`, `quantity`, `answer`, `verdict`, `advice`, `ranges`, `ranges_overlap`, `ratio`, `ratio_means`, `difference`, `witnesses`, `assays`, `next_measurements`, `shared_lots`, `if_one_lot_each`, `stated_as_one_value`, `formulation_ids`, `model`, `assumptions`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DATA-COMPOSITION-ENCLOSURE`, `FCHEM-DATA-MARGINAL-COMPOSITION`, `FCHEM-GYM-WITNESS-SCOPE`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-ESTIMAND-MISMATCH`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-ID-SOURCE-AMBIGUOUS`, `FCHEM-ID-UNKNOWN-COMPOSITION`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-GRAPH-SIZE-CAP`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-IO-SMILES-STEREO-AMBIG`, `FCHEM-IO-SMILES-SYNTAX`, `FCHEM-IO-SMILES-VALENCE`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-TAIL-UNBOUNDED`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem compare latent crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml data/journeys/j-a-01-touch/recipes/known-answer.toml --core-heat mpcm=215,245 --capsule-heat pcm=190,210
fchem compare latent
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Ordinal | domain not-checked | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{capsule-survival}
What would help: lab.sheet PROT-DSC-02

Regime: every capsule survives and every core melts fully; lots are separate unless declared shared
Uncertainty: the stated ranges, with shared lots counted once; heat that stays unused is not estimated

answer                      Recipe B has the higher latent heat per gram for every value the files allow.
advice                      Nothing more needs measuring for this question.
ranges.A.lo                 15.7002
ranges.A.hi                 20.1274
ranges.A.exact_lo           ≈15.7003
ranges.A.exact_hi           ≈20.1274
ranges.B.lo                 57
ranges.B.hi                 63
ranges.B.exact_lo           57
ranges.B.exact_hi           63
ranges.unit                 J/g of dosed batch
ratio_means                 latent heat per gram of A divided by that of B
ratio.lo                    0.2492
ratio.hi                    0.3532
ratio.exact_lo              ≈0.24921
ratio.exact_hi              ≈0.353112
difference.bounds.lo        -47.2998
difference.bounds.hi        -36.8726
difference.bounds.exact_lo  ≈-47.2997
difference.bounds.exact_hi  ≈-36.8726
witnesses                   none

assays
  assay                 unit                         lo   hi
  A:mpcm core heat      J/g of core                  215  245
  A:mpcm core fraction  g of core per g of capsules  0.8  0.9
  B:pcm capsule heat    J/g of capsules              190  210

assumptions
  - Every true value lies inside its stated range.
  - Ingredients are separate lots unless --shared says otherwise.
  - Masses are the commanded ones. Weighing error is not included.
  - The settling results are for an exact assay. The whole error range of a real one must clear the limit.
  - The settling share is a share of the stated range, not a probability.

The JSON output (--format json) has more detail, also on: quantity, verdict, ranges_overlap, difference (part), next_measurements, shared_lots, stated_as_one_value, formulation_ids, model
```

## `fchem network`

Gel point, sol fraction and strand statistics of an ideal network.

```text
fchem network --illustrative | fchem network [options] --bound-pu --recipe FILE ...
```

- **Claim class:** `Estimated`
- **Regime:** equal reactivity, random A-B bonds, no loops
- **Uncertainty:** declared input ranges only; the error of the model is not estimated
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** `schema`, `ok`, `authority`, `model_status`, `grants`, `model`, `bound_pu`, `binding`, `gel_point`, `network`, `densities`, `plateau`, `point`, `scission`, `gel_assay_range` (sometimes)
- **Refuses with:** `FCHEM-CLM-BOUND-UNPROVEN`, `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DATA-COMPOSITION-ENCLOSURE`, `FCHEM-DATA-MARGINAL-COMPOSITION`, `FCHEM-GYM-WITNESS-SCOPE`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-ID-UNKNOWN-COMPOSITION`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-GRAPH-SIZE-CAP`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-IO-SMILES-STEREO-AMBIG`, `FCHEM-IO-SMILES-SYNTAX`, `FCHEM-IO-SMILES-VALENCE`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-TAIL-UNBOUNDED`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-PLATEAU-PREMISE`, `FCHEM-RUNG-SLOT-SEMANTICS`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem network --illustrative
fchem network
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain not-checked | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{ideal-network}
What would help: lab.sheet PROT-SOL-01; lab.sheet PROT-RHEO-01

Regime: equal reactivity, random A-B bonds, no loops
Uncertainty: declared input ranges only; the error of the model is not estimated

binding.conversion_a                     0.95 (illustrative)
gel_point.squared_conversion             ≈0.816095
gel_point.conversion                     ≈0.90338
gel_point.maximum_feasible_conversion_a  1
gel_point.threshold_reachable            yes
network.sol_fraction                     ≈0.3059
network.dangling_fraction                ≈0.484546
network.effective_junction_mol           ≈0.00155637 mol
network.effective_strand_mol             ≈0.00233456 mol
network.phantom_effective_strand_mol     ≈0.000778186 mol
densities.status                         absent
densities.reason                         Supply --dry-volume-m3 to derive molar densities; --dry-mass-g additionally enables mass density and M_c.
plateau.status                           absent
plateau.reason                           Supply the plateau scope, use temperature, frequency, measured Tg and temperature margin.
scission.status                          absent
scission.reason                          no declared bond-scission support

binding.populations
  name                 slot        side  functionality  amount_mol   mass_g
  participating-water  not given   A     2              ≈0.00333056  0.06
  slot-1/f-2           diol        A     2              ≈0.069869    70
  slot-4/f-3           triol       A     3              ≈0.0196061   10
  slot-2/f-2           isocyanate  B     2              ≈0.107739    ≈23.9396

network.species_sol
  name                 side  initial_mass_fraction  sol_share
  participating-water  A     ≈0.000576925           ≈0.000187591
  slot-1/f-2           A     ≈0.673079              ≈0.218856
  slot-2/f-2           B     ≈0.23019               ≈0.0690274
  slot-4/f-3           A     ≈0.0961542             ≈0.0178282

The JSON output (--format json) has more detail, also on: model_status, model, bound_pu, binding (part), network (part)
```

## `fchem network cure-tg`

Glass transition at a declared conversion (DiBenedetto).

```text
fchem network cure-tg --uncured-tg-k ... --fully-cured-tg-k ... --lambda ... --validity ... --conversion ...
```

- **Claim class:** `Estimated`
- **Regime:** DiBenedetto's relation between the declared uncured and fully cured glass transitions, with the declared lambda, inside the declared conversion domain
- **Uncertainty:** declared input ranges only; the error of the model is not estimated
- **Reads:** its arguments only
- **Payload:** `schema`, `ok`, `authority`, `model_status`, `grants`, `model`, `parameters`, `validity`, `conversion`, `normalized_shift`, `predicted_tg`, `numerics`, `uncertainty`, `cure_time`, `vitrification_event`, `plateau_premise`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-SLOT-SEMANTICS`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem network cure-tg --uncured-tg-k 250 250 illustrative 'synthetic uncured value' 'DSC midpoint' 'synthetic phase' --fully-cured-tg-k 350 350 illustrative 'synthetic cured value' 'DSC midpoint' 'synthetic phase' --lambda 1/2 1/2 illustrative 'synthetic family parameter' --validity single-phase-thermoset 0 1 'declared synthetic applicability' --conversion 1/2 1/2 illustrative 'declared conversion'
fchem network cure-tg
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain inside-declared | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{dibenedetto}
What would help: lab.sheet PROT-DSC-01

Regime: DiBenedetto's relation between the declared uncured and fully cured glass transitions, with the declared lambda, inside the declared conversion domain
Uncertainty: declared input ranges only; the error of the model is not estimated

model_status                           Estimated
model                                  DiBenedetto
parameters.uncured_tg.method           DSC midpoint
parameters.uncured_tg.temperature      250 K (illustrative)
parameters.fully_cured_tg.method       DSC midpoint
parameters.fully_cured_tg.temperature  350 K (illustrative)
parameters.lambda                      0.5 (illustrative)
validity.material                      single-phase thermoset
validity.process                       during cure
validity.conversion_domain             0 to 1
validity.source                        declared synthetic applicability
validity.status                        declared applicability, not validation
conversion                             0.5 (illustrative)
normalized_shift                       ≈0.333333
predicted_tg                           ≈283.333 K (derived calculation)
numerics                               exact rational envelope over full parameter and conversion supports
uncertainty                            Cartesian support; no joint probability law or physical model-error bound inferred
plateau_premise                        predicted Tg is Derived and cannot substitute for a method-keyed measured Tg band

parameters.uncured_tg.scope
  - synthetic phase

parameters.fully_cured_tg.scope
  - synthetic phase

The JSON output (--format json) has more detail.
```

## `fchem network formed`

Whether a coating gels and stays within a soluble mass limit over its full assay ranges.

```text
fchem network formed RECIPE|- --functionality SLOT=F ... --conversion LO,HI [--water-network bifunctional-linker] [--sol-max FRACTION [--locate-conversion]]
```

- **Claim class:** `Estimated`
- **Regime:** equal reactivity, random A-B bonds, no loops
- **Uncertainty:** independent assay ranges at fixed doses. Weighing error and model error are unknown
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** `schema`, `answer`, `verdict`, `next`, `gel`, `gel_conversion`, `full_branching`, `conversion`, `sol_fraction`, `sol_max`, `within_limit`, `conversion_guide`, `zero_sol_foil`, `formulation_id`, `basis`, `amounts`, `functionality`, `water`, `assays`, `excluded_slots`, `assumptions`
- **Refuses with:** `FCHEM-CLM-BOUND-UNPROVEN`, `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DATA-COMPOSITION-ENCLOSURE`, `FCHEM-DATA-MARGINAL-COMPOSITION`, `FCHEM-GYM-WITNESS-SCOPE`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-ESTIMAND-MISMATCH`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-ID-SOURCE-AMBIGUOUS`, `FCHEM-ID-UNKNOWN-COMPOSITION`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-GRAPH-SIZE-CAP`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-IO-SMILES-STEREO-AMBIG`, `FCHEM-IO-SMILES-SYNTAX`, `FCHEM-IO-SMILES-VALENCE`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-TAIL-UNBOUNDED`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-PLATEAU-PREMISE`, `FCHEM-RUNG-SLOT-SEMANTICS`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem network formed data/journeys/j-b-01-network/recipes/network.toml --functionality polyester_diol=2 --functionality triol=3 --functionality hdi_trimer=3 --water-network bifunctional-linker --conversion 0.84,1 --sol-max 0.02 --locate-conversion
fchem network formed
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Prior | domain not-checked | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{ideal-network}
What would help: lab.sheet PROT-SOL-01; lab.sheet PROT-RHEO-01

Regime: equal reactivity, random A-B bonds, no loops
Uncertainty: independent assay ranges at fixed doses. Weighing error and model error are unknown

answer                          Some allowed batches meet both conditions and others fail.
conversion.lo                   0.84
conversion.hi                   1
conversion.exact_lo             0.84
conversion.exact_hi             1
gel_conversion                  0.62433382 to 0.65383909
gel                             all
sol_fraction                    0.00000000 to 0.08716824
sol_max                         0.02
within_limit                    mixed
conversion_guide.fails_through  0.88234375
conversion_guide.passes_from    0.9128125
zero_sol_foil.sol_fraction      0
zero_sol_foil.matches           none
next                            Measure conversion and the group assays on the same batch. Keep their measurement errors. Within this conversion range, all assays fail through 0.88234375 and all pass from 0.9128125. Between these bounds the guide gives no decision.

assumptions
  - Equal reactivity and random A-B bonds without loops or side reactions.
  - Commanded amounts and independent assay intervals. No weighing error.
  - Conversion refers to the scarcer group family at each composition.
  - Sol is a mass fraction of the reacting precursors including the full water mass. No correction for gas loss.
  - A positive gel requires conversion strictly above the gel point. The upper limit on sol is inclusive.
  - The zero-sol foil assumes complete incorporation. Agreement alone gives no evidence of strength, tack or lifetime.

The JSON output (--format json) has more detail, also on: verdict, full_branching, formulation_id, basis, amounts, functionality, water, assays, excluded_slots
```

## `fchem network gel-range`

The gel points that fit what a datasheet says about two ingredients.

```text
fchem network gel-range --input FILE|-
```

- **Claim class:** `Estimated`
- **Regime:** equal reactivity, random A-B bonds, no loops; the document has to name every kind of molecule that can be present
- **Uncertainty:** exact bounds over all those mixtures; the error of the model is not estimated
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** `schema`, `synthetic`, `input_mode`, `colour`, `admitted`, `grants`, `method`, `family_a`, `family_b`, `cartesian_premise`, `group_ratio`, `group_ratio_source`, `group_ratio_kind`, `f_w_a`, `f_w_b`, `branching_factor`, `threshold`, `maximum_conversion_a`, `threshold_reachable`, `positive_gel_at_maximum`, `query`, `run`, `input`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-IO-MWD-INVALID`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-SOURCE-UNRESOLVED`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem network gel-range --input annex/fchem-rung-network/examples/inputs/ambiguity-gel.input
fchem network gel-range
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain not-checked | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{ideal-network}
What would help: lab.sheet PROT-RHEO-01

Regime: equal reactivity, random A-B bonds, no loops; the document has to name every kind of molecule that can be present
Uncertainty: exact bounds over all those mixtures; the error of the model is not estimated

threshold.kind           finite
threshold.root           ≈0.654654, ≈0.707107
maximum_conversion_a     1
positive_gel_at_maximum  EveryMember
query.conversion_a       0.7
query.positive_gel       SomeMembers
f_w_a                    3, ≈3.33333
f_w_b                    2, 2

The JSON output (--format json) has more detail, also on: input_mode, admitted, method, family_a, family_b, cartesian_premise, group_ratio, group_ratio_source, group_ratio_kind, branching_factor, threshold (part), threshold_reachable, run, input
```

## `fchem meso thermal`

Composite conductivity bounds, effusivity and ideal contact temperature.

```text
fchem meso thermal conductivity|properties|contact|cellular [options]
```

- **Claim class:** `Estimated`
- **Regime:** contact holds only where the declared temperature domains of both bodies cover both initial temperatures, and cellular up to the declared maximum relative density; properties records its declared domain, and the conductivity bounds take none
- **Uncertainty:** declared input ranges only; the error of the model is not estimated
- **Reads:** its arguments only
- **Payload:** conductivity: `schema`, `ok`, `operation`, `authority`, `model_status`, `grants`, `scope`, `model`, `inputs`, `conductivity`; cellular: `schema`, `ok`, `operation`, `authority`, `model_status`, `grants`, `admitted`, `permitted_use`, `scope`, `model`, `inputs`, `relative_modulus_factor`, `scaled_young`; contact: `schema`, `ok`, `operation`, `authority`, `model_status`, `grants`, `scope`, `admitted`, `model`, `inputs`, `properties`, `contact`; properties: `schema`, `ok`, `operation`, `authority`, `model_status`, `grants`, `scope`, `admitted`, `model`, `inputs`, `properties`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-SCALE-SEPARATION`, `FCHEM-RUNG-ENDPOINT`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem meso thermal conductivity --phase1-k 0.2 0.2 illustrative 'synthetic phase 1' --phase2-k 0.5 0.5 illustrative 'synthetic phase 2' --phase2-volume-fraction 0.3 0.3 illustrative 'synthetic volume fraction'
fchem meso thermal
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain not-checked | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{composite-conductivity}
What would help: lab.sheet PROT-TOUCH-01

Regime: contact holds only where the declared temperature domains of both bodies cover both initial temperatures, and cellular up to the declared maximum relative density; properties records its declared domain, and the conductivity bounds take none
Uncertainty: declared input ranges only; the error of the model is not estimated

operation                                conductivity
model_status                             Estimated
model.enclosure_arithmetic               checked rational
model.enclosure_support                  independent input box
inputs.phase1_k                          0.2 W/(m K) (illustrative)
inputs.phase2_k                          0.5 W/(m K) (illustrative)
inputs.phase2_volume_fraction            0.3 (illustrative)
conductivity.wiener_series               ≈0.243902 W/(m K)
conductivity.hashin_shtrikman_lower      ≈0.266667 W/(m K)
conductivity.maxwell_phase1_continuous   ≈0.266667 W/(m K)
conductivity.maxwell_phase2_continuous   ≈0.276596 W/(m K)
conductivity.hashin_shtrikman_upper      ≈0.276596 W/(m K)
conductivity.wiener_parallel             0.29 W/(m K)
conductivity.hashin_shtrikman_enclosure  ≈0.266667 to ≈0.276596 W/(m K)

scope
  - conditional composite model bounds

model.assumptions
  - two isotropic phases in three dimensions
  - phase fraction is by volume
  - positive constant constituent conductivities
  - independent declared input supports
  - no interface resistance, convection, radiation or phase transition
```

## `fchem meso dsc`

Run a synthetic melting scan and separate the recorded heat from the instrument tail.

```text
fchem meso dsc gf02a heating --pcm-fraction W --mass-mg M --area-mm2 A --rate-k-min B --through-k T --lag-s L --gain G
```

- **Claim class:** `Estimated`
- **Regime:** a linear equilibrium melt from 299.15 to 303.15 K, heated at 2 to 10 K/min with no heat loss
- **Uncertainty:** sampling, rounding and return to baseline only, conditional on the synthetic model and instrument
- **Reads:** its arguments only
- **Payload:** `schema`, `ok`, `model_status`, `authority`, `synthetic`, `admitted`, `grants`, `inputs`, `reading`, `reduction`, `samples`, `scope`, `assumptions`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DATA-COMPOSITION-ENCLOSURE`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-OUT-OF-BOX`, `FCHEM-PROT-RATE-EXTRAPOLATION`, `FCHEM-PROT-SUPERCOOL-UNMODELLED`, `FCHEM-PROT-TAIL-UNBOUNDED`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem meso dsc gf02a heating --pcm-fraction 0.3 --mass-mg 10 --area-mm2 100 --rate-k-min 10 --through-k 313.15 --lag-s 0 --gain 1
fchem meso dsc
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain inside | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{synthetic-melt-scan}
What would help: lab.sheet PROT-DSC-02

Regime: a linear equilibrium melt from 299.15 to 303.15 K, heated at 2 to 10 K/min with no heat loss
Uncertainty: sampling, rounding and return to baseline only, conditional on the synthetic model and instrument

inputs.card                  GF-02a
inputs.direction             heating
inputs.pcm_mass_fraction     0.3
inputs.matrix_mass_fraction  0.7
inputs.mass_mg               10
inputs.area_mm2              100
inputs.rate_K_min            10
inputs.through_K             313.15
inputs.lag_s                 0
inputs.gain                  1
reading.onset_10pct_K        299.15
reading.peak_K               299.15 to 303.15
reading.peak_excess_mW       25.00
reading.window_J_g_core      200.00
reading.omitted_J_g_core     0.00
reading.full_J_g_core        200.00
reading.latent_J_g_coupon    60.00
reading.sensible_J_g_coupon  33.00
reading.total_J_g_coupon     93.00
reading.latent_mJ            600.00
reading.latent_J_m2          6000.00

scope
  - Synthetic melt only. One face, equilibrium, no heat loss or cooling prediction. No measured card.

assumptions
  - Linear melting over 299.15 to 303.15 K at 200 J/g core. Only the PCM melts.
  - The matrix and core heat capacities are 1.5 and 2 J/(g K). Constant equilibrated sensible baseline.
  - Endotherm positive. Known gain, ideal or first-order lag. Onset at 10% of continuous peak excess.
  - Bounds cover sampling, rounding and the return to baseline. No material or calibration error included.

The JSON output (--format json) has more detail, also on: model_status, synthetic, admitted, reduction, samples
```

## `fchem meso foam`

What a foam recipe weighs once its gas has left, and the most heat its capsules can take up.

```text
fchem meso foam --retained-co2-fraction ... [--core-dsc ...] [options] --bound-pu --recipe FILE ...
```

- **Claim class:** `Estimated`
- **Regime:** all of the batch foams at once, water or isocyanate runs out, only CO2 leaves, every capsule survives and every core melts fully
- **Uncertainty:** the stated ranges; heat that stays unused is not estimated
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** `schema`, `ok`, `authority`, `scope`, `modeled_step`, `bound_pu`, `gas`, `composition`, `latent_budget`, `point`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DATA-COMPOSITION-ENCLOSURE`, `FCHEM-DATA-MARGINAL-COMPOSITION`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-ID-UNKNOWN-COMPOSITION`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-GRAPH-SIZE-CAP`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-IO-SMILES-STEREO-AMBIG`, `FCHEM-IO-SMILES-SYNTAX`, `FCHEM-IO-SMILES-VALENCE`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-TAIL-UNBOUNDED`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem meso foam --water-reaction exhaust-limiting-reagent --loss-model co2-only --retained-co2-fraction 0 0 illustrative 'made up: all of it escapes' --whole-batch-at-foam 3 'everything is in the mixer before the rise' --core-dsc J/g-core 190 210 'made up' r1 efefefefefefefefefefefefefefefefefefefefefefefefefefefefefefefef T-QUARANTINE melting 10 2 'made up: second heating' molecule CCCCCCCCCCCCCCCCCC --bound-pu --recipe crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml --batch-g 1000 --residual-water-g 0 0 illustrative 'made up: dry ingredients' --exclude surfactant 'no reactive groups' --exclude catalysts 'no reactive groups' --exclude mpcm 'closed capsules'
fchem meso foam
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain not-checked | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{foam-gas-loss}, NoCalibrationRecord{capsule-survival}
What would help: lab.sheet PROT-DSC-02

Regime: all of the batch foams at once, water or isocyanate runs out, only CO2 leaves, every capsule survives and every core melts fully
Uncertainty: the stated ranges; heat that stays unused is not estimated

composition.marginals.final_mass        ≈973.241 to ≈980.04 g
composition.marginals.capsule_fraction  ≈0.0931397 to ≈0.0937903
composition.marginals.core_fraction     ≈0.0745117 to ≈0.0844113
composition.marginals.shell_fraction    ≈0.00931397 to ≈0.0187581
composition.marginals.matrix_fraction   ≈0.90621 to ≈0.90686
gas.escaped_co2                         ≈19.9603 to ≈26.7588 g
latent_budget.total_batch               ≈13874.6 to ≈17252 J
latent_budget.per_final_mass            ≈14.1572 to ≈17.7264 J/g-final-article

scope
  - conditional arithmetic

The JSON output (--format json) has more detail, also on: modeled_step, bound_pu, gas (part), composition (part), latent_budget (part)
```

## `fchem meso foam-thermal`

Thermal properties and first contact of a foam bound to its recipe.

```text
fchem meso foam-thermal --illustrative | fchem meso foam-thermal [options] --foam ...
```

- **Claim class:** `Estimated`
- **Regime:** the applicability ranges the inputs declare; the command refuses outside them
- **Uncertainty:** declared input ranges only; the error of the model is not estimated
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** `schema`, `ok`, `authority`, `model_status`, `grants`, `assumptions`, `scope`, `binding_scope`, `foam`, `thermal_card`, `selected_article`, `implied_bulk_volume`, `contact_inputs`, `ideal_contact`, `observed_contact`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DATA-COMPOSITION-ENCLOSURE`, `FCHEM-DATA-MARGINAL-COMPOSITION`, `FCHEM-GYM-WITNESS-SCOPE`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-ID-UNKNOWN-COMPOSITION`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-GRAPH-SIZE-CAP`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-IO-SMILES-STEREO-AMBIG`, `FCHEM-IO-SMILES-SYNTAX`, `FCHEM-IO-SMILES-VALENCE`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-SCALE-SEPARATION`, `FCHEM-PROT-TAIL-UNBOUNDED`, `FCHEM-RUNG-ENDPOINT`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem meso foam-thermal --illustrative
fchem meso foam-thermal
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain inside-declared | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{composite-conductivity}
What would help: lab.sheet PROT-TOUCH-01

Regime: the applicability ranges the inputs declare; the command refuses outside them
Uncertainty: declared input ranges only; the error of the model is not estimated

ideal_contact.diagnostic.contact.contact_temperature      ≈306.754 K
ideal_contact.diagnostic.contact.heat_flux_into_body2     ≈335.417 W/m^2
ideal_contact.diagnostic.contact.cumulative_heat_into_body2  ≈670.833 J/m^2
ideal_contact.diagnostic.contact.diffusion_length_body1   ≈0.000333333 m
ideal_contact.diagnostic.contact.diffusion_length_body2   ≈0.00068313 m
ideal_contact.diagnostic.properties.body1_effusivity      ≈1500 W s^(1/2)/(m^2 K)
ideal_contact.diagnostic.properties.body2_effusivity      ≈51.2348 W s^(1/2)/(m^2 K)
ideal_contact.diagnostic.properties.body1_diffusivity     ≈1.11111e-7 m^2/s
ideal_contact.diagnostic.properties.body2_diffusivity     ≈4.66667e-7 m^2/s
observed_contact.status                                   refused
observed_contact.code                                     FCHEM-PROT-SCALE-SEPARATION
observed_contact.reason                                   this foam contact query has no declared measured time window
observed_contact.next_actions                             Supply a caller-declared measured contact-time window for these exact specimen and counterface declarations and their temperature supports; otherwise use the separately labelled ideal diagnostic.
selected_article.basis                                    final-after-co2
selected_article.selection_status                         declared point on original joint support
selected_article.escaped_co2_g                            4
selected_article.capsule_core_share                       0.85
selected_article.final_mass_g                             ≈160.328
selected_article.core_mass_g                              12.75
selected_article.shell_mass_g                             2.25
selected_article.matrix_mass_g                            ≈145.328
selected_article.capsule_fraction                         ≈0.0935579
selected_article.core_fraction                            ≈0.0795242
selected_article.shell_fraction                           ≈0.0140337
selected_article.matrix_fraction                          ≈0.906442
implied_bulk_volume.quantity                              ≈0.00320657 m^3

scope
  - conditional effective bulk foam thermal properties and ideal contact diagnostics

assumptions
  - temperatures in K and densities in kg/m^3; a density given in g/cm^3 is found only in a solid that conducts heat well, such as aluminium or steel, and only if the temperature domain reaches 273 K

The JSON output (--format json) has more detail, also on: model_status, binding_scope, foam, thermal_card, implied_bulk_volume (part), contact_inputs, ideal_contact (part)
```

## `fchem meso recharge`

How much of a capsule population refreezes at one temperature.

```text
fchem meso recharge --class ... --volume-rate ... --time-s ... [options]
```

- **Claim class:** `Estimated`
- **Regime:** the applicability ranges the inputs declare; the command refuses outside them
- **Uncertainty:** declared input ranges only; the error of the model is not estimated
- **Reads:** its arguments only
- **Payload:** `schema`, `ok`, `authority`, `model_status`, `grants`, `admitted`, `scope`, `physical_recharge_claim`, `model`, `inputs`, `classes`, `recovered_latent_fraction`, `uncrystallized_latent_fraction`, `never_nucleated_latent_fraction`, `heterogeneity`, `capsule_state`, `latent_ledger`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-CAPSULE-INTEGRITY`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-SCALAR-REDUCTION-UNADMITTED`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem meso recharge --class large 1/2 0.000005 0.000005 illustrative 'synthetic large class' 'synthetic capsule state' 0 --class small 1/2 0.000001 0.000001 illustrative 'synthetic small class' 'synthetic capsule state' 0 --reference-radius-m 0.000005 --rate-temperature-domain 290 300 --rate-radius-domain 0.000001 0.000005 --growth instantaneous --driving-temperature core --thermal-temperature-domain 290 300 --thermal-hold-domain 0 30000 --thermal-limits 0.01 0.01 'illustrative thermal regime' --volume-rate 1/60 1/60 illustrative 'synthetic rate' --surface-rate 0 0 illustrative 'synthetic zero' --nucleant-rate 0 0 illustrative 'synthetic zero' --feedback-ratio 0 0.01 illustrative 'synthetic ratio' --relaxation-ratio 0 0.01 illustrative 'synthetic ratio' --temperature-k 295 295 illustrative 'synthetic hold' --time-s 600 600 illustrative 'synthetic hold'
fchem meso recharge
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain inside-declared | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{capsule-crystallisation}
What would help: lab.sheet PROT-DSC-60; lab.sheet PROT-DSC-02

Regime: the applicability ranges the inputs declare; the command refuses outside them
Uncertainty: declared input ranges only; the error of the model is not estimated

recovered_latent_fraction        ≈0.538419
uncrystallized_latent_fraction   ≈0.461581
never_nucleated_latent_fraction  ≈0.461581
inputs.temperature               295 K (illustrative)
inputs.hold                      600 s (illustrative)
heterogeneity.quenched_mean      ≈0.538419
heterogeneity.annealed_mean      ≈0.538419
heterogeneity.cycle_correlation  unidentified
physical_recharge_claim          Indeterminate

scope
  - conditional isothermal population diagnostic

The JSON output (--format json) has more detail, also on: model_status, admitted, model, inputs (part), classes, capsule_state
```

## `fchem meso recharge-history`

Refreezing of a synthetic two-size population through a temperature history.

```text
fchem meso recharge-history [--stage ...] [options]
```

- **Claim class:** `Estimated`
- **Regime:** the applicability ranges the inputs declare; the command refuses outside them
- **Uncertainty:** declared input ranges only; the error of the model is not estimated
- **Reads:** its arguments only
- **Payload:** `schema`, `ok`, `authority`, `admitted`, `model_status`, `grants`, `scope`, `physical_recharge_claim`, `model`, `population`, `population_thermal_reduction`, `initial_latent_capacity`, `stages`, `final`, `heterogeneity`, `capsule_state`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-CAPSULE-INTEGRITY`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-SCALAR-REDUCTION-UNADMITTED`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem meso recharge-history
fchem meso recharge-history
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain inside-declared | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{capsule-crystallisation}
What would help: lab.sheet PROT-DSC-60; lab.sheet PROT-DSC-02

Regime: the applicability ranges the inputs declare; the command refuses outside them
Uncertainty: declared input ranges only; the error of the model is not estimated

final.elapsed_s                        120
final.recovered_latent_fraction        ≈0.302217
final.uncrystallized_latent_fraction   ≈0.697783
final.never_nucleated_latent_fraction  ≈0.531142
initial_latent_capacity                1000 J (illustrative)
heterogeneity.quenched_mean            ≈0.302217
heterogeneity.annealed_mean            ≈0.302217
heterogeneity.cycle_correlation        unidentified
physical_recharge_claim                Indeterminate

scope
  - illustrative prescribed-history population diagnostic

The JSON output (--format json) has more detail, also on: admitted, model_status, model, population, population_thermal_reduction, stages, capsule_state
```

## `fchem meso coupled-recharge`

Refreezing of a specimen that its own heat of crystallization warms and slows down.

```text
fchem meso coupled-recharge --stage ... --class ... [options] | fchem meso coupled-recharge --bath-capacity-j-k ... --contact-stage ... --population --class ... [options]
```

- **Claim class:** `Estimated`
- **Regime:** the applicability ranges the inputs declare; the command refuses outside them
- **Uncertainty:** declared input ranges only; the error of the model is not estimated
- **Reads:** its arguments only
- **Payload:** `schema`, `ok`, `kind`, `model_status`, `admitted`, `grants`, `model`, `fraction_semantics`, `initial_state`, `physical_uncertainty_enclosure`, `numerical_error_scope`, `thermal_body`, `crystallization_energy`, `energy_allocation_assumption`, `classes`, `controls`, `stages`, `limitations`; `schema`, `ok`, `model_status`, `admitted`, `grants`, `bath`, `coupled`, `energy_contract`, `limitations`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-CAPSULE-INTEGRITY`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-SCALAR-REDUCTION-UNADMITTED`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem meso coupled-recharge --initial-state fully-remelted --growth instantaneous --heat-capacity-j-k 150 150 illustrative 'made up: 100 g at 1.5 J/(g K)' --initial-temperature-k 295 295 illustrative 'made up' --temperature-domain 285 299 --melting-onset-k 300 300 illustrative 'made up' --relaxation-ratio 0.05 0.05 illustrative 'made up' --relaxation-limit 0.1 --thermal-assumption 'a thin pad has one temperature' --crystallization-energy-j 2000 2000 illustrative 'made up: 10 g of core at 200 J/g' --energy-allocation 'one kind of capsule' --class capsules 1 0.000005 0.000005 illustrative 'made up' 'intact and completely melted' --hazard capsules 0.000005 295 295 illustrative 'made up' 1 1 illustrative 'made up' 285 299 0.000001 0.00001 'the rate falls by a factor of e per kelvin' --volume-rate capsules 1/600 1/600 illustrative 'made up' --surface-rate capsules 0 0 illustrative 'left out' --nucleant-rate capsules 0 0 illustrative 'left out' --stage 'first hour' 3600 3600 illustrative 'made up' 295 295 illustrative room 0.2 0.2 illustrative 'made up: under a blanket' --stage 'rest of the night' 25200 25200 illustrative 'made up' 295 295 illustrative room 0.2 0.2 illustrative 'made up: under a blanket' --controls 60 0.000001 0.000001 0.000001 0.000001 1000000
fchem meso coupled-recharge
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain inside-declared | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{capsule-crystallisation}
What would help: lab.sheet PROT-DSC-60; lab.sheet PROT-DSC-02

Regime: the applicability ranges the inputs declare; the command refuses outside them
Uncertainty: declared input ranges only; the error of the model is not estimated

stages
  label              elapsed_s  bath_temperature.quantity  temperature_k  crystallized_energy_fraction  remaining_crystallization_energy_j
  first hour         3600       295 K                      ≈296.402       ≈0.697967                     ≈604.067
  rest of the night  28800      295 K                      ≈295           1                             ≈3.23141e-14

limitations
  - Finite growth uses a sourced reference duration. The optional exponential growth clock slows as the specimen warms over its declared sub-melting domain. Remelting, internal temperature gradients, leakage, phase-path inference and product admission are outside this model. Original classes, growing cohorts and crystallization energies are retained across every stage.

The JSON output (--format json) has more detail, also on: kind, model_status, admitted, model, fraction_semantics, initial_state, physical_uncertainty_enclosure, numerical_error_scope, thermal_body, crystallization_energy, energy_allocation_assumption, classes, controls, stages (part)
```

## `fchem meso foam-coupled-recharge`

How much heat a foam can take up again after a night, from its recipe, with the heat of refreezing.

```text
fchem meso foam-coupled-recharge --population-binding ... --stage ... [options] --foam ... | ... --bath-capacity-j-k ... --contact-stage ... --foam ... | ... --balance-point ... --weighed-article RECIPE RECORD
```

- **Claim class:** `Estimated`
- **Regime:** the applicability ranges the inputs declare; the command refuses outside them
- **Uncertainty:** declared input ranges only; the error of the model is not estimated
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** `schema`, `ok`, `model_status`, `authority`, `admitted`, `grants`, `source_documents_verified`, `scope`, `foam`, `binding`, `melting_dsc`, `crystallization_dsc`, `specific_sensible_capacity`, `selected_realization`, `thermal_inventory`, `coupled`, `stage_capacities`, `final_next_melt_capacity`, `numerical_scope`, `capsule_state`, `scope_limits`; `schema`, `ok`, `model_status`, `authority`, `admitted`, `grants`, `source_documents_verified`, `scope`, `foam`, `binding`, `melting_dsc`, `crystallization_dsc`, `specific_sensible_capacity`, `selected_realization`, `thermal_inventory`, `finite_bath`, `stage_capacities`, `final_next_melt_capacity`, `numerical_scope`, `capsule_state`, `scope_limits`; `schema`, `ok`, `model_status`, `authority`, `admitted`, `grants`, `source_documents_verified`, `recipe_blake3`, `weighing_record_blake3`, `origin`, `formulation_id`, `capsule_slot`, `capsule_id`, `composition`, `weighing`, `binding`, `melting_dsc`, `crystallization_dsc`, `specific_sensible_capacity`, `selected_realization`, `original_inventory`, `selected_inventory`, `coupled`, `stage_capacities`, `final_next_melt_capacity`, `capsule_integrity`, `retention_is_a_sourced_assumption`; `schema`, `ok`, `model_status`, `authority`, `admitted`, `grants`, `source_documents_verified`, `recipe_blake3`, `weighing_record_blake3`, `origin`, `formulation_id`, `capsule_slot`, `capsule_id`, `composition`, `weighing`, `binding`, `melting_dsc`, `crystallization_dsc`, `specific_sensible_capacity`, `selected_realization`, `original_inventory`, `selected_inventory`, `finite_bath`, `stage_capacities`, `final_next_melt_capacity`, `capsule_integrity`, `retention_is_a_sourced_assumption`; `schema`, `ok`, `model_status`, `authority`, `admitted`, `grants`, `scope`, `source`, `count`, `distinct`, `maximum_work`, `work_evaluations`, `capsule_slot`, `mean_capsule_fraction`, `stage_means`, `observations`; `schema`, `ok`, `model_status`, `authority`, `admitted`, `grants`, `scope`, `source`, `count`, `distinct`, `maximum_work`, `work_evaluations`, `capsule_slot`, `mean_capsule_fraction`, `receiver_scope`, `stage_means`, `observations`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DATA-COMPOSITION-ENCLOSURE`, `FCHEM-DATA-MARGINAL-COMPOSITION`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-ID-UNKNOWN-COMPOSITION`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-GRAPH-SIZE-CAP`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-IO-SMILES-STEREO-AMBIG`, `FCHEM-IO-SMILES-SYNTAX`, `FCHEM-IO-SMILES-VALENCE`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-CAPSULE-INTEGRITY`, `FCHEM-PROT-TAIL-UNBOUNDED`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-SCALAR-REDUCTION-UNADMITTED`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem meso foam-coupled-recharge --population-binding mpcm fchem:ingredient:54ec90cb7f71cc39dd1fc5869330aa62bf041288c2693ed558b88a853637c3d0 2 'the whole pad, its core melted during the day' 'made up: it takes up the same heat in this cycle' --crystallization-dsc J/g-core 190 210 'made up' r1 cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd T-QUARANTINE crystallization 10 2 'made up: cooling after the second heating' molecule CCCCCCCCCCCCCCCCCC --crystallization-transfer 'made up: the scan holds for this night' --specific-sensible-capacity 1.4 1.6 illustrative 'made up' --sensible-capacity-assumption 'the same from 285 to 299 K' --physical-point 2.3 0.85 200 1.5 'one value from each range' --melting-share capsules 1 --initial-state fully-remelted --growth instantaneous --initial-temperature-k 295 295 illustrative 'made up' --temperature-domain 285 299 --melting-onset-k 300 300 illustrative 'made up' --relaxation-ratio 0.05 0.05 illustrative 'made up' --relaxation-limit 0.1 --thermal-assumption 'a thin pad has one temperature' --energy-allocation 'one kind of capsule' --class capsules 1 0.000005 0.000005 illustrative 'made up' 'intact and completely melted' --hazard capsules 0.000005 295 295 illustrative 'made up' 1 1 illustrative 'made up' 285 299 0.000001 0.00001 'the rate falls by a factor of e per kelvin' --volume-rate capsules 1/600 1/600 illustrative 'made up' --surface-rate capsules 0 0 illustrative 'left out' --nucleant-rate capsules 0 0 illustrative 'left out' --stage 'first hour' 3600 3600 illustrative 'made up' 295 295 illustrative room 0.2 0.2 illustrative 'made up: under a blanket' --stage 'rest of the night' 25200 25200 illustrative 'made up' 295 295 illustrative room 0.2 0.2 illustrative 'made up: under a blanket' --controls 60 0.000001 0.000001 0.000001 0.000001 1000000 --foam --water-reaction exhaust-limiting-reagent --loss-model co2-only --retained-co2-fraction 0 0 illustrative 'made up: all of it escapes' --whole-batch-at-foam 3 'everything is in the mixer before the rise' --core-dsc J/g-core 190 210 'made up' r1 efefefefefefefefefefefefefefefefefefefefefefefefefefefefefefefef T-QUARANTINE melting 10 2 'made up: second heating' molecule CCCCCCCCCCCCCCCCCC --bound-pu --recipe crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml --batch-g 100 --residual-water-g 0 0 illustrative 'made up: dry ingredients' --exclude surfactant 'no reactive groups' --exclude catalysts 'no reactive groups' --exclude mpcm 'closed capsules'
fchem meso foam-coupled-recharge
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain inside-declared | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{capsule-crystallisation}
What would help: lab.sheet PROT-DSC-60; lab.sheet PROT-DSC-02

Regime: the applicability ranges the inputs declare; the command refuses outside them
Uncertainty: declared input ranges only; the error of the model is not estimated

selected_realization.final_mass_g  97.7
selected_realization.core_mass_g   ≈7.75885

coupled.stages
  label              temperature_k  crystallized_energy_fraction
  first hour         ≈296.134       ≈0.771846
  rest of the night  ≈295           1

stage_capacities
  label              elapsed_s  next_melt_capacity.available_total  next_melt_capacity.available_per_final_mass
  first hour         3600       ≈1137.84 to ≈1257.61 J              ≈11.6463 to ≈12.8722 J/g-final-article
  rest of the night  28800      ≈1474.18 to ≈1629.36 J              ≈15.0889 to ≈16.6772 J/g-final-article

scope
  - conditional selected recipe realization with common-temperature population feedback and separately allocated next-melt capacity

The JSON output (--format json) has more detail, also on: admitted, model_status, source_documents_verified, foam, binding, melting_dsc, crystallization_dsc, specific_sensible_capacity, selected_realization (part), thermal_inventory, coupled (part), stage_capacities (part), final_next_melt_capacity, numerical_scope, capsule_state, scope_limits
```

## `fchem meso foam-recharge`

Melting capacity a foam recovers between uses, from its recipe.

```text
fchem meso foam-recharge --illustrative | fchem meso foam-recharge [options] --foam ... | ... --weighed-article RECIPE RECORD
```

- **Claim class:** `Estimated`
- **Regime:** the applicability ranges the inputs declare; the command refuses outside them
- **Uncertainty:** declared input ranges only; the error of the model is not estimated
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** fchem.foam-recharge.v1: `schema`, `ok`, `model_status`, `authority`, `grants`, `evidence_origin`, `measured_data`, `scope`, `formulation_id`, `capsule_id`, `capsule_slot`, `specimen_state`, `transfer_assumption`, `recharge_cycle_index`, `recipe`, `pu_inputs`, `inventory`, `melting_reference`, `thermal_reduction`, `temperature`, `hold`, `classes`, `recovered_latent_fraction`, `uncrystallized_latent_fraction`, `never_nucleated_latent_fraction`, `available_melting_total`, `available_melting_per_final_g`, `unrecharged_melting_total`, `unrecharged_melting_per_final_g`, `capacity_balance_residual`, `integrity_identified_set`, `retained_core_reservoirs`, `crystallization_heat`, `physical_recharge_claim`; fchem.recipe-foam-recharge.v1: `schema`, `ok`, `authority`, `admitted`, `model_status`, `grants`, `scope`, `physical_recharge_claim`, `source_documents_verified`, `foam`, `population_binding`, `inventory`, `model`, `population`, `stages`, `final`, `heterogeneity`, `capsule_state`, `scope_limits`; fchem.weighed-article-recharge.v1: `schema`, `ok`, `model_status`, `authority`, `admitted`, `grants`, `physical_recharge_claim`, `origin`, `recipe_blake3`, `weighing_record_blake3`, `formulation_id`, `composition`, `weighing`, `inventory`, `melting_dsc`, `population_binding`, `thermal_reduction`, `population`, `stages`, `final`, `capsule_integrity`, `retention_is_a_sourced_assumption`, `source_documents_verified`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DATA-COMPOSITION-ENCLOSURE`, `FCHEM-DATA-MARGINAL-COMPOSITION`, `FCHEM-GYM-WITNESS-SCOPE`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-ID-UNKNOWN-COMPOSITION`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-GRAPH-SIZE-CAP`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-IO-SMILES-STEREO-AMBIG`, `FCHEM-IO-SMILES-SYNTAX`, `FCHEM-IO-SMILES-VALENCE`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-CAPSULE-INTEGRITY`, `FCHEM-PROT-TAIL-UNBOUNDED`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-SCALAR-REDUCTION-UNADMITTED`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem meso foam-recharge --illustrative --time 600
fchem meso foam-recharge
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain inside-declared | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{capsule-crystallisation}
What would help: lab.sheet PROT-DSC-60; lab.sheet PROT-DSC-02

Regime: the applicability ranges the inputs declare; the command refuses outside them
Uncertainty: declared input ranges only; the error of the model is not estimated

available_melting_per_final_g        ≈20.3522 to ≈24.8423 J/g final article
available_melting_total              ≈2035.22 to ≈2455.19 J
unrecharged_melting_per_final_g      ≈17.4478 to ≈21.297 J/g final article
unrecharged_melting_total            ≈1744.78 to ≈2104.81 J
recovered_latent_fraction            ≈0.538419
inventory.batch_mass_g               100
inventory.capsule_mass_g             30
inventory.within_capsule_core_share  0.7 to 0.8 g/g capsule
inventory.retained_co2_fraction      0.2 to 0.4 (illustrative)
inventory.escaped_co2                0 to ≈1.16891 g
inventory.full_melting_total         3780 to 4560 J
inventory.full_melting_per_final_g   37.8 to ≈46.1393 J/g final article
temperature                          295 K (illustrative)
hold                                 600 s (illustrative)
physical_recharge_claim              Indeterminate

scope
  - conditional next-melt capacity under the reference protocol; not heat release or a contact-cooling prediction

The JSON output (--format json) has more detail, also on: model_status, evidence_origin, measured_data, formulation_id, capsule_id, capsule_slot, specimen_state, transfer_assumption, recharge_cycle_index, recipe, pu_inputs, melting_reference, thermal_reduction, classes, uncrystallized_latent_fraction, never_nucleated_latent_fraction, capacity_balance_residual, integrity_identified_set
```

## `fchem meso melt-window`

Compare melting heat for two feeds mixed together or kept separate over a range of recipes.

```text
fchem meso melt-window --first NAME G_MOL MELT_K J_G --second NAME G_MOL MELT_K J_G --first-share LOW HIGH --kelvin COLD HOT --source TEXT
```

- **Claim class:** `Estimated`
- **Regime:** fixed pressure, two pure crystals, one ideal liquid and constant heats of fusion
- **Uncertainty:** recipe tolerance and numerical bounds only, with pure properties fixed
- **Reads:** its arguments only
- **Payload:** `schema`, `comparison`, `gain_j_g`, `pooled_j_g`, `separate_j_g`, `inputs`, `witnesses`, `limitations`
- **Refuses with:** `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-OVERFLOW`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem meso melt-window --first A 100 300 200 --second B 100 320 200 --first-share 0.5 0.75 --kelvin 295 310 --source 'invented pair'
fchem meso melt-window
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain not-checked | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{ideal-binary-melt}
What would help: lab.sheet PROT-DSC-02

Regime: fixed pressure, two pure crystals, one ideal liquid and constant heats of fusion
Uncertainty: recipe tolerance and numerical bounds only, with pure properties fixed

comparison        separate-higher
gain_j_g.min      ≈-150 J/g
gain_j_g.max      ≈-100 J/g
pooled_j_g.min    0 J/g
pooled_j_g.max    0 J/g
separate_j_g.min  ≈100 J/g
separate_j_g.max  ≈150 J/g

witnesses
  at    first_share  cold.liquid  hot.liquid  pooled_j_g  separate_j_g  gain_j_g
  low   ≈0.5         1            1           0 J/g       ≈100 J/g      ≈-100 J/g
  high  ≈0.75        1            1           0 J/g       ≈150 J/g      ≈-150 J/g

limitations
  - Gain is mixed minus separate in J/g of the two feeds at the same recipe. Heat already taken up by the cold endpoint is unavailable.
  - One ideal liquid, pure crystals, constant heats of fusion and fixed pressure. Liquid amounts are mass fractions of the whole charge.
  - The sweep covers the stated mass fractions. Bounds include numerical rounding. Pure properties are held fixed and model error is unknown.
  - No sensible heat, shell, kinetics, cooling or recharge. Compare matched heating scans and phase fractions before choosing a construction.

The JSON output (--format json) has more detail, also on: inputs, witnesses (part)
```

## `fchem meso melt-recipes`

Find every scale setting that covers several melting heat targets despite weighing error.

```text
fchem meso melt-recipes --first NAME G_MOL MELT_K J_G --second NAME G_MOL MELT_K J_G --batch-g G --step-g G --error-g G --window COLD_K HOT_K MIN_J_G [--window ...] --source TEXT
```

- **Claim class:** `Estimated`
- **Regime:** fixed pressure, two pure crystals, one ideal liquid and constant heats of fusion
- **Uncertainty:** independent absolute mass errors and numerical bounds. Pure properties and heat targets held fixed
- **Reads:** its arguments only
- **Payload:** `schema`, `inputs`, `batch_steps`, `bands`, `limitations`
- **Refuses with:** `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-OVERFLOW`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem meso melt-recipes --first A 100 300 200 --second B 100 320 200 --batch-g 100 --step-g 1 --error-g 0.5 --window 250 310 110 --window 310 330 65 --source 'invented pair'
fchem meso melt-recipes
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain not-checked | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{ideal-binary-melt}
What would help: lab.sheet PROT-DSC-02

Regime: fixed pressure, two pure crystals, one ideal liquid and constant heats of fusion
Uncertainty: independent absolute mass errors and numerical bounds. Pure properties and heat targets held fixed

inputs.first.name   A
inputs.second.name  B
inputs.batch_g      100
inputs.step_g       1
inputs.error_g      0.5
batch_steps         100

inputs.windows
  cold_k  hot_k  minimum_j_g
  250     310    110
  310     330    65

bands
  low  high  pooled    separate  example.first_g  example.second_g
  1    12    can-miss  can-miss  6                94
  13   14    covers    can-miss  13               87
  15   55    can-miss  can-miss  35               65
  56   67    can-miss  covers    61               39
  68   99    can-miss  can-miss  83               17

limitations
  - Weigh the first feed in whole steps from low to high inclusive. The second gets the remaining steps. Each mass can vary independently by the stated error. Both must stay nonnegative.
  - Covers means every allowed weighing supplies every requested minimum. Can-miss means at least one weighing falls short. Unresolved leaves a numerical tie open.
  - Each example uses the middle setting rounded down. Its minima follow the input windows. The worst weighings can differ. Do not add them.
  - Equilibrium melting in J/g of actual combined feeds. One ideal liquid or separate pure feeds, pure crystals, fixed pressure and constant heats. No allowance for uncertain pure properties or model error.
  - Independent heating windows. No sensible heat, shell, rate, recharge or cooling claim. Check the chosen composition by matched heating scans and phase measurements.

The JSON output (--format json) has more detail, also on: inputs (part), bands (part)
```

## `fchem meso phase-stability`

Whether a blend stays one phase, or which phases two components form (Flory-Huggins).

```text
fchem meso phase-stability --segments N1 N2 [N3] --chi CHI12 [CHI13 CHI23] --feed PHI1 PHI2 [PHI3] --source TEXT [--max-boxes COUNT]
```

- **Claim class:** `Estimated`
- **Regime:** the Flory-Huggins model with the declared segment numbers and a chi that does not depend on composition; nothing checks that a real blend follows it
- **Uncertainty:** declared input ranges only; the error of the model is not estimated
- **Reads:** its arguments only
- **Payload:** `schema`, `model`, `parameter_source`, `colour`, `admitted`, `verdict`, `phases` (sometimes), `note` (sometimes), `trial_composition` (sometimes), `tangent_plane_distance` (sometimes), `local_curvature`, `transient_refusal`, `boxes_checked`
- **Refuses with:** `FCHEM-CLM-BOUND-UNPROVEN`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-SPINODAL-UNREGULARIZED`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem meso phase-stability --segments 100 100 --chi 0.05 --feed 1/2 1/2 --source 'synthetic symmetric blend'
fchem meso phase-stability
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain not-checked | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{flory-huggins}
What would help: no step is known (NoKnownIdentifyingAction)

Regime: the Flory-Huggins model with the declared segment numbers and a chi that does not depend on composition; nothing checks that a real blend follows it
Uncertainty: declared input ranges only; the error of the model is not estimated

model                   flory-huggins
parameter_source        synthetic symmetric blend
admitted                no
verdict                 splits
trial_composition       0.25, 0.75
tangent_plane_distance  ≈-0.00181688, ≈-0.00181688
local_curvature         spinodal
transient_refusal       FCHEM-RUNG-SPINODAL-UNREGULARIZED
boxes_checked           2

phases
  component_1                 component_2                 share_of_volume
  ≈0.00718784 to ≈0.00718808  ≈0.992812                   ≈0.5
  ≈0.992812                   ≈0.00718784 to ≈0.00718808  ≈0.5
```

## `fchem meso touch`

How much heat a foam of your own takes up from the skin, and how much of it by melting.

```text
fchem meso touch --thickness-mm MM --conductivity W_MK --density KG_M3 --heat-capacity J_GK [--pcm-share SHARE --melting ONSET_C END_C --fusion-heat J_G | --pcm-share SHARE --ideal-pair FIRST_SHARE --first NAME G_MOL MELT_K J_G --second NAME G_MOL MELT_K J_G | --instantaneous-scan FILE|- --cycle N --scan-gain G --scan-mass-mg MG] --start START_C --skin SKIN_C --resistance M2K_W --source TEXT [--seconds SECONDS...]
```

- **Claim class:** `Estimated`
- **Regime:** a contact resistance that does not change, an insulated back, and melting without delay
- **Uncertainty:** the numerical error of each heat; the errors of the inputs and of the model are not included
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** `schema`, `model`, `colour`, `admitted`, `layer`, `contact`, `source`, `scan` (sometimes), `after`, `most_kj_m2`, `limitations`; `schema`, `model`, `colour`, `admitted`, `layer`, `contact`, `source`, `pair`, `after`, `most_kj_m2`, `limitations`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DATA-COMPOSITION-ENCLOSURE`, `FCHEM-DUR-SERVICE-LIFE`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-BASELINE-UNSTATED`, `FCHEM-PROT-EXTRACT-UNDEFINED`, `FCHEM-PROT-MASS-MISSING`, `FCHEM-PROT-OVERLAP`, `FCHEM-PROT-TAIL-UNBOUNDED`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem meso touch --thickness-mm 25 --conductivity 0.039 --density 118.2 --heat-capacity 1.62 --pcm-share 0.1 --melting 26 28.6 --fusion-heat 150 --start 22 --skin 34 --resistance 0.03 --source 'invented foam'
fchem meso touch
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain not-checked | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{melting-slab}
What would help: lab.sheet PROT-TOUCH-02; lab.sheet PROT-DSC-02

Regime: a contact resistance that does not change, an insulated back, and melting without delay
Uncertainty: the numerical error of each heat; the errors of the inputs and of the model are not included

after
  seconds  heat_kj_m2  numerical_error_kj_m2  if_nothing_melted_kj_m2  melted_share  heat_flow_w_m2  heat_flow_error_w_m2  surface_c  surface_error_c  cells
  60       8.5146      0.0056                 6.8582                   0.0699        98.01           1.90                  31.06      0.07             1024
  1800     62.2761     0.0416                 44.5002                  0.6676        18.00           0.51                  33.46      0.03             128
  28800    101.7701    0.0104                 57.4451                  1.0000        0.00            0.02                  34.00      0.02             4

most_kj_m2  101.7702

limitations
  - The skin keeps one temperature, as if blood flow replaced all the heat it gives. Skin that cools gives less.
  - The resistance stands for cover, air gaps and pressure, and it does not change. Only a measurement on your construction gives it.
  - Heat flows straight into the layer, and none leaves at its back or its sides. The weight on a foam makes it thinner and denser: give thickness, density and conductivity as they are under it.
  - The material melts without delay, evenly between the two temperatures of --melting. What melts below the temperature of --start counts as melted before the touch.
  - The numerical error is the error of the calculation only. Repeat the question with the ends of your ranges to see what the errors of the inputs do.
  - Heat taken up is not a comfort or coolness rating.

The JSON output (--format json) has more detail, also on: model, admitted, layer, contact, source
```

## `fchem migrate recipe`

What a cure leaves loose in a film, and how much of it gets out.

```text
fchem migrate recipe --film-basis ... --conversion ... --network-bin ... [options] --bound-pu --recipe FILE ...
```

- **Claim class:** `Estimated`
- **Regime:** equal reactivity, random A-B bonds, no loops; one sealed face, and one face where everything that arrives is taken up; no swelling, evaporation or reaction
- **Uncertainty:** the stated ranges and the rounding; the error of the models is not estimated
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** `schema`, `ok`, `model_status`, `authority`, `admitted`, `grants`, `arguments`, `bound_pu`, `physical_binding`, `network`, `mobile_inventory`, `transport`, `film_density`, `scope_limits`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DATA-COMPOSITION-ENCLOSURE`, `FCHEM-DATA-MARGINAL-COMPOSITION`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-ID-UNKNOWN-COMPOSITION`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-GRAPH-SIZE-CAP`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-IO-SMILES-STEREO-AMBIG`, `FCHEM-IO-SMILES-SYNTAX`, `FCHEM-IO-SMILES-VALENCE`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-TAIL-UNBOUNDED`, `FCHEM-RUNG-DIFFUSION-KIND`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-SOURCE-UNRESOLVED`, `FCHEM-RUNG-TRANSPORT-KINEMATICS`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem migrate recipe --film-basis retained-batch 'made up: nothing evaporates' --inventory-source 'the recipe and the cure below' --select-nominals --conversion 0.8 0.95 illustrative 'made up: share of the groups that have reacted' --functionality polyol 3 'a triol' --functionality isocyanate 3 'a trimer' --area-m2 5.5 --thickness-m 0.00005 --temperature-k 300 --time-s 2592000 --state cured --face top --fixed-domain 1 1 1 0 'does not swell' --model finite-slab --experiment-source 'made up: a cloth takes up all that arrives' --diffusion-semantics fick-mutual polymer mass-per-current-volume --network-bin polyol 3 loose-polyol 1/100000000000000000 1/1000000000000000 illustrative 'made up' --bin-support loose-polyol 290 310 0 100 cured 'made up' --bin-assumption loose-polyol 'moves as a whole molecule' 'no longer reacts' --network-bin isocyanate 3 loose-isocyanate 1/100000000000000000 1/1000000000000000 illustrative 'made up' --bin-support loose-isocyanate 290 310 0 100 cured 'made up' --bin-assumption loose-isocyanate 'moves as a whole molecule' 'no longer reacts' --bound-pu --recipe annex/fchem-rung-meso/tests/data/recipe-network-migration/illustrative-ratio.toml --batch-g 300 --residual-water-g 0 0 illustrative 'made up: dry ingredients'
fchem migrate recipe
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain inside-declared | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{ideal-network}, NoCalibrationRecord{migrant-transport}
What would help: lab.sheet PROT-SOL-01; lab.sheet PROT-MIG-01

Regime: equal reactivity, random A-B bonds, no loops; one sealed face, and one face where everything that arrives is taken up; no swelling, evaporation or reaction
Uncertainty: the stated ranges and the rounding; the error of the models is not estimated

transport.accumulation_kg_m2                 ≈9.13693e-7 to ≈0.000798772 kg/m^2
transport.transferred_mass                   ≈5.02531e-6 to ≈0.00439325 kg
mobile_inventory.feasible_chemical_sol_mass  ≈4.37382e-5 to ≈0.0046875 kg
physical_binding.batch_mass                  300 g
physical_binding.film_mass                   0.3 kg
film_density                                 ≈1090.91 kg/m^3
network.regime                               gel-throughout
network.scission.status                      absent

transport.species
  id                initial_mass                   fraction_transferred    transferred_mass
  loose-isocyanate  ≈2.3239e-5 to ≈0.00249057 kg   ≈0.114895 to ≈0.937226  ≈2.67005e-6 to ≈0.00233422 kg
  loose-polyol      ≈2.04992e-5 to ≈0.00219693 kg  ≈0.114895 to ≈0.937226  ≈2.35526e-6 to ≈0.00205902 kg

The JSON output (--format json) has more detail, also on: model_status, admitted, arguments, bound_pu, physical_binding (part), network (part), mobile_inventory (part), transport (part), scope_limits
```

## `fchem migrate recipe-history`

Where the loose part of a coating goes while it is covered, wiped and used, from its recipe.

```text
fchem migrate recipe-history --film-basis ... --conversion ... --network-bin ... --bound-pu --recipe FILE ... --film ... [--history ...]
```

- **Claim class:** `Estimated`
- **Regime:** equal reactivity, random A-B bonds, no loops; an even film that neither swells nor reacts, and the declared surroundings on both faces
- **Uncertainty:** the history follows one chosen case, and the ranges from the recipe stand beside it; local time-step errors and a 2N Richardson spatial grid-error estimate are reported, while the error of the physical model is not estimated
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** `schema`, `ok`, `model_status`, `authority`, `admitted`, `grants`, `arguments`, `recipe_inventory`, `film_transport`, `film_density`, `scope_limits`; `schema`, `ok`, `model_status`, `authority`, `admitted`, `grants`, `arguments`, `initial`, `history`, `scope_limits`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DATA-COMPOSITION-ENCLOSURE`, `FCHEM-DATA-MARGINAL-COMPOSITION`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-ID-UNKNOWN-COMPOSITION`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-GRAPH-SIZE-CAP`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-IO-SMILES-STEREO-AMBIG`, `FCHEM-IO-SMILES-SYNTAX`, `FCHEM-IO-SMILES-VALENCE`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-TAIL-UNBOUNDED`, `FCHEM-RUNG-DIFFUSION-KIND`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-SOURCE-UNRESOLVED`, `FCHEM-RUNG-SPINODAL-UNREGULARIZED`, `FCHEM-RUNG-TRANSPORT-KINEMATICS`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem migrate recipe-history --film-basis retained-batch 'made up: nothing evaporates' --inventory-source 'the recipe and the cure below' --select-nominals --conversion 0.8 0.95 illustrative 'made up: share of the groups that have reacted' --functionality polyol 3 'a triol' --functionality isocyanate 3 'a trimer' --diffusion-semantics fick-mutual polymer mass-per-current-volume --network-bin polyol 3 loose-polyol 1/100000000000000000 1/1000000000000000 illustrative 'made up' --bin-support loose-polyol 290 310 0 100 cured 'made up' --bin-assumption loose-polyol 'moves as a whole molecule' 'no longer reacts' --network-bin isocyanate 3 loose-isocyanate 1/100000000000000000 1/1000000000000000 illustrative 'made up' --bin-support loose-isocyanate 290 310 0 100 cured 'made up' --bin-assumption loose-isocyanate 'moves as a whole molecule' 'no longer reacts' --bound-pu --recipe annex/fchem-rung-meso/tests/data/recipe-network-migration/illustrative-ratio.toml --batch-g 300 --residual-water-g 0 0 illustrative 'made up: dry ingredients' --film --area-m2 5.5 --thickness-m 0.00005 --cells 32 --temperature-k 300 --state cured --geometry-source 'made up: one even coat' --fixed-domain 1 1 1 0 'does not swell' --time-s 2592000 --time-control 1 43200 0.001 1e-6 1e-12 1e-12 100000 --select loose-polyol most 1/1000000000000000 'the least complete cure, and one coefficient from the range' --stable-gamma loose-polyol 1 1 illustrative 'made up: stays mixed with the film' --sealed loose-polyol substrate 'the part below lets nothing through' --reservoir loose-polyol top counterface 0.000275 0 1 0.000001 'made up: a foil as thick as the film' --select loose-isocyanate most 1/5000000000000000 'the least complete cure, and one coefficient from the range' --stable-gamma loose-isocyanate 1 1 illustrative 'made up: stays mixed with the film' --sealed loose-isocyanate substrate 'the part below lets nothing through' --reservoir loose-isocyanate top counterface 0.000275 0 1 0.000001 'made up: a foil as thick as the film' --history --change-boundary top 'the foil comes off, and a cloth lies on the film' --sink loose-polyol top counterface 'made up: takes up all that arrives' --sink loose-isocyanate top counterface 'made up: takes up all that arrives' --end-boundary --advance 2592000
fchem migrate recipe-history
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain inside-declared | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{ideal-network}, NoCalibrationRecord{migrant-transport}
What would help: lab.sheet PROT-SOL-01; lab.sheet PROT-MIG-01

Regime: equal reactivity, random A-B bonds, no loops; an even film that neither swells nor reacts, and the declared surroundings on both faces
Uncertainty: the history follows one chosen case, and the ranges from the recipe stand beside it; local time-step errors and a 2N Richardson spatial grid-error estimate are reported, while the error of the physical model is not estimated

history.result.elapsed                       5184000 s
history.result.grid_resolved                 yes
history.result.grid_warnings                 none
initial.film_transport.result.duration       2592000 s
initial.film_density                         ≈1090.91 kg/m^3
initial.film_transport.result.grid_resolved  yes
initial.film_transport.result.grid_warnings  none

history.result.species
  id                film_mass_kg  substrate_mass_kg  top_mass_kg   grid_error_estimate.top_error_kg  grid_error_estimate.resolved  wiped_mass_kg  retired_mass_kg
  loose-isocyanate  ≈0.000858551  0                  ≈0.000734995  ≈1.85784e-7                       yes                           0              ≈0.00089702
  loose-polyol      ≈6.99486e-5   0                  ≈0.0010386    ≈4.45983e-8                       yes                           0              ≈0.00108839

initial.film_transport.result.species
  id                film_mass_kg  substrate_mass_kg  top_mass_kg  grid_error_estimate.top_error_kg  grid_error_estimate.resolved
  loose-isocyanate  ≈0.00159355   0                  ≈0.00089702  ≈7.40583e-8                       yes
  loose-polyol      ≈0.00110854   0                  ≈0.00108839  ≈5.76762e-9                       yes

The JSON output (--format json) has more detail, also on: model_status, admitted, arguments, initial (part), history (part), scope_limits
```

## `fchem migrate ledger`

Book declared reactions and transfers of migrants, with exact balances.

```text
fchem migrate ledger --input FILE|-
```

- **Claim class:** `Estimated`
- **Regime:** molar bookkeeping of declared transitions; no rate is predicted from chemistry
- **Uncertainty:** exact balances for the ledger, numerical bounds for film transport; the error of the model is not estimated
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** `records`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DUR-TRANSITION-UNDECLARED`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-PLATEAU-PREMISE`, `FCHEM-RUNG-SLOT-SEMANTICS`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem migrate ledger --input annex/fchem-durability/examples/inputs/hydrolysis.ledger
fchem migrate ledger
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain not-checked | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{migrant-extents}
What would help: lab.sheet PROT-MIG-01

Regime: molar bookkeeping of declared transitions; no rate is predicted from chemistry
Uncertainty: exact balances for the ledger, numerical bounds for film transport; the error of the model is not estimated

records.last.payload.balances
  species  location  initial     current      transfer_delta  binding_delta  reaction_delta  residual
  acid     bulk      0 mol       0.00015 mol  -0.00005 mol    0 mol          0.0002 mol      0 mol
  acid     wipe      0 mol       0.00005 mol  0.00005 mol     0 mol          0 mol           0 mol
  alcohol  bulk      0 mol       0.0002 mol   0 mol           0 mol          0.0002 mol      0 mol
  ester    bulk      0.001 mol   0.0008 mol   0 mol           0 mol          -0.0002 mol     0 mol
  water    bulk      0.0005 mol  0.0003 mol   0 mol           0 mol          -0.0002 mol     0 mol

records.last.payload.species_balance_closed               yes
records.last.payload.element_and_charge_closed            yes
records.last.payload.reaction_structure.conserved_totals[0].acid@bulk  1
records.last.payload.reaction_structure.conserved_totals[0].alcohol@bulk  -1
records.last.payload.reaction_structure.conserved_totals[1].acid@bulk  1
records.last.payload.reaction_structure.conserved_totals[1].ester@bulk  1
records.last.payload.reaction_structure.conserved_totals[2].acid@bulk  1
records.last.payload.reaction_structure.conserved_totals[2].water@bulk  1
records.last.payload.reaction_structure.complexes         2
records.last.payload.reaction_structure.linkage_classes   1
records.last.payload.reaction_structure.rank              1
records.last.payload.reaction_structure.deficiency        0
records.last.payload.reaction_structure.weakly_reversible  no
records.last.payload.reaction_structure.verdict           no-positive-equilibrium
records.last.payload.reaction_structure.kinetics_premise  mass-action

records.last.payload.reaction_structure.scope
  - declared reactions and bindings; transfers excluded

The JSON output (--format json) has more detail, also on: records (part)
```

## `fchem migrate film`

Carry a booked inventory through a film into its surroundings.

```text
fchem migrate film --ledger FILE --transport FILE
```

- **Claim class:** `Estimated`
- **Regime:** molar bookkeeping of declared transitions; no rate is predicted from chemistry
- **Uncertainty:** exact balances for the ledger; local time-error estimates in every transport segment; a 2N Richardson spatial grid-error estimate and fixed-domain kinematic floor on the initial segment record only (continuing history advances are not 2N-checked); the error of the physical model is not estimated
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** `records`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DUR-TRANSITION-UNDECLARED`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-RUNG-DIFFUSION-KIND`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-PLATEAU-PREMISE`, `FCHEM-RUNG-SLOT-SEMANTICS`, `FCHEM-RUNG-SOURCE-UNRESOLVED`, `FCHEM-RUNG-SPINODAL-UNREGULARIZED`, `FCHEM-RUNG-TRANSPORT-KINEMATICS`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem migrate film --ledger annex/fchem-durability/examples/inputs/hydrolysis.ledger --transport annex/fchem-durability/examples/inputs/hydrolysis-film.transport
fchem migrate film
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain inside-declared | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{migrant-transport}
What would help: lab.sheet PROT-MIG-01

Regime: molar bookkeeping of declared transitions; no rate is predicted from chemistry
Uncertainty: exact balances for the ledger; local time-error estimates in every transport segment; a 2N Richardson spatial grid-error estimate and fixed-domain kinematic floor on the initial segment record only (continuing history advances are not 2N-checked); the error of the physical model is not estimated

records.last.payload.duration_s     3600
records.last.payload.grid_resolved  yes
records.last.payload.grid_warnings  none

records.last.payload.species
  id       selected_d_m2_s  top.kind   top.reservoir  bulk_mol      substrate_mol  top_mol       grid_error_estimate.top_error_mol  grid_error_estimate.resolved
  acid     ≈1e-13           partition  medium         ≈0.000122708  0              ≈2.72918e-5   ≈6.89059e-9                        yes
  alcohol  ≈1e-12           partition  medium         ≈0.000115401  0              ≈8.45986e-5   ≈9.84879e-10                       yes
  ester    ≈1e-14           partition  medium         ≈0.00074885   0              ≈5.11504e-5   ≈1.8729e-7                         yes
  water    ≈2e-12           partition  medium         ≈0.000155652  0              ≈0.000144348  ≈5.99809e-10                       yes

records.last.payload.retained
  species  location  amount   unit  reason
  acid     wipe      0.00005  mol   the already removed 1/20000 mol acid remains in the earlier used wipe and does not re-enter this contact

records.last.payload.numerical_species_balance
  species  initial_mol  final_mol  residual_mol   relative_error
  acid     0.0002       ≈0.0002    ≈2.71051e-20   ≈1.35525e-16
  alcohol  0.0002       ≈0.0002    ≈-1.35525e-19  ≈6.77626e-16
  ester    0.0008       ≈0.0008    ≈-2.1684e-19   ≈2.71051e-16
  water    0.0003       ≈0.0003    ≈-5.42101e-20  ≈1.807e-16

The JSON output (--format json) has more detail, also on: records (part)
```

## `fchem screen melting`

Melting temperature of a straight chain from one or two measured neighbours.

```text
fchem screen melting STRUCTURE --reference STRUCTURE=KELVIN [--reference STRUCTURE=KELVIN ...] [--exploratory]
```

- **Claim class:** `Estimated`
- **Regime:** even acids and even primary alcohols from C6 to C24; alkanes and odd alcohols are exploratory
- **Uncertainty:** past errors of the rule and the effect of a 0.5 K reference error; neither bounds this estimate
- **Reads:** its arguments only
- **Payload:** `schema`, `target`, `tm_K`, `tm_K_exact`, `if_references_are_off`, `method`, `exploratory`, `references`, `references_not_used`, `worst_past_error_K`, `past_errors`, `exposure`, `rule`, `limitations`
- **Refuses with:** `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-IO-GRAPH-SIZE-CAP`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-IO-SMILES-STEREO-AMBIG`, `FCHEM-IO-SMILES-SYNTAX`, `FCHEM-IO-SMILES-VALENCE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-SOURCE-UNRESOLVED`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem screen melting acid:14 --reference acid:12=317 --reference acid:16=336
fchem screen melting
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain inside | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{neighbour-melting-rule}
What would help: lab.sheet PROT-DSC-02

Regime: even acids and even primary alcohols from C6 to C24; alkanes and odd alcohols are exploratory
Uncertainty: past errors of the rule and the effect of a 0.5 K reference error; neither bounds this estimate

tm_K                            327.53
if_references_are_off.by_K      0.50
if_references_are_off.lo_K      327.02
if_references_are_off.hi_K      328.03
if_references_are_off.exact_lo  ≈327.022
if_references_are_off.exact_hi  ≈328.034
method                          two neighbours, target between them
exploratory                     no
worst_past_error_K              5.03

references
  structure  smiles                 tm_K
  acid C12   CCCCCCCCCCCC(=O)O      317
  acid C16   CCCCCCCCCCCCCCCC(=O)O  336

past_errors
  panel     setup                                                                                compared_with  placed_like_these  mean_abs_error_K  worst_K  within_K  hits  of  scored_this_structure  missed_this_structure
  even_two  acids and alcohols together, two references, the nearest of C10, C12, C14, C16, C18  Bradley        yes                1.45              5.03     3.00      18    20  yes                    no

limitations
  - This is a model estimate, not a measurement. The past errors come from structures whose melting temperatures were already known when the rule was chosen. They do not bound the error here.
  - Each past error is the score of a set of chains that includes this family and carbon parity, estimated from as many references. Where placed_like_these is false, the set has no chain of this family and parity whose references lay on this side with the nearer one at this distance. The scores are copied from the study, and records that share structures are not separate evidence.
  - The reference temperatures must belong to comparable solids at ambient pressure. This program cannot check that.
  - It says nothing about fusion heat, polymorphs, supercooling or a commercial lot.

The JSON output (--format json) has more detail, also on: target, tm_K_exact, references_not_used, exposure, rule
```

## `fchem screen virial`

Second virial coefficient and Boyle temperature of a gas from a frozen dimer calculation.

```text
fchem screen virial SMILES --kelvin T
```

- **Claim class:** `Estimated`
- **Regime:** isolated rigid pairs, a closed core below 2.4 angstroms and zero tail beyond 14. N2 from 20 K and H2 from 8 K to 5000 K
- **Uncertainty:** changes with basis, angular and radial rules and omission of electron correlation. No physical error bound is available
- **Reads:** its arguments only
- **Payload:** `schema`, `target`, `T_K`, `range_K`, `model`, `primary`, `sensitivity`, `quadrature_32`, `basis`, `angular`, `hf`, `grids`, `original_fluid_screen`, `limitations`
- **Refuses with:** `FCHEM-IO-GRAPH-SIZE-CAP`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-IO-SMILES-STEREO-AMBIG`, `FCHEM-IO-SMILES-SYNTAX`, `FCHEM-IO-SMILES-VALENCE`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-SOURCE-UNRESOLVED`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem screen virial 'N#N' --kelvin 400
fchem screen virial
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain not-checked | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{rigid-pair-virial}
What would help: no step is known (NoKnownIdentifyingAction)

Regime: isolated rigid pairs, a closed core below 2.4 angstroms and zero tail beyond 14. N2 from 20 K and H2 from 8 K to 5000 K
Uncertainty: changes with basis, angular and radial rules and omission of electron correlation. No physical error bound is available

target.formula                               N2
T_K                                          400
model                                        rigid classical Mayer integral, counterpoise DF-MP2/aug-cc-pVTZ, 24 orientations, 16 radial nodes per interval
primary.B2_cm3_mol                           ≈-2.29536
primary.repulsion_cm3_mol                    ≈49.0697
primary.attraction_magnitude_cm3_mol         ≈51.365
primary.Boyle_K                              ≈418.713
sensitivity.sign                             sensitive to basis or orientation rule
sensitivity.mean_energy_first_B2_cm3_mol     ≈7.013
sensitivity.mean_energy_first_shift_cm3_mol  ≈9.30835
quadrature_32.B2_cm3_mol                     ≈-2.29536
quadrature_32.repulsion_cm3_mol              ≈49.0695
quadrature_32.attraction_magnitude_cm3_mol   ≈51.3648
quadrature_32.Boyle_K                        ≈418.713
basis.B2_cm3_mol                             ≈3.93884
basis.repulsion_cm3_mol                      ≈51.0672
basis.attraction_magnitude_cm3_mol           ≈47.1283
basis.Boyle_K                                ≈368.85
angular.B2_cm3_mol                           ≈-2.33531
angular.repulsion_cm3_mol                    ≈49.0526
angular.attraction_magnitude_cm3_mol         ≈51.3879
angular.Boyle_K                              ≈419.044
hf.B2_cm3_mol                                ≈72.7452
hf.repulsion_cm3_mol                         ≈73.814
hf.attraction_magnitude_cm3_mol              ≈1.06879
original_fluid_screen                        N2 missed all three fluid targets (0/3).

limitations
  - Estimated for classical rigid rotors. The grids contain computed pair energies. No measured phase property enters this calculation.
  - The core is closed below 2.4 angstroms. The potential is zero beyond 14 angstroms. Nuclear quantum effects, bond flexibility and many-body interactions are omitted.
  - The sign check compares the primary MP2 result with radial, angular and basis controls. The spread cannot bound physical error.
  - The Boyle temperature is the model zero of B2. It describes dilute gas behavior only. Check B2 with independent low-density pressure measurements.

The JSON output (--format json) has more detail, also on: target (part), range_K, grids
```

## `fchem screen fusion`

Find the last melting crystal and its fusion heat from molar functions or finite-cell energies.

```text
fchem screen fusion FILE|- --origin computed|measured|calibrated|synthetic --source TEXT
```

- **Claim class:** `Estimated`
- **Regime:** continuous phase branches on a common reference, nonnegative heat capacities and positive heat of fusion
- **Uncertainty:** outer bounds conditional on the supplied ranges or exact list of cell states. No allowance for omitted forms, Hamiltonian errors or finite-size bias
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** `schema`, `target`, `origin`, `source`, `pressure_Pa`, `grid_K`, `tm_K`, `fusion_J_mol`, `possible_last`, `earlier`, `dominated`, `liquid`, `crystals`, `limits`; `schema`, `target`, `origin`, `source`, `pressure_Pa`, `grid_K`, `molecules_per_cell`, `tm_K`, `fusion_J_mol`, `possible_last`, `earlier`, `limits`
- **Refuses with:** `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-ISOTOPE-CONVENTION`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-GRAPH-SIZE-CAP`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-IO-SMILES-STEREO-AMBIG`, `FCHEM-IO-SMILES-SYNTAX`, `FCHEM-IO-SMILES-VALENCE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem screen fusion annex/fchem-cli/examples/inputs/two-solids.json --origin synthetic --source 'invented phases'
fchem screen fusion
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain not-checked | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{phase-functions}
What would help: lab.sheet PROT-DSC-02

Regime: continuous phase branches on a common reference, nonnegative heat capacities and positive heat of fusion
Uncertainty: outer bounds conditional on the supplied ranges or exact list of cell states. No allowance for omitted forms, Hamiltonian errors or finite-size bias

target.smiles  CCCCCC(=O)O
origin         synthetic
source         invented phases
pressure_Pa    101325
tm_K           312.5
fusion_J_mol   7500
earlier        alpha
dominated      none
limits         The graph identifies one substance. All phase functions come from the declared source on a common pressure, energy and entropy reference., Complete condensed phases, nonnegative heat capacities and positive fusion heat are assumed. A candidate is not proof of phase identity., Heat refers to the last crystal melting. It excludes earlier solid transitions and says nothing about rate, supercooling or bulk convergence.

possible_last
  crystal  tm_K   fusion_J_mol
  beta     312.5  7500

limits
  - The graph identifies one substance. All phase functions come from the declared source on a common pressure, energy and entropy reference.
  - Complete condensed phases, nonnegative heat capacities and positive fusion heat are assumed. A candidate is not proof of phase identity.
  - Heat refers to the last crystal melting. It excludes earlier solid transitions and says nothing about rate, supercooling or bulk convergence.

The JSON output (--format json) has more detail, also on: target (part), grid_K, possible_last (part), liquid, crystals
```

## `fchem screen liquidus`

Which whole mole portions minimize the last-melt temperature under ingredient limits.

```text
fchem screen liquidus FILE|- --origin computed|measured|calibrated|synthetic --source TEXT [--fractions] [--solidus] [--heat-from START_K] [--batch-g GRAMS]
```

- **Claim class:** `Estimated`
- **Regime:** one ideal liquid or a strictly convex binary regular liquid, separate pure crystals, common temperature support and positive partial fusion enthalpies
- **Uncertainty:** necessary and sufficient caps conditional on simultaneous input bounds. No allowance for omitted phases, errors in the activity model or bulk convergence
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** `schema`, `origin`, `source`, `pressure_Pa`, `total_parts`, `target_K`, `batch` (sometimes), `heating` (sometimes), `at_target`, `best_liquidus_K`, `recipe_liquidus_K`, `recipe`, `solidus` (sometimes), `fractions` (sometimes), `liquid_interaction_J_mol` (sometimes), `limits`; `schema`, `origin`, `source`, `pressure_Pa`, `total_parts`, `target_K`, `batch` (sometimes), `heating` (sometimes), `at_target`, `best_liquidus_K`, `recipe_liquidus_K`, `recipe`, `solidus` (sometimes), `fractions` (sometimes), `liquid_interaction_J_mol` (sometimes), `limits`, `cells`
- **Refuses with:** `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-ISOTOPE-CONVENTION`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-GRAPH-SIZE-CAP`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-IO-SMILES-STEREO-AMBIG`, `FCHEM-IO-SMILES-SYNTAX`, `FCHEM-IO-SMILES-VALENCE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem screen liquidus annex/fchem-cli/examples/inputs/four-solids.json --origin synthetic --source 'invented mixture'
fchem screen liquidus
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain not-checked | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{phase-functions}, NoCalibrationRecord{liquid-activity-pure-crystals}
What would help: lab.sheet PROT-DSC-02

Regime: one ideal liquid or a strictly convex binary regular liquid, separate pure crystals, common temperature support and positive partial fusion enthalpies
Uncertainty: necessary and sufficient caps conditional on simultaneous input bounds. No allowance for omitted phases, errors in the activity model or bulk convergence

origin             synthetic
source             invented mixture
pressure_Pa        101325
total_parts        100
target_K           235
at_target          supported
best_liquidus_K    232.890809 to 232.89081
recipe_liquidus_K  232.890809 to 232.89081
limits             Ideal homogeneous liquid and separate pure crystals at one pressure. Other solid phases, compounds, nonideal mixing and supercooling can change the result., Use equal mole portions. Intersect each target cap with that ingredient's allowed range and keep the exact total. Sufficient caps work for all supplied bounds. Passing only the necessary caps leaves the target unresolved., The recipe attains the upper bound on the lowest liquidus. Its possible last crystals refer only to that recipe. A temperature exactly on a boundary does not imply a liquid fraction., Conditional on supplied phase functions and complete phase lists. No latent heat, rate, lot performance or bulk convergence is inferred.

recipe
  smiles       min_parts  max_parts  parts  sufficient_cap  necessary_cap  possible_last
  CCCC(=O)O    0          100        25     26              26             alpha
  CCC(=O)O     0          100        25     26              26             alpha
  CC(C)C(=O)O  0          100        25     26              26             alpha
  CC(=O)O      0          100        25     26              26             alpha

limits
  - Ideal homogeneous liquid and separate pure crystals at one pressure. Other solid phases, compounds, nonideal mixing and supercooling can change the result.
  - Use equal mole portions. Intersect each target cap with that ingredient's allowed range and keep the exact total. Sufficient caps work for all supplied bounds. Passing only the necessary caps leaves the target unresolved.
  - The recipe attains the upper bound on the lowest liquidus. Its possible last crystals refer only to that recipe. A temperature exactly on a boundary does not imply a liquid fraction.
  - Conditional on supplied phase functions and complete phase lists. No latent heat, rate, lot performance or bulk convergence is inferred.

The JSON output (--format json) has more detail, also on: recipe (part)
```

## `fchem decide touch contact`

Whether a rival foam takes up more heat on touch than the reference foam.

```text
fchem decide touch contact MELTING_C FUSION_J_G --errors K J_G [--reference-errors K J_G] [--seconds 60|1800|28800]
```

- **Claim class:** `Estimated`
- **Regime:** the study's grid: 18 to 38 °C and 50 to 250 J/g for contact, freezing at 20 to 28 °C for recharge
- **Uncertainty:** the error ranges on the command line; the error of the slab model is not included
- **Reads:** its arguments only
- **Payload:** `schema`, `question`, `requirement`, `verdict`, `at_center`, `difference`, `flipping`, `distance_to_change`, `inputs`, `source`, `limitations`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-OVERFLOW`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-SOURCE-UNRESOLVED`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem decide touch contact 26.19 113.4 --errors 0.20 2
fchem decide touch contact
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Ordinal | domain inside | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{melting-slab}
What would help: lab.sheet PROT-TOUCH-02; lab.sheet PROT-DSC-02

Regime: the study's grid: 18 to 38 °C and 50 to 250 J/g for contact, freezing at 20 to 28 °C for recharge
Uncertainty: the error ranges on the command line; the error of the slab model is not included

requirement                                  In 1800 s of contact the rival foam takes up more heat than the reference foam.
verdict                                      Indeterminate
at_center                                    rival
difference.units                             rival minus reference, kJ/m2
difference.center                            0.461562
difference.allowance                         0.096000
difference.lo                                -0.136805
difference.hi                                1.060156
difference.exact_center                      0.46156272
difference.exact_lo                          -0.13680416
difference.exact_hi                          1.060156
distance_to_change.melting_K.down.distance   3.619
distance_to_change.melting_K.down.at         boundary
distance_to_change.melting_K.up.distance     0.323
distance_to_change.melting_K.up.at           boundary
distance_to_change.fusion_J_g.down.distance  4.138
distance_to_change.fusion_J_g.down.at        boundary
distance_to_change.fusion_J_g.up.distance    136.600
distance_to_change.fusion_J_g.up.at          edge

flipping
  input       error     matters  settles_at  open_at
  melting_K   0.200000  yes      0.100000    0.110000
  fusion_J_g  2.000000  yes      0.700000    0.800000

limitations
  - The heat and recharge values are a table. A Python slab model computed it for one assumed scenario; no Rust kernel did. The assumptions are in the scenario file.
  - The range includes difference.allowance, the largest error found when the table was checked against the same model on a finer grid. It was measured at those points and is not a bound.
  - The error of the model itself is unknown and not included. The verdict holds for this model and these error ranges only.
  - Each settles_at assumes that the center values stay as given. A new measurement with another center value is a new question.
  - Each distance_to_change moves one input with every other at its center value, without the allowance. Errors that act together can change the answer sooner.
  - The reference is the foam that the study declares, so its values count as exact. For a real reference foam give --reference-errors.
  - Heat taken up is not a comfort or coolness rating.

The JSON output (--format json) has more detail, also on: question, inputs, source
```

## `fchem decide touch recharge`

Whether a foam gives back enough of its fusion heat overnight.

```text
fchem decide touch recharge MELTING_C FUSION_J_G --errors K J_G --supercooling K --supercooling-error K [--threshold 0.8|0.9|0.95]
```

- **Claim class:** `Estimated`
- **Regime:** the study's grid: 18 to 38 °C and 50 to 250 J/g for contact, freezing at 20 to 28 °C for recharge
- **Uncertainty:** the error ranges on the command line; the error of the slab model is not included
- **Reads:** its arguments only
- **Payload:** `schema`, `question`, `requirement`, `verdict`, `at_center`, `difference`, `flipping`, `distance_to_change`, `inputs`, `source`, `limitations`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-SUPERCOOL-UNMODELLED`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-SOURCE-UNRESOLVED`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem decide touch recharge 27.10 100 --errors 0 0 --supercooling 4 --supercooling-error 0.10
fchem decide touch recharge
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain inside | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}, ThresholdUnset{recharge-target}, NoCalibrationRecord{melting-slab}
What would help: owner sets recharge-target (OPEN-OWN-11); lab.sheet PROT-DSC-60; lab.sheet PROT-DSC-02

Regime: the study's grid: 18 to 38 °C and 50 to 250 J/g for contact, freezing at 20 to 28 °C for recharge
Uncertainty: the error ranges on the command line; the error of the slab model is not included

requirement                                      In 28800 s at rest the foam gives back more than 0.9 of its fusion heat.
verdict                                          Indeterminate
at_center                                        meets
difference.units                                 recharged fraction minus target
difference.center                                0.010770
difference.allowance                             0.003000
difference.lo                                    -0.030030
difference.hi                                    0.051580
difference.exact_center                          0.01077
difference.exact_lo                              -0.03003
difference.exact_hi                              0.05158
distance_to_change.melting_K.down.distance       0.028
distance_to_change.melting_K.down.at             boundary
distance_to_change.melting_K.up.distance         4.900
distance_to_change.melting_K.up.at               edge
distance_to_change.fusion_J_g.down.distance      50.000
distance_to_change.fusion_J_g.down.at            edge
distance_to_change.fusion_J_g.up.distance        33.560
distance_to_change.fusion_J_g.up.at              boundary
distance_to_change.supercooling_K.down.distance  4.000
distance_to_change.supercooling_K.down.at        edge
distance_to_change.supercooling_K.up.distance    0.028
distance_to_change.supercooling_K.up.at          boundary

flipping
  input           error     matters  settles_at  open_at
  supercooling_K  0.100000  yes      0.020000    0.030000

limitations
  - The heat and recharge values are a table. A Python slab model computed it for one assumed scenario; no Rust kernel did. The assumptions are in the scenario file.
  - The range includes difference.allowance, the largest error found when the table was checked against the same model on a finer grid. It was measured at those points and is not a bound.
  - The error of the model itself is unknown and not included. The verdict holds for this model and these error ranges only.
  - Each settles_at assumes that the center values stay as given. A new measurement with another center value is a new question.
  - Each distance_to_change moves one input with every other at its center value, without the allowance. Errors that act together can change the answer sooner.
  - The target is the caller's choice. No owner threshold is set (OPEN-OWN-11).

The JSON output (--format json) has more detail, also on: question, inputs, source
```

## `fchem decide touch joint`

Whether one foam meets contact and recharge together, or what to measure first.

```text
fchem decide touch joint [RECORD.toml|-] [--screen RESULT.json] [--product]
```

- **Claim class:** `Estimated`
- **Regime:** the study's grid: 18 to 38 °C and 50 to 250 J/g for contact, freezing at 20 to 28 °C for recharge
- **Uncertainty:** the error ranges in the record, with shared errors counted once; the error of the slab model is not included
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** `schema`, `requirement`, `verdict`, `product_verdict`, `product_verdict_because`, `margins`, `next`, `duties`, `alternatives`, `settled_by`, `opposed`, `not_told_apart`, `inputs`, `lots`, `witnesses`, `search`, `screen`, `record_blake3`, `source`, `assumptions`, `limitations`
- **Payload of a refusal:** `schema`, `needs`, `screen`, `record_blake3`
- **Refuses with:** `FCHEM-GYM-REPLAY-DIFFERS`, `FCHEM-GYM-REPLAY-INCOMPLETE`, `FCHEM-GYM-THRESHOLD-UNSET`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-SUPERCOOL-UNMODELLED`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-SOURCE-UNRESOLVED`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem decide touch joint annex/fchem-cli/examples/inputs/duty/assumed-lots.toml
fchem decide touch joint
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain inside | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}, ThresholdUnset{contact-and-recharge-targets}, NoCalibrationRecord{melting-slab}
What would help: owner sets recharge-target (OPEN-OWN-11); lab.sheet PROT-TOUCH-02; lab.sheet PROT-DSC-60

Regime: the study's grid: 18 to 38 °C and 50 to 250 J/g for contact, freezing at 20 to 28 °C for recharge
Uncertainty: the error ranges in the record, with shared errors counted once; the error of the slab model is not included

requirement              One and the same foam meets every duty, each from its own start.
verdict                  Satisfied
product_verdict          Indeterminate
product_verdict_because  The verdict above is about one model and the ranges in the record. Whether a product is good enough stays open: no owner limit is set for the first touch, for longer contact or for recharge (OPEN-OWN-05, OPEN-OWN-11), nothing measured has validated the model, and repeated use was not asked.
next                     Nothing inside the declared ranges changes this verdict. To test the model, measure the heat of contact and of recharge on both foams.
alternatives             none
settled_by               none
not_told_apart           none

margins
  alternative  duty          verdict    at_center  center    lo        hi        units
  not given    overnight     Satisfied  meets      0.100000  0.097000  0.103000  recharged fraction minus target
  not given    sitting-down  Satisfied  rival      7.396574  5.305108  9.494733  rival minus reference, kJ/m2

duties
  duty          asks                                              seconds  starts                       counts                                                                          target     target_source
  overnight     The rival gives back more than the target.        28800    all liquid at 34 °C          latent heat given back, as a share of the full capacity and not of what melted  0.900000   chosen for this example. No owner threshold is set (OPEN-OWN-11)
  sitting-down  The rival takes up more heat than the reference.  1800     solid, then warmed to 22 °C  heat into the foam per skin area                                                not given  not given

inputs
  alternative  role       lot      property      basis     value       half_width  unit  from
  not given    rival      new      melting       midpoint  27.000000   0.300000    degC  new-melting
  not given    rival      new      fusion-heat   pcm       200.000000  10.000000   J/g   new-fusion
  not given    rival      new      supercooling  midpoint  2.000000    0.500000    K     new-supercooling
  not given    reference  current  melting       midpoint  25.690000   0.200000    degC  current-melting
  not given    reference  current  fusion-heat   pcm       103.400000  2.000000    J/g   current-fusion

lots
  role       lot      material                     structure  label
  reference  current  the PCM of the study         not given  SYNTHETIC-B
  rival      new      a PCM that melts near 27 °C  not given  SYNTHETIC-A

assumptions
  - The heat and recharge values come from a slab model that was run for one assumed scenario.
  - Both foams are built as in that scenario (assumed: both foams are taken to have the construction of the scenario).
  - The melting of new is assumed (chosen for this example).
  - The fusion-heat of new is assumed (chosen for this example).
  - The supercooling of new is assumed (chosen for this example).
  - The melting of current is assumed (the reference value of the scenario).
  - The fusion-heat of current is assumed (the reference value of the scenario).

limitations
  - This is a model result for one assumed construction and scenario. The heat and recharge values are a table that a Python slab model computed. No Rust kernel did, and the error of that model is unknown and not included.
  - Each margin is widened by its allowance, the largest error found when the table was checked against the same model on a finer grid. It was measured at those points and is not a bound.
  - The two duties start from different states. That both hold does not show that a foam recovers between two uses. That question needs the heat over two contacts with the rest between them, the melting and freezing enthalpy of one sample, and the time until it starts to freeze at the temperature of the rest.
  - A recharged fraction above 1 comes from the allowance. No foam gives back more than its full capacity.
  - Heat taken up is not a comfort or coolness rating.
  - Where two inputs share an error, or melting and freezing were both measured, lo and hi of a margin can be wider than what is possible. The verdicts count a shared error once and leave out states in which the foam freezes above its melting point.
  - The verdict counts every state in the ranges and says nothing about how likely one is.

The JSON output (--format json) has more detail, also on: margins (part), duties (part), alternatives (part), settled_by (part), opposed, inputs (part), lots (part), witnesses, search, record_blake3, source
```

## `fchem durability screen`

Whether a durability question can be answered, and what to measure if not.

```text
fchem durability screen REQUIREMENT|- [--plan PLAN] [--kelvin]
```

- **Claim class:** `NoClaim`
- **Regime:** whether the question can be answered at all; no durability is predicted
- **Uncertainty:** a requirement written with the wrong horizon is screened as written
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** `schema`, `task`, `question`, `horizon`, `screen`, `limitations`
- **Payload of a refusal:** `schema`, `task`, `question`, `horizon`, `screen`, `plan_source`, `steps`, `contingencies`, `still_open`
- **Refuses with:** `FCHEM-DUR-BELOW-TESTED-T`, `FCHEM-DUR-SERVICE-LIFE`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem durability screen data/journeys/j-b-02-coating-refusal/tasks/TASK-J-B-02-01.req
fchem durability screen
Refused | not admitted | annex:fchem

Refused: FCHEM-DUR-SERVICE-LIFE (exit 2)
Why: MR47 (E007): no qualified claim maps chamber or model time to field time; the requirement asks a statement over unbounded field time (horizon over-time), and no conforming ConditionalPrognosis exists before BD-504 (§9.7)
What would help: Ask about a state after a declared exposure instead, with `(horizon (after-exposure E))`, and measure it. In order: dry-and-retest reversibility, with a dry-control arm; humidity-only / migrant-only / light-only factorial (light arm with its dark control at matched specimen T and RH); surface state before and after a cleaner-wipe program; extraction, with GPC/IR of the extract; DMA near 1 Hz at 32-37 °C; probe tack with every mandatory axis, before and after each arm.
Deciding measurement: dry-and-retest reversibility, with a dry-control arm
Protocols: PROT-AGE-05, PROT-DMA-01, PROT-AGE-01, PROT-AGE-03, PROT-AGE-06, PROT-SURF-01, PROT-AGE-07, PROT-SOL-01, PROT-TACK-01

Regime: whether the question can be answered at all; no durability is predicted
Uncertainty: a requirement written with the wrong horizon is screened as written

task         TASK-J-B-02-01
question     Won't turn sticky over time
horizon      over-time
screen       refused
plan_source  data/journeys/j-b-02-coating-refusal/protocols.toml
still_open   the mapping from chamber or model time to field time: no measurement in the plan supplies it (MR47; DUR4 (§9.6) is the only route to a duty bound), owner input `thresholds` is unset (OPEN-OWN-11), owner input `duty` is unset (OPEN-OWN-11), owner input `polyol-class` is unset (OPEN-OWN-10)

steps
  measure                                                                                                             protocols                              cost                          cost_basis
  dry-and-retest reversibility, with a dry-control arm                                                                PROT-AGE-05, PROT-DMA-01               0.5 to 2 relative cost units  illustrative
  humidity-only / migrant-only / light-only factorial (light arm with its dark control at matched specimen T and RH)  PROT-AGE-01, PROT-AGE-03, PROT-AGE-06  1 to 4 relative cost units    illustrative
  surface state before and after a cleaner-wipe program                                                               PROT-SURF-01, PROT-AGE-07              2 to 5 relative cost units    illustrative
  extraction, with GPC/IR of the extract                                                                              PROT-SOL-01                            3 to 6 relative cost units    illustrative
  DMA near 1 Hz at 32-37 °C                                                                                           PROT-DMA-01                            4 to 7 relative cost units    illustrative
  probe tack with every mandatory axis, before and after each arm                                                     PROT-TACK-01                           5 to 8 relative cost units    illustrative

contingencies
  after                                                                                                               if_observed                                                 then
  dry-and-retest reversibility, with a dry-control arm                                                                drying reverses the tack (the dry control does not change)  run the humidity-only arm of the factorial first: the water-uptake channel leads
  dry-and-retest reversibility, with a dry-control arm                                                                the tack persists after drying                              run the migrant-only and light-only arms and the extraction first: an irreversible channel (scission or migrant) leads
  humidity-only / migrant-only / light-only factorial (light arm with its dark control at matched specimen T and RH)  the light arm changes tack and its dark control does not    add PROT-SPEC-01 carbonyl and formate markers before attributing the change to photo-oxidation
  surface state before and after a cleaner-wipe program                                                               the wipe changes the surface readouts but not the bulk DMA  treat the tack as a surface-state effect and keep the bulk G' rank screen out of the verdict
```

## `fchem durability crossing`

How likely it is that a coated part has failed by a given time, from its inspections.

```text
fchem durability crossing FILE|-
```

- **Claim class:** `NoClaim`
- **Regime:** times up to the end of that exposure, and nothing after it
- **Uncertainty:** a lowest and a highest probability wherever the document leaves it open; the sampling error of its shares is not included
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** `schema`, `question`, `failure_probability`, `event`, `event_means`, `next`, `horizon_s`, `dwell_s`, `rule`, `absorbing`, `law`, `inspections`, `maximum_horizon_s`, `population`, `exposure_protocol`, `endpoint_contract`, `failure_definition`, `law_source`, `document`, `limitations`
- **Refuses with:** `FCHEM-DUR-PATH-LAW-UNDECLARED`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-OVERFLOW`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem durability crossing annex/fchem-durability/examples/inputs/tack-crossing.exposure
fchem durability crossing
NoClaim | not admitted | annex:fchem

Passport: declared nothing | form none | domain not-applicable | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}

Regime: times up to the end of that exposure, and nothing after it
Uncertainty: a lowest and a highest probability wherever the document leaves it open; the sampling error of its shares is not included

question                   How likely is it that a part had failed at one inspection or more, up to 20 s?
failure_probability.lo     0.190000
failure_probability.hi     0.190000
failure_probability.exact  0.19, 0.19
event_means                The part had failed at one inspection or more, up to and including 20 s.
next                       Nothing is open: the document fixes this probability.
failure_definition         debond work above the synthetic threshold of 40 J/m2
population                 synthetic dry-film panel
exposure_protocol          synthetic ordered humidity exposure and drying
law_source                 synthetic two-inspection independence control

inspections
  time_s  by_horizon  failed
  10      yes         0.1
  20      yes         0.1

limitations
  - This is no service life. It holds for the parts and the exposure that the document names, up to 20 s.
  - The shares are taken from the document as they are. If they come from counted parts, their sampling error is not included: no failure among 10 parts does not mean a probability of 0.
  - Nothing here checks that the parts were exposed and inspected as the document says.
  - Only the inspections count. A failure that came and went between two of them is not seen.

The JSON output (--format json) has more detail, also on: event, horizon_s, rule, absorbing, law, inspections (part), maximum_horizon_s, endpoint_contract, document
```

## `fchem durability retention`

How much melting heat a cycled coupon retains per original gram, from its calorimeter traces.

```text
fchem durability retention FILE|- [--through-k TEMPERATURE | --between-k LOW HIGH [--offset-k MIN MAX]]
```

- **Claim class:** `Estimated`
- **Regime:** recorded heating window and rate only, with supplied baseline and omitted heat
- **Uncertainty:** the stated mass, calibration and heat bounds, with a shared gain only when declared
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** `schema`, `property`, `origin`, `specimen`, `sample`, `capsule_state`, `cycle_kind`, `cycle_descriptor`, `mass_basis`, `original_mass_mg`, `mass_source`, `baseline_method`, `window_K`, `scan_rate_K_min`, `gain_mode`, `cycles`, `ramp` (sometimes), `band` (sometimes), `corrected_band` (sometimes), `input_blake3`, `source_documents_verified`, `admitted`, `grants`, `product_verdict`, `scope`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DATA-COMPOSITION-ENCLOSURE`, `FCHEM-DUR-SERVICE-LIFE`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-BASELINE-UNSTATED`, `FCHEM-PROT-EXTRACT-UNDEFINED`, `FCHEM-PROT-MASS-MISSING`, `FCHEM-PROT-OVERLAP`, `FCHEM-PROT-TAIL-UNBOUNDED`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem durability retention docs/examples/pcm-retention.toml
fchem durability retention
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain not-checked | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}, ThresholdUnset{pcm-latent-retention}, NoCalibrationRecord{composite-cycling}
What would help: owner sets pcm-latent-retention (OPEN-OWN-11); lab.sheet PROT-DSC-03

Regime: recorded heating window and rate only, with supplied baseline and omitted heat
Uncertainty: the stated mass, calibration and heat bounds, with a shared gain only when declared

origin            synthetic
specimen          foam-17
cycle_kind        thermal
cycle_descriptor  SYNTHETIC 290 to 310 K and back at 5 K/min, ten minute dwell at each end
original_mass_mg  10
gain_mode         shared
product_verdict   Indeterminate

cycles
  cycle_index  scan_id   remaining_mass_mg  total_mJ      J_g_original  retention_percent
  0            before    not given          99 to 101     9.9 to 10.1   100
  50           after-50  8                  79.2 to 80.8  7.92 to 8.08  80

scope
  - One coupon under the declared program. No product threshold is set. A change in melting heat alone cannot identify leakage or service life.

The JSON output (--format json) has more detail, also on: property, sample, capsule_state, mass_basis, mass_source, baseline_method, window_K, scan_rate_K_min, cycles (part), input_blake3, source_documents_verified, admitted
```

## `fchem tack trace`

Peak stress and work of one probe-tack pull-off, from its force curve.

```text
fchem tack trace TRACE|- [--product]
```

- **Claim class:** `NoClaim`
- **Regime:** the recorded curve, taken as straight between two samples
- **Uncertainty:** the calibration bounds in the document, if any; noise, the give of the instrument and whatever happened between two samples are not included
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** `schema`, `observable`, `max_stress`, `work`, `with_calibration`, `exact`, `extraction`, `product_verdict`, `product_verdict_because`, `origin`, `specimen`, `checkpoint`, `trace_source`, `probe_site`, `exposure_protocol`, `failure_mode`, `residue`, `baseline_source`, `original_area_m2`, `area_source`, `samples`, `method`, `document`, `limitations`
- **Refuses with:** `FCHEM-GYM-THRESHOLD-UNSET`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-EXTRACT-UNDEFINED`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem tack trace annex/fchem-durability/examples/inputs/withdrawal.tack
fchem tack trace
NoClaim | not admitted | annex:fchem

Passport: declared nothing | form none | domain not-checked | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}, ThresholdUnset{instrumental-tack-limit}

Regime: the recorded curve, taken as straight between two samples
Uncertainty: the calibration bounds in the document, if any; noise, the give of the instrument and whatever happened between two samples are not included

observable               instrumental probe tack (PROT-TACK-01), one pull-off
max_stress               ≈20000 Pa
work                     30.000000 J/m2
origin                   synthetic-control
specimen                 square punch control
checkpoint               after conditioning
failure_mode             unknown
residue                  unknown
product_verdict          Indeterminate
product_verdict_because  No owner limit is set for tack (OPEN-OWN-11), so nothing here says whether a coating is good enough. A limit in a schedule is only the limit of that schedule.

limitations
  - These are the numbers of one recorded pull-off. One specimen says nothing about how others vary.
  - This is instrumental tack with one probe and one method. It is not finger tack, and another probe, speed, contact time or film thickness gives other numbers.
  - A curve is taken as straight between two samples. A peak between them is not seen.
  - The documents say where and how each trace was taken. Nothing here checks that.
  - The document states no calibration bounds, so the error of the instrument is unknown and not included.
  - The traces are synthetic controls. They describe no material.

The JSON output (--format json) has more detail, also on: exact, extraction, trace_source, baseline_source, original_area_m2, area_source, samples, method, document
```

## `fchem tack panel`

How many inspected specimens were above a tack limit, and which visit leaves it open.

```text
fchem tack panel SCHEDULE TRACE... [--shared-force-gain] [--product]
```

- **Claim class:** `NoClaim`
- **Regime:** the named inspections up to the horizon, and nothing between or after them
- **Uncertainty:** the calibration bounds and the missing visits, as a lowest and a highest count; no probability is given
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** `schema`, `question`, `event`, `event_means`, `above`, `planned_specimens`, `share`, `next`, `product_verdict`, `product_verdict_because`, `limit`, `horizon_s`, `dwell_s`, `specimens`, `visits`, `open`, `origin`, `exposure_protocol`, `site_sampling_premise`, `method`, `documents`, `limitations`, `joint` (sometimes)
- **Refuses with:** `FCHEM-DUR-PATH-LAW-UNDECLARED`, `FCHEM-GYM-THRESHOLD-UNSET`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-EXTRACT-UNDEFINED`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem tack panel annex/fchem-durability/examples/inputs/tack-panel/panel.exposure annex/fchem-durability/examples/inputs/tack-panel/a-wet.tack annex/fchem-durability/examples/inputs/tack-panel/a-dry.tack annex/fchem-durability/examples/inputs/tack-panel/b-wet.tack
fchem tack panel
NoClaim | not admitted | annex:fchem

Passport: declared nothing | form none | domain not-checked | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}, ThresholdUnset{instrumental-tack-limit}

Regime: the named inspections up to the horizon, and nothing between or after them
Uncertainty: the calibration bounds and the missing visits, as a lowest and a highest count; no probability is given

question                 How many of the named specimens had the event, at the named inspections?
event_means              above the limit at one inspection or more, up to and including 20 s. When it went above between two inspections is not known
above                    1 to 2
planned_specimens        2
share                    0.5 to 1
next                     No single visit settles specimen B whichever way it comes out. `open` says what each would do alone.
limit.value              20
limit.rule               above means strictly above; a value equal to the limit is not above
limit.source             synthetic panel limit
horizon_s                20
origin                   synthetic-control
product_verdict          Indeterminate
product_verdict_because  No owner limit is set for tack (OPEN-OWN-11), so nothing here says whether a coating is good enough. A limit in a schedule is only the limit of that schedule.

specimens
  specimen  event
  A         yes
  B         open

visits
  specimen  checkpoint  time_s  counts  state      lo         hi         unit  missing_because
  A         wet         10      yes     above      30.000000  60.000000  J/m2  not given
  A         dry         20      yes     not above  10.000000  20.000000  J/m2  not given
  B         wet         10      yes     open       20.000000  40.000000  J/m2  not given
  B         dry         20      yes     missing    not given  not given  J/m2  post-drying acquisition unavailable

open
  specimen  checkpoint  state    if_clear  if_above
  B         wet         open     open      yes
  B         dry         missing  open      yes

limitations
  - The counts are for the named specimens at the named inspections. They are no probability, no forecast for other specimens and no service life. `fchem durability screen` says what a lifetime needs.
  - The lowest and the highest count hold whatever links the errors of the visits. They are bounds and not the history of any specimen.
  - The premise about fresh sites is the schedule's. If an earlier pull-off changed a later site, the traces do not show the coating alone.
  - This is instrumental tack with one probe and one method. It is not finger tack, and another probe, speed, contact time or film thickness gives other numbers.
  - A curve is taken as straight between two samples. A peak between them is not seen.
  - The documents say where and how each trace was taken. Nothing here checks that.
  - The traces are synthetic controls. They describe no material.

The JSON output (--format json) has more detail, also on: event, limit (part), specimens (part), visits (part), open (part), exposure_protocol, site_sampling_premise, method, documents
```

## `fchem pack inspect`

One data pack: licence, sources and digests.

```text
fchem pack inspect PACK_ID [--root DIR]
```

- **Claim class:** `NoClaim`
- **Regime:** file integrity and recorded rights
- **Uncertainty:** none: digests and records either agree or do not
- **Reads:** files under `--root`
- **Payload:** `schema`, `pack_id`, `partition`, `kind`, `origin`, `role`, `licence_tier`, `licence`, `consumer`, `content_hash`, `composite_digest`, `parts`, `sources`
- **Refuses with:** `FCHEM-CLM-MISSING-ANCHOR`, `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DATA-AXES-MISSING`, `FCHEM-DATA-EMIT-FAMILY-LIMIT`, `FCHEM-DATA-EMIT-GRAMMAR`, `FCHEM-DATA-EXTENSION-MISSING`, `FCHEM-DATA-LINEAGE-AUDIT-MISSING`, `FCHEM-DATA-PACK-RULE`, `FCHEM-DATA-RIGHTS-PURPOSE`, `FCHEM-DATA-ROLE-DESTINATION`, `FCHEM-DATA-SPLIT-CUTS-GROUP`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem pack inspect fchem-pcm-ma11101896
fchem pack inspect
NoClaim | not admitted | annex:fchem

Passport: declared nothing | form none | domain not-applicable | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}

Regime: file integrity and recorded rights
Uncertainty: none: digests and records either agree or do not

pack_id       fchem-pcm-ma11101896
partition     data/chemdb
kind          material-tsv-v1
origin        Measured
role          observation
licence_tier  T-OPEN
licence       CC-BY-4.0
consumer      fs-matdb material card (J-A-01 CC-BY-4.0 PCM foam anchor)
parts         compiled, manifest, provenance_ext, rights_ext, sidecar, source

sources
  source                                                                                                                                                                                                                                                                                                                                                                                         claims
  Gama, N. V.; Amaral, C.; Silva, T.; Vicente, R.; Coutinho, J. A. P.; Barros-Timmons, A.; Ferreira, A. (2018) Thermal Energy Storage and Mechanical Performance of Crude Glycerol Polyurethane Composite Foams Containing Phase Change Materials and Expandable Graphite. Materials 11(10), 1896. https://doi.org/10.3390/ma11101896 (CC-BY-4.0: https://creativecommons.org/licenses/by/4.0/)  87

The JSON output (--format json) has more detail, also on: content_hash, composite_digest
```

## `fchem pack verify`

Check every data pack against its seal and the no-laundering rules.

```text
fchem pack verify [--root DIR]
```

- **Claim class:** `NoClaim`
- **Regime:** file integrity and recorded rights
- **Uncertainty:** none: digests and records either agree or do not
- **Reads:** files under `--root`
- **Payload:** `schema`, `partitions`, `chemreg`, `limitations`
- **Refuses with:** `FCHEM-CLM-MISSING-ANCHOR`, `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DATA-AXES-MISSING`, `FCHEM-DATA-EMIT-FAMILY-LIMIT`, `FCHEM-DATA-EMIT-GRAMMAR`, `FCHEM-DATA-EXTENSION-MISSING`, `FCHEM-DATA-LINEAGE-AUDIT-MISSING`, `FCHEM-DATA-PACK-RULE`, `FCHEM-DATA-RIGHTS-PURPOSE`, `FCHEM-DATA-ROLE-DESTINATION`, `FCHEM-DATA-SPLIT-CUTS-GROUP`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem pack verify
fchem pack verify
NoClaim | not admitted | annex:fchem

Passport: declared nothing | form none | domain not-applicable | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}

Regime: file integrity and recorded rights
Uncertainty: none: digests and records either agree or do not

partitions[0].partition  data/chemdb
partitions[0].state      seal agrees, lint clean
partitions[0].packs      fchem-pcm-ma11101896, fchem-pcm-polym13121987, fchem-pu-ijms23147904, fchem-pu-polym13081255
partitions[1].partition  data/chemdb/models
partitions[1].state      seal agrees, lint clean
partitions[1].packs      none
partitions[2].partition  data/chemdb/sharealike
partitions[2].state      absent, nothing checked
partitions[3].partition  data/inferred
partitions[3].state      seal agrees, lint clean
partitions[3].packs      none
chemreg.state            seal agrees
chemreg.records          5
chemreg.files            63

limitations
  - An agreeing seal shows that no sealed byte changed. It says nothing about whether a source is right.

The JSON output (--format json) has more detail.
```

## `fchem pack rights`

What an artefact may be used for.

```text
fchem pack rights ARTEFACT [--date YYYY-MM-DD] [--root DIR]
```

- **Claim class:** `NoClaim`
- **Regime:** file integrity and recorded rights
- **Uncertainty:** none: digests and records either agree or do not
- **Reads:** files under `--root`
- **Payload:** `schema`, `artefact`, `record_id`, `basis`, `licence_tier`, `as_of`, `purposes`
- **Refuses with:** `FCHEM-CLM-MISSING-ANCHOR`, `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DATA-AXES-MISSING`, `FCHEM-DATA-EMIT-FAMILY-LIMIT`, `FCHEM-DATA-EMIT-GRAMMAR`, `FCHEM-DATA-EXTENSION-MISSING`, `FCHEM-DATA-LINEAGE-AUDIT-MISSING`, `FCHEM-DATA-PACK-RULE`, `FCHEM-DATA-RIGHTS-PURPOSE`, `FCHEM-DATA-ROLE-DESTINATION`, `FCHEM-DATA-SPLIT-CUTS-GROUP`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem pack rights fchem-pcm-ma11101896
fchem pack rights
NoClaim | not admitted | annex:fchem

Passport: declared nothing | form none | domain not-applicable | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}

Regime: file integrity and recorded rights
Uncertainty: none: digests and records either agree or do not

artefact      fchem-pcm-ma11101896
basis         Licence(CC-BY-4.0)
licence_tier  T-OPEN
as_of         no date given: grants that can expire are denied

purposes
  purpose              allowed  scope   conditions   provisional_expiry
  Obtain               yes      AnyUse  attribution  not given
  Retain               yes      AnyUse  attribution  not given
  Compute              yes      AnyUse  attribution  not given
  Train                yes      AnyUse  attribution  not given
  Validate             yes      AnyUse  attribution  not given
  Publish              yes      AnyUse  attribution  not given
  RedistributeRaw      yes      AnyUse  attribution  not given
  RedistributeDerived  yes      AnyUse  attribution  not given

The JSON output (--format json) has more detail, also on: record_id
```

## `fchem catalog query`

Measured values from the sealed packs, with sample, spread, method and article.

```text
fchem catalog query [--pack ID] [--property TEXT] [--root DIR]
```

- **Claim class:** `NoClaim`
- **Regime:** values from tables in published articles, converted to SI units
- **Uncertainty:** the spread each article states; many values have none
- **Reads:** files under `--root`
- **Payload:** `schema`, `pack`, `property`, `values`, `properties`, `measurements`, `sources`, `limitations`
- **Refuses with:** `FCHEM-CLM-MISSING-ANCHOR`, `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DATA-AXES-MISSING`, `FCHEM-DATA-EMIT-FAMILY-LIMIT`, `FCHEM-DATA-EMIT-GRAMMAR`, `FCHEM-DATA-EXTENSION-MISSING`, `FCHEM-DATA-LINEAGE-AUDIT-MISSING`, `FCHEM-DATA-PACK-RULE`, `FCHEM-DATA-RIGHTS-PURPOSE`, `FCHEM-DATA-ROLE-DESTINATION`, `FCHEM-DATA-SPLIT-CUTS-GROUP`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem catalog query --property thermal_conductivity
fchem catalog query
NoClaim | not admitted | annex:fchem

Passport: declared nothing | form none | domain not-applicable | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}

Regime: values from tables in published articles, converted to SI units
Uncertainty: the spread each article states; many values have none

values  15

properties
  property                     pack                     values  lowest  highest  unit
  thermal_conductivity_kd2pro  fchem-pcm-ma11101896     11      0.035   0.044    W/(m K)
  thermal_conductivity_tps     fchem-pcm-polym13121987  4       0.054   0.086    W/(m K)

measurements
  property                     sample             value  plus_minus  unit     confidence  pack                     method                           place
  thermal_conductivity_kd2pro  PUF                0.035  0.002       W/(m K)  ≈0.682689   fchem-pcm-ma11101896     KD2_Pro_transient_probe          PMC6212961 Table 3; Decagon KD2 Pro internal sensor, 8 min stabilization gap
  thermal_conductivity_kd2pro  PUF-PCM2.5         0.036  0.001       W/(m K)  ≈0.682689   fchem-pcm-ma11101896     KD2_Pro_transient_probe          PMC6212961 Table 3; Decagon KD2 Pro internal sensor, 8 min stabilization gap
  thermal_conductivity_kd2pro  PUF-PCM5.0         0.037  0.002       W/(m K)  ≈0.682689   fchem-pcm-ma11101896     KD2_Pro_transient_probe          PMC6212961 Table 3; Decagon KD2 Pro internal sensor, 8 min stabilization gap
  thermal_conductivity_kd2pro  PUF-PCM7.5         0.038  0.003       W/(m K)  ≈0.682689   fchem-pcm-ma11101896     KD2_Pro_transient_probe          PMC6212961 Table 3; Decagon KD2 Pro internal sensor, 8 min stabilization gap
  thermal_conductivity_kd2pro  PUF-EG0.50         0.039  0.001       W/(m K)  ≈0.682689   fchem-pcm-ma11101896     KD2_Pro_transient_probe          PMC6212961 Table 3; Decagon KD2 Pro internal sensor, 8 min stabilization gap
  thermal_conductivity_kd2pro  PUF-PCM10.0        0.039  0.001       W/(m K)  ≈0.682689   fchem-pcm-ma11101896     KD2_Pro_transient_probe          PMC6212961 Table 3; Decagon KD2 Pro internal sensor, 8 min stabilization gap
  thermal_conductivity_kd2pro  PUF-EG0.75         0.04   0.001       W/(m K)  ≈0.682689   fchem-pcm-ma11101896     KD2_Pro_transient_probe          PMC6212961 Table 3; Decagon KD2 Pro internal sensor, 8 min stabilization gap
  thermal_conductivity_kd2pro  PUF-EG1.00         0.042  0.001       W/(m K)  ≈0.682689   fchem-pcm-ma11101896     KD2_Pro_transient_probe          PMC6212961 Table 3; Decagon KD2 Pro internal sensor, 8 min stabilization gap
  thermal_conductivity_kd2pro  PUF-EG1.25         0.042  0.001       W/(m K)  ≈0.682689   fchem-pcm-ma11101896     KD2_Pro_transient_probe          PMC6212961 Table 3; Decagon KD2 Pro internal sensor, 8 min stabilization gap
  thermal_conductivity_kd2pro  PUF-EG1.50         0.043  0.002       W/(m K)  ≈0.682689   fchem-pcm-ma11101896     KD2_Pro_transient_probe          PMC6212961 Table 3; Decagon KD2 Pro internal sensor, 8 min stabilization gap
  thermal_conductivity_kd2pro  PUF-EG1.00-PCM5.0  0.044  0.002       W/(m K)  ≈0.682689   fchem-pcm-ma11101896     KD2_Pro_transient_probe          PMC6212961 Table 3; Decagon KD2 Pro internal sensor, 8 min stabilization gap
  thermal_conductivity_tps     PW05               0.054  not given   W/(m K)  not given   fchem-pcm-polym13121987  HotDisk_2500_TPS_and_DSC8500_cp  PMC8235355 Table 4; Hot Disk 2500 TPS (3 mm, 5-15 mW) & DSC 8500 sapphire 3-step cp (2 C/min); SD unreported
  thermal_conductivity_tps     PW1                0.066  not given   W/(m K)  not given   fchem-pcm-polym13121987  HotDisk_2500_TPS_and_DSC8500_cp  PMC8235355 Table 4; Hot Disk 2500 TPS (3 mm, 5-15 mW) & DSC 8500 sapphire 3-step cp (2 C/min); SD unreported
  thermal_conductivity_tps     P05                0.073  not given   W/(m K)  not given   fchem-pcm-polym13121987  HotDisk_2500_TPS_and_DSC8500_cp  PMC8235355 Table 4; Hot Disk 2500 TPS (3 mm, 5-15 mW) & DSC 8500 sapphire 3-step cp (2 C/min); SD unreported
  thermal_conductivity_tps     P1                 0.086  not given   W/(m K)  not given   fchem-pcm-polym13121987  HotDisk_2500_TPS_and_DSC8500_cp  PMC8235355 Table 4; Hot Disk 2500 TPS (3 mm, 5-15 mW) & DSC 8500 sapphire 3-step cp (2 C/min); SD unreported

sources
  pack                     licence    citation
  fchem-pcm-ma11101896     CC-BY-4.0  Gama, N. V.; Amaral, C.; Silva, T.; Vicente, R.; Coutinho, J. A. P.; Barros-Timmons, A.; Ferreira, A. (2018) Thermal Energy Storage and Mechanical Performance of Crude Glycerol Polyurethane Composite Foams Containing Phase Change Materials and Expandable Graphite. Materials 11(10), 1896. https://doi.org/10.3390/ma11101896 (CC-BY-4.0: https://creativecommons.org/licenses/by/4.0/)
  fchem-pcm-polym13121987  CC-BY-4.0  Sobolciak, P.; Mrlik, M.; Popelka, A.; Minarik, A.; Ilcikova, M.; Srnec, P.; Nogellova, Z.; Ouederni, M.; Krupa, I. (2021) Foamed Phase Change Materials Based on Recycled Polyethylene/Paraffin Wax Blends. Polymers 13(12), 1987. https://doi.org/10.3390/polym13121987 (CC-BY-4.0: https://creativecommons.org/licenses/by/4.0/)

limitations
  - Values are in SI units, to 12 digits. Unit 1 is a pure number: a share of 0.748 is 74.8%, also under a name that ends in _pct.
  - plus_minus is the half-width the pack records from the article, at the confidence beside it. Without one, the article states none for that value.
  - Each value is for one sample in one article. fchem did not measure or correct any of them.

The JSON output (--format json) has more detail, also on: property
```

## `fchem score`

How well a sealed forecast and its null forecasts fit observations that arrived later.

```text
fchem score FORECAST.json OBSERVATIONS.toml SEAL.toml
```

- **Claim class:** `Estimated`
- **Regime:** the entry that the forecast registered; the observations file states no conditions, so none are compared
- **Uncertainty:** none given: a mean over few groups can differ much from the expected score
- **Reads:** the files you name
- **Payload:** `schema`, `label`, `entry_id`, `asked_arm`, `scores`, `lowest_interval_90`, `method_key`, `unit`, `target_class`, `exposure`, `horizon`, `observations`, `seal`, `limitations`
- **Refuses with:** `FCHEM-GYM-NULL-MISSING`, `FCHEM-GYM-PRESEAL-INGEST`, `FCHEM-GYM-SCORE-REPRESENTATION`, `FCHEM-GYM-SCORING-TARGET`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem score annex/fchem-cli/examples/inputs/score/forecasts/synthetic__bulk-density__model.json annex/fchem-cli/examples/inputs/score/observations.toml annex/fchem-cli/examples/inputs/score/SEAL.toml
fchem score
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain not-checked | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoSealWitness{ua-16}
What would help: no step is known (NoKnownIdentifyingAction)

Regime: the entry that the forecast registered; the observations file states no conditions, so none are compared
Uncertainty: none given: a mean over few groups can differ much from the expected score

label                     Estimated, sealed-scored (unwitnessed)
entry_id                  synthetic-example/bulk-density
lowest_interval_90        NULL-0
unit                      kg/m^3
observations.count        4
observations.groups       3
observations.ingested_at  2026-01-02T00:00:00Z
observations.source       synthetic example
exposure.class            synthetic
exposure.note             Synthetic. Nothing was predicted or measured.
horizon                   synthetic
seal.sealed_at            2026-01-01T00:00:00Z
seal.witness_status       unwitnessed

scores
  arm     interval_90.mean  interval_90.inside  rule                   mean
  NULL-0  60                4                   WeightedIntervalScore  ≈9.63333
  NULL-1  ≈186.667          2                   IntervalWinklerScore   ≈186.667
  model   ≈113.333          1                   IntervalWinklerScore   ≈113.333

limitations
  - Lower is better. Compare forecasts by interval_90 only: their registered rules can have different scales.
  - No forecast registered a comparison by interval_90. It describes these observations and is no test. With few groups, chance alone can decide it.
  - Each group counts once, however many observations it has. The file says which observations belong together; nothing checks it.
  - Only the arrival of the observations is later than the seal. The files do not say when they were measured, or whether they were public already: read `exposure`.
  - The order of seal and arrival rests on the dates in the two files. No witness confirms them. The root digest does not cover the date of the seal, its witness status or its marks for excluded forecasts.
  - Anyone can seal other forecasts and get a consistent seal. Compare `seal.root_blake3` with the root that was published before the data arrived.
  - Only the observations that were sent are scored. This says nothing about those that were not. The registered horizon is printed and not checked.

The JSON output (--format json) has more detail, also on: asked_arm, scores (part), method_key, target_class
```

## `fchem journey run`

Run one maintained journey from recipe to refusal, and say how each stage ended.

```text
fchem journey run ID [--profile NAME] [--root DIR]
```

- **Claim class:** `NoClaim`
- **Regime:** the stages whose crates exist at M0; the others are reported as absent
- **Uncertainty:** stated by each stage in its own passport; the run itself estimates nothing
- **Reads:** files under `--root`
- **Payload:** `schema`, `journey`, `profile`, `verdict`, `reasons`, `summary`, `stages`, `receipt`, `ratchet`, `log`, `rights_as_of`, `limitations`
- **Refuses with:** `FCHEM-CLM-BOUND-UNPROVEN`, `FCHEM-CLM-ENDPOINT-SCOPE`, `FCHEM-CLM-FLIP-UNCALIBRATED`, `FCHEM-CLM-GATE-AS-EVIDENCE`, `FCHEM-CLM-INSUFFICIENT-CLUSTERS`, `FCHEM-CLM-MISSING-ANCHOR`, `FCHEM-CLM-NO-ACQUISITION-COMMITMENT`, `FCHEM-CLM-NO-ADMISSION`, `FCHEM-CLM-NO-IMPLICATION`, `FCHEM-CLM-NO-MONOTONE-MAP`, `FCHEM-CLM-NO-USEFUL-BOUND`, `FCHEM-CLM-NONCE-PRESEAL`, `FCHEM-CLM-OUT-OF-REGIME`, `FCHEM-CLM-PERMISSION-EXCEEDED`, `FCHEM-CLM-POLICY-MISMATCH`, `FCHEM-CLM-PROXY-TRANSFER`, `FCHEM-CLM-RAW-COLOR`, `FCHEM-CLM-RUN-DERIVED-ANCHOR`, `FCHEM-CLM-SEAL-AFTER-ACQUISITION`, `FCHEM-CLM-SELECTION-NOT-COVERED`, `FCHEM-CLM-SOURCE-DOUBLE-COUNT`, `FCHEM-CLM-SYNTHETIC-PROVENANCE`, `FCHEM-CLM-UNIT-SENSITIVITY`, `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-CLM-VERIFIER-DENY`, `FCHEM-CLM-VVREG-CAP`, `FCHEM-DATA-AXES-MISSING`, `FCHEM-DATA-CIRCULAR-TARGET`, `FCHEM-DATA-COMPOSITION-ENCLOSURE`, `FCHEM-DATA-EMIT-FAMILY-LIMIT`, `FCHEM-DATA-EMIT-GRAMMAR`, `FCHEM-DATA-EXTENSION-MISSING`, `FCHEM-DATA-LINEAGE-AUDIT-MISSING`, `FCHEM-DATA-MARGINAL-COMPOSITION`, `FCHEM-DATA-PACK-RULE`, `FCHEM-DATA-POOLING-UNREGISTERED`, `FCHEM-DATA-RIGHTS-PURPOSE`, `FCHEM-DATA-ROLE-DESTINATION`, `FCHEM-DATA-SPLIT-CUTS-GROUP`, `FCHEM-DATA-SPREAD-AS-UNCERTAINTY`, `FCHEM-DUR-BELOW-TESTED-T`, `FCHEM-DUR-OUT-OF-HORIZON`, `FCHEM-DUR-PATH-LAW-UNDECLARED`, `FCHEM-DUR-SERVICE-LIFE`, `FCHEM-DUR-TRANSITION-UNDECLARED`, `FCHEM-GYM-EXCEEDS-MACHINE-LAW`, `FCHEM-GYM-JOURNEY-RED`, `FCHEM-GYM-NULL-MISSING`, `FCHEM-GYM-PRESEAL-INGEST`, `FCHEM-GYM-PSEUDOREPLICATION`, `FCHEM-GYM-SCORE-REPRESENTATION`, `FCHEM-GYM-SCORING-TARGET`, `FCHEM-GYM-WITNESS-SCOPE`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-EQUIVALENCE-TRANSPORT`, `FCHEM-ID-ESTIMAND-MISMATCH`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-HISTORY-MISMATCH`, `FCHEM-ID-ISOTOPE-CONVENTION`, `FCHEM-ID-JOINT-SUPPORT`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-ID-POOLED-METHOD`, `FCHEM-ID-REFERENCE-SCOPE`, `FCHEM-ID-SOURCE-AMBIGUOUS`, `FCHEM-ID-STATE-REQUIRED`, `FCHEM-ID-UNKNOWN-COMPOSITION`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-BIGSMILES-DESC`, `FCHEM-IO-GRAPH-SIZE-CAP`, `FCHEM-IO-MWD-INVALID`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-IO-SMARTS-UNSUPPORTED`, `FCHEM-IO-SMILES-STEREO-AMBIG`, `FCHEM-IO-SMILES-SYNTAX`, `FCHEM-IO-SMILES-VALENCE`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-CAPSULE-INTEGRITY`, `FCHEM-PROT-EXTRACT-UNDEFINED`, `FCHEM-PROT-NO-CONDITIONING`, `FCHEM-PROT-SCALE-SEPARATION`, `FCHEM-PROT-TAIL-UNBOUNDED`, `FCHEM-RUNG-DIFFUSION-KIND`, `FCHEM-RUNG-ENDPOINT`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-PLATEAU-PREMISE`, `FCHEM-RUNG-SCALAR-REDUCTION-UNADMITTED`, `FCHEM-RUNG-SLOT-SEMANTICS`, `FCHEM-RUNG-SOURCE-UNRESOLVED`, `FCHEM-RUNG-SPINODAL-UNREGULARIZED`, `FCHEM-RUNG-TRANSPORT-KINEMATICS`, `FCHEM-SUB-CAMPAIGN-UNAPPROVED`, `FCHEM-SUB-CHECKPOINT-MISMATCH`, `FCHEM-SUB-HOST-UNQUALIFIED`, `FCHEM-SUB-INTERNAL`, `FCHEM-SUB-RUNTIME-PROFILE`, `FCHEM-WK-BUDGET`

```console
$ fchem journey run J0-touch --profile known-answer
fchem journey run
NoClaim | not admitted | annex:fchem

Passport: declared nothing | form none | domain not-applicable | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}

Regime: the stages whose crates exist at M0; the others are reported as absent
Uncertainty: stated by each stage in its own passport; the run itself estimates nothing

journey                                       J-A-01
profile                                       known-answer
verdict                                       green
receipt.properties.claim_passport_fragment    budget Prior; origin Computed; colour Estimated; numerical Estimate; rung ER-E0; an upper budget, unscored; full transition, J/kg composite from capsule feed fraction and J/kg capsule; per-area value not reported: the layer's density and thickness are not declared inputs
receipt.properties.ingredient_licence_status  synthetic-gf-02a-pcm: T-OPEN, stated, resolved under spec_hash (b3:f2273abdac5bf2bde7281bd39da1b5d400e8cc7361041d1a2e2bc47ca4f8c947); synthetic-matrix-pad: T-OPEN, stated, resolved under spec_hash (b3:39c58948948c0798c00e6803b6131e94b85a1c3a40eb34133bed0832b6da9b08)
receipt.properties.latent_heat_budget_j_kg    60000
receipt.properties.mass_basis                 mass_fraction (declared entry basis); w is slot `pcm`'s fraction of the exact feed simplex
receipt.properties.w_pcm                      0.3

limitations
  - Green means that every stage ended in a way the journey allows at this phase. It is not a claim about a material.
  - The admission receipts in `receipt` were issued to the test harness while it ran. This program admits nothing.
  - A profile that runs on synthetic cards, such as `known-answer`, checks the calculation. Its numbers describe no real foam.
  - The revision is the one that the program was built from. The journey files are read when it runs.

The JSON output (--format json) has more detail, also on: summary, reasons, stages, receipt (part), ratchet, log, rights_as_of
```

## `fchem explain`

What a refusal code means, or why a saved result was refused.

```text
fchem explain CODE|RECEIPT.json
```

- **Claim class:** `NoClaim`
- **Regime:** documentation
- **Uncertainty:** none: the text is quoted
- **Reads:** a saved result, if you name one
- **Payload:** a code: `schema`, `code`, `area`, `aliases`, `summary`, `deciding_measurement`, `note`; a saved answer: `schema`, `claim_class`, `refused`; a saved refusal: `schema`, `claim_class`, `refused`, `code`, `what`, `fix`, `catalogue`
- **Refuses with:** `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem explain FCHEM-DUR-SERVICE-LIFE
fchem explain
NoClaim | not admitted | annex:fchem

Passport: declared nothing | form none | domain not-applicable | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}

Regime: documentation
Uncertainty: none: the text is quoted

code                  FCHEM-DUR-SERVICE-LIFE
area                  DUR
aliases               FCHEM-REF-402
summary               Virtual record offered as Validated; "years" outside a conforming ConditionalPrognosis (§9.7); extrapolation across a mechanism flag
deciding_measurement  predict.seal; "after exposure X"; one regime

The JSON output (--format json) has more detail.
```

## `fchem replay`

Run the command of a saved result again, and say whether the answer is the same.

```text
fchem replay RESULT.json
```

- **Claim class:** `NoClaim`
- **Regime:** an equal answer shows that this build gives it too, not that it is right
- **Uncertainty:** none: the answers are compared field by field, as printed
- **Reads:** the files you name
- **Payload:** `schema`, `same`, `command_line`, `claim_class`, `saved_by`, `replayed_by`, `difference_count`, `differences`, `description_changed`
- **Refuses with:** `FCHEM-GYM-REPLAY-DIFFERS`, `FCHEM-GYM-REPLAY-INCOMPLETE`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem replay annex/fchem-cli/examples/results/propane-combustion.json
fchem replay
NoClaim | not admitted | annex:fchem

Passport: declared nothing | form none | domain not-applicable | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}

Regime: an equal answer shows that this build gives it too, not that it is right
Uncertainty: none: the answers are compared field by field, as printed

same                       yes
command_line               fchem, formula, balance, C3H8, O2, --to, CO2, H2O
claim_class                NoClaim
saved_by.fchem_version     0.1.0
saved_by.git_rev           77373488f1c647ab263fbb577b4f66a369f418ac-dirty
saved_by.toolchain         nightly-2026-08-31
replayed_by.fchem_version  0.1.0
replayed_by.git_rev        (the commit of your fchem)
replayed_by.toolchain      nightly-2026-08-31
difference_count           0
differences                none
description_changed        none
```

## Refusal codes

| Code | Verbs | What it means, or what would decide the question |
|---|---|---|
| `FCHEM-CLM-BOUND-UNPROVEN` | `polymer uptake`, `polymer solution`, `compare gel`, `compare sol`, `network`, `network formed`, `meso phase-stability`, `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-ENDPOINT-SCOPE` | `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-FLIP-UNCALIBRATED` | `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-GATE-AS-EVIDENCE` | `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-INSUFFICIENT-CLUSTERS` | `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-MISSING-ANCHOR` | `pack inspect`, `pack verify`, `pack rights`, `catalog query`, `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-NO-ACQUISITION-COMMITMENT` | `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-NO-ADMISSION` | `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-NO-IMPLICATION` | `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-NO-MONOTONE-MAP` | `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-NO-USEFUL-BOUND` | `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-NONCE-PRESEAL` | `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-OUT-OF-REGIME` | `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-PERMISSION-EXCEEDED` | `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-POLICY-MISMATCH` | `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-PROXY-TRANSFER` | `journey run` | Durability requests without their evidence (§36.7, §38.7, §39.10): chemical compression set; a hydrolysis rate with no owner (UA-07; D-007); mechanism ranking before marker evidence (D-008); fewer than three temperatures; a mechanism ranking above its measured range (below it, FCHEM-DUR-BELOW-TESTED-T). A formulation claim citing only proxy gates, or a family declared validated from another family's evidence or a pooled model (RISK-06; KILL-WEDGE-14; §28A.1 A09) (R2, R6 review). Decided by: Dry against humid aging, recovery and FTIR; a maintainer answer or measured rates; matched clean and exposed markers; a third temperature; data in range; formulation-level measured pairs, or local §12.5 qualification on the target family |
| `FCHEM-CLM-RAW-COLOR` | `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-RUN-DERIVED-ANCHOR` | `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-SEAL-AFTER-ACQUISITION` | `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-SELECTION-NOT-COVERED` | `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-SOURCE-DOUBLE-COUNT` | `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-SYNTHETIC-PROVENANCE` | `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-UNIT-SENSITIVITY` | `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-UNSTATED-UNCERTAINTY` | `formulate pu`, `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `network cure-tg`, `network formed`, `network gel-range`, `meso thermal`, `meso dsc`, `meso foam`, `meso foam-thermal`, `meso recharge`, `meso recharge-history`, `meso coupled-recharge`, `meso foam-coupled-recharge`, `meso foam-recharge`, `meso touch`, `migrate recipe`, `migrate recipe-history`, `migrate ledger`, `migrate film`, `decide touch contact`, `decide touch recharge`, `durability retention`, `pack inspect`, `pack verify`, `pack rights`, `catalog query`, `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-VERIFIER-DENY` | `formulate limits`, `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-VVREG-CAP` | `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-AXES-MISSING` | `pack inspect`, `pack verify`, `pack rights`, `catalog query`, `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-CIRCULAR-TARGET` | `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-COMPOSITION-ENCLOSURE` | `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `network formed`, `meso dsc`, `meso foam`, `meso foam-thermal`, `meso foam-coupled-recharge`, `meso foam-recharge`, `meso touch`, `migrate recipe`, `migrate recipe-history`, `durability retention`, `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-EMIT-FAMILY-LIMIT` | `pack inspect`, `pack verify`, `pack rights`, `catalog query`, `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-EMIT-GRAMMAR` | `pack inspect`, `pack verify`, `pack rights`, `catalog query`, `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-EXTENSION-MISSING` | `pack inspect`, `pack verify`, `pack rights`, `catalog query`, `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-LINEAGE-AUDIT-MISSING` | `pack inspect`, `pack verify`, `pack rights`, `catalog query`, `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-MARGINAL-COMPOSITION` | `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `network formed`, `meso foam`, `meso foam-thermal`, `meso foam-coupled-recharge`, `meso foam-recharge`, `migrate recipe`, `migrate recipe-history`, `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-PACK-RULE` | `pack inspect`, `pack verify`, `pack rights`, `catalog query`, `journey run` | Not in the catalogue yet. The refusal carries the reason. |
| `FCHEM-DATA-POOLING-UNREGISTERED` | `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-RIGHTS-PURPOSE` | `pack inspect`, `pack verify`, `pack rights`, `catalog query`, `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-ROLE-DESTINATION` | `pack inspect`, `pack verify`, `pack rights`, `catalog query`, `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-SPLIT-CUTS-GROUP` | `pack inspect`, `pack verify`, `pack rights`, `catalog query`, `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-SPREAD-AS-UNCERTAINTY` | `journey run` | The refusal carries the reason. |
| `FCHEM-DUR-BELOW-TESTED-T` | `durability screen`, `journey run` | The refusal carries the reason. |
| `FCHEM-DUR-OUT-OF-HORIZON` | `journey run` | The refusal carries the reason. |
| `FCHEM-DUR-PATH-LAW-UNDECLARED` | `durability crossing`, `tack panel`, `journey run` | The refusal carries the reason. |
| `FCHEM-DUR-SERVICE-LIFE` | `meso touch`, `durability screen`, `durability retention`, `journey run` | Virtual record offered as Validated; "years" outside a conforming ConditionalPrognosis (§9.7); extrapolation across a mechanism flag. Decided by: predict.seal; "after exposure X"; one regime |
| `FCHEM-DUR-TRANSITION-UNDECLARED` | `migrate ledger`, `migrate film`, `journey run` | The refusal carries the reason. |
| `FCHEM-GYM-EXCEEDS-MACHINE-LAW` | `journey run` | Run without dry run; op outside the closed set; VOI before G-GYM-08; envelope; slicing; missing capability; reused key. Decided by: study.estimate; a supported op; the gap ladder; cheaper method or owner override; owner CLI; new key |
| `FCHEM-GYM-JOURNEY-RED` | `journey run` | Not in the catalogue yet. The refusal carries the reason. |
| `FCHEM-GYM-NULL-MISSING` | `score`, `journey run` | Binary use of a bounds-only task; unaudited task; a foil-role assignment (by assignment ID in the frozen cohort, not by material; R3X review, EP-23) offered as a candidate; scored claim without null arms. Decided by: Owner ruling; task.audit; remove the control assignment, or submit a new candidate design with its own identity; add nulls |
| `FCHEM-GYM-PRESEAL-INGEST` | `score`, `journey run` | Lane violations: sealed read, uncommitted request, α budget, sealed lineage, cluster reuse, citation without receipt; scoring a pre-seal ingest; a seal without an accepted acquisition commitment. Decided by: As robotics FROB-REF-840…845; a fresh seal; report as sealed-scored (unwitnessed) |
| `FCHEM-GYM-PSEUDOREPLICATION` | `journey run` | The refusal carries the reason. |
| `FCHEM-GYM-REPLAY-DIFFERS` | `decide touch joint`, `replay` | Not in the catalogue yet. The refusal carries the reason. |
| `FCHEM-GYM-REPLAY-INCOMPLETE` | `decide touch joint`, `replay` | The refusal carries the reason. |
| `FCHEM-GYM-SCORE-REPRESENTATION` | `score`, `journey run` | A scoring rule not proper for the registered representation (CRPS on a quantile-only forecast; a probability score on a forecast that emitted none); a latent-property forecast scored directly against noisy observations without applying the registered measurement operator or error-corrected rule, or quantile-only convolution without a full distribution or bounds (§10.2; R6X review, ED-10); a population score or calibration claim from complete cases under outcome-dependent withdrawal, from capped IPCW without a valid bias bound, or from a cap applied to a zero-ascertainment subgroup (§10.2; fchem-vv scores, fchem-gym registry; R3X review, EP-12, EP-13; R6X review, ED-02). Decided by: Weighted interval score on the grid, or register a full distribution; bind ScoringTarget observation law or error-corrected rule; partial-identification bounds, uncapped/restricted IPCW or capped IPCW with tilted target or valid bias bound, or "conditional on ascertainment" |
| `FCHEM-GYM-SCORING-TARGET` | `score`, `journey run` | A scoring rule not proper for the registered representation (CRPS on a quantile-only forecast; a probability score on a forecast that emitted none); a latent-property forecast scored directly against noisy observations without applying the registered measurement operator or error-corrected rule, or quantile-only convolution without a full distribution or bounds (§10.2; R6X review, ED-10); a population score or calibration claim from complete cases under outcome-dependent withdrawal, from capped IPCW without a valid bias bound, or from a cap applied to a zero-ascertainment subgroup (§10.2; fchem-vv scores, fchem-gym registry; R3X review, EP-12, EP-13; R6X review, ED-02). Decided by: Weighted interval score on the grid, or register a full distribution; bind ScoringTarget observation law or error-corrected rule; partial-identification bounds, uncapped/restricted IPCW or capped IPCW with tilted target or valid bias bound, or "conditional on ascertainment" |
| `FCHEM-GYM-THRESHOLD-UNSET` | `decide touch joint`, `tack trace`, `tack panel` | Binary use of a bounds-only task; unaudited task; a foil-role assignment (by assignment ID in the frozen cohort, not by material; R3X review, EP-23) offered as a candidate; scored claim without null arms. Decided by: Owner ruling; task.audit; remove the control assignment, or submit a new candidate design with its own identity; add nulls |
| `FCHEM-GYM-WITNESS-SCOPE` | `formulate recipe`, `formulate weighed`, `formulate limits`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `network formed`, `meso foam-thermal`, `meso foam-recharge`, `journey run` | The refusal carries the reason. |
| `FCHEM-ID-COMPOSITION-UNCLOSED` | `formula parse`, `formula reaction`, `formula balance`, `structure inspect`, `formulate pu`, `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `network cure-tg`, `network formed`, `network gel-range`, `meso thermal`, `meso dsc`, `meso foam`, `meso foam-thermal`, `meso recharge`, `meso recharge-history`, `meso coupled-recharge`, `meso foam-coupled-recharge`, `meso foam-recharge`, `meso phase-stability`, `meso touch`, `migrate recipe`, `migrate recipe-history`, `migrate ledger`, `migrate film`, `screen melting`, `screen fusion`, `screen liquidus`, `durability retention`, `journey run` | The refusal carries the reason. |
| `FCHEM-ID-EQUIVALENCE-TRANSPORT` | `journey run` | The refusal carries the reason. |
| `FCHEM-ID-ESTIMAND-MISMATCH` | `compare index`, `compare gel`, `compare sol`, `compare latent`, `network formed`, `journey run` | The refusal carries the reason. |
| `FCHEM-ID-FORMULA-SYNTAX` | `formula parse`, `formula reaction`, `formula balance`, `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `network formed`, `meso foam`, `meso foam-thermal`, `meso foam-coupled-recharge`, `meso foam-recharge`, `migrate recipe`, `migrate recipe-history`, `migrate ledger`, `migrate film`, `journey run` | The refusal carries the reason. |
| `FCHEM-ID-HISTORY-MISMATCH` | `journey run` | The refusal carries the reason. |
| `FCHEM-ID-ISOTOPE-CONVENTION` | `structure inspect`, `screen fusion`, `screen liquidus`, `journey run` | The refusal carries the reason. |
| `FCHEM-ID-JOINT-SUPPORT` | `journey run` | The refusal carries the reason. |
| `FCHEM-ID-MISSING-AXIS` | `polymer uptake`, `formulate pu`, `formulate recipe`, `formulate weighed`, `formulate limits`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `network cure-tg`, `network formed`, `network gel-range`, `meso thermal`, `meso dsc`, `meso foam`, `meso foam-thermal`, `meso recharge`, `meso recharge-history`, `meso coupled-recharge`, `meso foam-coupled-recharge`, `meso foam-recharge`, `meso touch`, `migrate recipe`, `migrate recipe-history`, `migrate ledger`, `migrate film`, `durability retention`, `tack trace`, `tack panel`, `journey run` | The refusal carries the reason. |
| `FCHEM-ID-POOLED-METHOD` | `journey run` | The refusal carries the reason. |
| `FCHEM-ID-REFERENCE-SCOPE` | `journey run` | The refusal carries the reason. |
| `FCHEM-ID-SOURCE-AMBIGUOUS` | `compare index`, `compare gel`, `compare sol`, `compare latent`, `network formed`, `journey run` | The refusal carries the reason. |
| `FCHEM-ID-STATE-REQUIRED` | `journey run` | The refusal carries the reason. |
| `FCHEM-ID-UNKNOWN-COMPOSITION` | `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `network formed`, `meso foam`, `meso foam-thermal`, `meso foam-coupled-recharge`, `meso foam-recharge`, `migrate recipe`, `migrate recipe-history`, `journey run` | The refusal carries the reason. |
| `FCHEM-ID-UNKNOWN-ELEMENT` | `formula parse`, `formula reaction`, `formula balance`, `structure inspect`, `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `network formed`, `meso foam`, `meso foam-thermal`, `meso foam-coupled-recharge`, `meso foam-recharge`, `migrate recipe`, `migrate recipe-history`, `migrate ledger`, `migrate film`, `screen fusion`, `screen liquidus`, `journey run` | The refusal carries the reason. |
| `FCHEM-IO-BIGSMILES-DESC` | `polymer inspect`, `journey run` | The refusal carries the reason. |
| `FCHEM-IO-GRAPH-SIZE-CAP` | `structure inspect`, `polymer inspect`, `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `network formed`, `meso foam`, `meso foam-thermal`, `meso foam-coupled-recharge`, `meso foam-recharge`, `migrate recipe`, `migrate recipe-history`, `screen melting`, `screen virial`, `screen fusion`, `screen liquidus`, `journey run` | The refusal carries the reason. |
| `FCHEM-IO-MWD-INVALID` | `polymer mwd`, `polymer solution`, `network gel-range`, `journey run` | The refusal carries the reason. |
| `FCHEM-IO-SCHEMA-INVALID` | all | Not in the catalogue yet. The refusal carries the reason. |
| `FCHEM-IO-SMARTS-UNSUPPORTED` | `structure inspect`, `journey run` | The refusal carries the reason. |
| `FCHEM-IO-SMILES-STEREO-AMBIG` | `structure inspect`, `polymer inspect`, `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `network formed`, `meso foam`, `meso foam-thermal`, `meso foam-coupled-recharge`, `meso foam-recharge`, `migrate recipe`, `migrate recipe-history`, `screen melting`, `screen virial`, `screen fusion`, `screen liquidus`, `journey run` | The refusal carries the reason. |
| `FCHEM-IO-SMILES-SYNTAX` | `structure inspect`, `polymer inspect`, `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `network formed`, `meso foam`, `meso foam-thermal`, `meso foam-coupled-recharge`, `meso foam-recharge`, `migrate recipe`, `migrate recipe-history`, `screen melting`, `screen virial`, `screen fusion`, `screen liquidus`, `journey run` | The refusal carries the reason. |
| `FCHEM-IO-SMILES-VALENCE` | `structure inspect`, `polymer inspect`, `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `network formed`, `meso foam`, `meso foam-thermal`, `meso foam-coupled-recharge`, `meso foam-recharge`, `migrate recipe`, `migrate recipe-history`, `screen melting`, `screen virial`, `screen fusion`, `screen liquidus`, `journey run` | The refusal carries the reason. |
| `FCHEM-NUM-NONFINITE` | `formula balance`, `formulate pu`, `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `network cure-tg`, `network formed`, `network gel-range`, `meso thermal`, `meso dsc`, `meso foam`, `meso foam-thermal`, `meso recharge`, `meso recharge-history`, `meso coupled-recharge`, `meso foam-coupled-recharge`, `meso foam-recharge`, `meso phase-stability`, `meso touch`, `migrate recipe`, `migrate recipe-history`, `migrate ledger`, `migrate film`, `durability retention`, `pack inspect`, `pack verify`, `pack rights`, `catalog query`, `score`, `journey run` | The refusal carries the reason. |
| `FCHEM-NUM-OVERFLOW` | `formula parse`, `formula reaction`, `formula balance`, `structure inspect`, `polymer mwd`, `polymer uptake`, `polymer solution`, `formulate pu`, `formulate recipe`, `formulate weighed`, `formulate limits`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `network cure-tg`, `network formed`, `network gel-range`, `meso thermal`, `meso dsc`, `meso foam`, `meso foam-thermal`, `meso recharge`, `meso recharge-history`, `meso coupled-recharge`, `meso foam-coupled-recharge`, `meso foam-recharge`, `meso melt-window`, `meso melt-recipes`, `meso phase-stability`, `meso touch`, `migrate recipe`, `migrate recipe-history`, `migrate ledger`, `migrate film`, `screen melting`, `screen fusion`, `screen liquidus`, `decide touch contact`, `decide touch recharge`, `decide touch joint`, `durability crossing`, `durability retention`, `tack trace`, `tack panel`, `pack inspect`, `pack verify`, `pack rights`, `catalog query`, `score`, `journey run` | The refusal carries the reason. |
| `FCHEM-PROT-BASELINE-UNSTATED` | `meso touch`, `durability retention` | Analysis-workflow failures (§36): shifting thermorheologically complex data or across a first-order band; two Tg events; evaluation near the WLF pole; a negative Prony weight; a Kramers–Kronig failure; an undeclared DSC baseline, overlapping events without a deconvolution model, a trace without sample mass; a sorption point off equilibrium; a Flory–Huggins fit without fchem-thermo-bridge (R2 review). Decided by: Single-temperature cards; a refit on the frozen grid; declare the baseline, deconvolution model or mass; hold to equilibrium; the bridge (UA-08) |
| `FCHEM-PROT-CAPSULE-INTEGRITY` | `meso recharge`, `meso recharge-history`, `meso coupled-recharge`, `meso foam-coupled-recharge`, `meso foam-recharge`, `journey run` | Physics a card or law does not cover (§38.7): frequency outside the fit support (wraps FS-MAT-VISCO-OUT-OF-BAND); recharge from equilibrium PcmComposite; a homogenised contact result below the validated time; humidity-dependent viscoelastic output; capsule integrity inferred, or read from a DSC enthalpy ratio alone, not measured (INV-RUNG-490; R6X review, S04); cell-gas drift without measured gas (R2 review). Decided by: The §38.7 evidence-action plan head: DMA in band; slow-rate DSC cooling; a measured contact transient; dry against humid DMA; an orthogonal integrity observation (SEM or micro-CT, labelling, extraction) of excised foam, with its DSC; a gas-composition and k series |
| `FCHEM-PROT-EXTRACT-UNDEFINED` | `meso touch`, `durability retention`, `tack trace`, `tack panel`, `journey run` | Condition outside the card's box; rule undefined on the trace. Decided by: Admitted condition; new card or task |
| `FCHEM-PROT-MASS-MISSING` | `meso touch`, `durability retention` | Analysis-workflow failures (§36): shifting thermorheologically complex data or across a first-order band; two Tg events; evaluation near the WLF pole; a negative Prony weight; a Kramers–Kronig failure; an undeclared DSC baseline, overlapping events without a deconvolution model, a trace without sample mass; a sorption point off equilibrium; a Flory–Huggins fit without fchem-thermo-bridge (R2 review). Decided by: Single-temperature cards; a refit on the frozen grid; declare the baseline, deconvolution model or mass; hold to equilibrium; the bridge (UA-08) |
| `FCHEM-PROT-NO-CONDITIONING` | `journey run` | "Conformant" without a pinned licensed edition; card edited after first run; missing representation field or conditioning. Decided by: InspiredBy; new id; supply the field |
| `FCHEM-PROT-NOT-EQUILIBRATED` | `polymer uptake` | Analysis-workflow failures (§36): shifting thermorheologically complex data or across a first-order band; two Tg events; evaluation near the WLF pole; a negative Prony weight; a Kramers–Kronig failure; an undeclared DSC baseline, overlapping events without a deconvolution model, a trace without sample mass; a sorption point off equilibrium; a Flory–Huggins fit without fchem-thermo-bridge (R2 review). Decided by: Single-temperature cards; a refit on the frozen grid; declare the baseline, deconvolution model or mass; hold to equilibrium; the bridge (UA-08) |
| `FCHEM-PROT-OUT-OF-BOX` | `meso dsc` | Condition outside the card's box; rule undefined on the trace. Decided by: Admitted condition; new card or task |
| `FCHEM-PROT-OVERLAP` | `meso touch`, `durability retention` | Analysis-workflow failures (§36): shifting thermorheologically complex data or across a first-order band; two Tg events; evaluation near the WLF pole; a negative Prony weight; a Kramers–Kronig failure; an undeclared DSC baseline, overlapping events without a deconvolution model, a trace without sample mass; a sorption point off equilibrium; a Flory–Huggins fit without fchem-thermo-bridge (R2 review). Decided by: Single-temperature cards; a refit on the frozen grid; declare the baseline, deconvolution model or mass; hold to equilibrium; the bridge (UA-08) |
| `FCHEM-PROT-RATE-EXTRAPOLATION` | `meso dsc` | Rate beyond the shift law; T-sweep through Tg (UA-22). Decided by: Shift card; native rate; one side of Tg |
| `FCHEM-PROT-SCALE-SEPARATION` | `meso thermal`, `meso foam-thermal`, `journey run` | Physics a card or law does not cover (§38.7): frequency outside the fit support (wraps FS-MAT-VISCO-OUT-OF-BAND); recharge from equilibrium PcmComposite; a homogenised contact result below the validated time; humidity-dependent viscoelastic output; capsule integrity inferred, or read from a DSC enthalpy ratio alone, not measured (INV-RUNG-490; R6X review, S04); cell-gas drift without measured gas (R2 review). Decided by: The §38.7 evidence-action plan head: DMA in band; slow-rate DSC cooling; a measured contact transient; dry against humid DMA; an orthogonal integrity observation (SEM or micro-CT, labelling, extraction) of excised foam, with its DSC; a gas-composition and k series |
| `FCHEM-PROT-SUPERCOOL-UNMODELLED` | `meso dsc`, `decide touch recharge`, `decide touch joint` | Physics a card or law does not cover (§38.7): frequency outside the fit support (wraps FS-MAT-VISCO-OUT-OF-BAND); recharge from equilibrium PcmComposite; a homogenised contact result below the validated time; humidity-dependent viscoelastic output; capsule integrity inferred, or read from a DSC enthalpy ratio alone, not measured (INV-RUNG-490; R6X review, S04); cell-gas drift without measured gas (R2 review). Decided by: The §38.7 evidence-action plan head: DMA in band; slow-rate DSC cooling; a measured contact transient; dry against humid DMA; an orthogonal integrity observation (SEM or micro-CT, labelling, extraction) of excised foam, with its DSC; a gas-composition and k series |
| `FCHEM-PROT-TAIL-UNBOUNDED` | `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `network formed`, `meso dsc`, `meso foam`, `meso foam-thermal`, `meso foam-coupled-recharge`, `meso foam-recharge`, `meso touch`, `migrate recipe`, `migrate recipe-history`, `durability retention`, `journey run` | The refusal carries the reason. |
| `FCHEM-RUNG-DIFFUSION-KIND` | `polymer uptake`, `migrate recipe`, `migrate recipe-history`, `migrate film`, `journey run` | The refusal carries the reason. |
| `FCHEM-RUNG-ENDPOINT` | `meso thermal`, `meso foam-thermal`, `journey run` | The refusal carries the reason. |
| `FCHEM-RUNG-OUT-OF-DOMAIN` | `polymer uptake`, `polymer solution`, `formulate limits`, `compare gel`, `compare sol`, `compare latent`, `network`, `network cure-tg`, `network formed`, `network gel-range`, `meso thermal`, `meso foam`, `meso foam-thermal`, `meso recharge`, `meso recharge-history`, `meso coupled-recharge`, `meso foam-coupled-recharge`, `meso foam-recharge`, `meso melt-window`, `meso melt-recipes`, `meso phase-stability`, `meso touch`, `migrate recipe`, `migrate recipe-history`, `migrate ledger`, `migrate film`, `screen melting`, `screen virial`, `screen fusion`, `screen liquidus`, `decide touch contact`, `decide touch recharge`, `decide touch joint`, `journey run` | The refusal carries the reason. |
| `FCHEM-RUNG-PLATEAU-PREMISE` | `compare gel`, `compare sol`, `network`, `network formed`, `migrate ledger`, `migrate film`, `journey run` | The refusal carries the reason. |
| `FCHEM-RUNG-SCALAR-REDUCTION-UNADMITTED` | `meso recharge`, `meso recharge-history`, `meso coupled-recharge`, `meso foam-coupled-recharge`, `meso foam-recharge`, `journey run` | The refusal carries the reason. |
| `FCHEM-RUNG-SLOT-SEMANTICS` | `compare gel`, `compare sol`, `network`, `network cure-tg`, `network formed`, `migrate ledger`, `migrate film`, `journey run` | The refusal carries the reason. |
| `FCHEM-RUNG-SOURCE-UNRESOLVED` | `network gel-range`, `migrate recipe`, `migrate recipe-history`, `migrate film`, `screen melting`, `screen virial`, `decide touch contact`, `decide touch recharge`, `decide touch joint`, `journey run` | The refusal carries the reason. |
| `FCHEM-RUNG-SPINODAL-UNREGULARIZED` | `meso phase-stability`, `migrate recipe-history`, `migrate film`, `journey run` | The refusal carries the reason. |
| `FCHEM-RUNG-TRANSPORT-KINEMATICS` | `migrate recipe`, `migrate recipe-history`, `migrate film`, `journey run` | The refusal carries the reason. |
| `FCHEM-SUB-CAMPAIGN-UNAPPROVED` | `journey run` | The refusal carries the reason. |
| `FCHEM-SUB-CHECKPOINT-MISMATCH` | `journey run` | The refusal carries the reason. |
| `FCHEM-SUB-HOST-UNQUALIFIED` | `journey run` | The refusal carries the reason. |
| `FCHEM-SUB-INTERNAL` | all | Not in the catalogue yet. The refusal carries the reason. |
| `FCHEM-SUB-RUNTIME-PROFILE` | `journey run` | The refusal carries the reason. |
| `FCHEM-WK-BUDGET` | all | The refusal carries the reason. |
