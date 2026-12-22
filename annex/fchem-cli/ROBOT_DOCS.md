# `fchem` for programs

`fchem robot-docs` prints this page, and `fchem robot-docs VERB` prints one section. The page is generated from the verb
table, the schemas in `schemas/` and the output of the examples. `tests/robot_docs.rs` fails when it is out of date.

- **Output:** one line of JSON (`fchem.cli-envelope.v1`) unless standard output is a terminal. `--format json` and
  `--format table` choose. The answer is in `payload`.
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

Inputs, digests and derivations are in the JSON output (--format json).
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

Inputs, digests and derivations are in the JSON output (--format json).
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

Inputs, digests and derivations are in the JSON output (--format json).
```

## `fchem formulate recipe`

Compile a recipe file: identities, balances and the index range it can reach.

```text
fchem formulate recipe FILE|-
```

- **Claim class:** `NoClaim`
- **Regime:** equivalent and mass bookkeeping under the conventions the payload names
- **Uncertainty:** declared input ranges, carried through by exact interval arithmetic
- **Reads:** the files you name, or standard input for one that you name `-`
- **Payload:** `schema`, `ok`, `origin`, `scope`, `authority`, `admitted`, `input`, `formulation_id`, `entry_basis`, `slots`, `bases`, `basis_steps`, `route`, `candidate_design_id`, `target_index`, `balance_nominal`, `balance_range`, `achieved_index_nominal`, `achieved_index_range`, `compilation_receipts`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DATA-COMPOSITION-ENCLOSURE`, `FCHEM-DATA-MARGINAL-COMPOSITION`, `FCHEM-GYM-WITNESS-SCOPE`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-ID-UNKNOWN-COMPOSITION`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-GRAPH-SIZE-CAP`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-IO-SMILES-STEREO-AMBIG`, `FCHEM-IO-SMILES-SYNTAX`, `FCHEM-IO-SMILES-VALENCE`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-TAIL-UNBOUNDED`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem formulate recipe crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml
fchem formulate recipe
NoClaim | not admitted | annex:fchem

Passport: declared nothing | form none | domain not-applicable | replay cross-isa
Not admitted because: NoAdmissionPath{annex:fchem}

Regime: equivalent and mass bookkeeping under the conventions the payload names
Uncertainty: declared input ranges, carried through by exact interval arithmetic

target_index.value                                   105
achieved_index_nominal.quantity                      105 index
achieved_index_range.quantity                        ≈100.247 to ≈110.078 index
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
bases.package-A.total                                ≈120.11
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

Inputs, digests and derivations are in the JSON output (--format json).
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
calibration.scale                                 ≈0.99 to ≈1.01
calibration.offset                                ≈-0.01 to ≈0.01 g
support                                           one shared scale and offset; box of net indications
method                                            exact-monotone-ratio-extrema
residual_gap                                      0
corrected_total                                   ≈159.538 to ≈163.69 g
normalization.class                               AffineOverPositiveAffine
normalization.offset_over_scale                   ≈-0.010101 to ≈0.010101 g
normalization.total_over_scale_min_g              ≈161.149
normalization.groups[0].group                     package-A
normalization.groups[0].members                   catalyst, polyester_diol, solvent, triol, water
normalization.groups[0].feed_fraction             ≈0.742237 to ≈0.744178
normalization.groups[0].residual_gap              0
normalization.groups[1].group                     package-B
normalization.groups[1].members                   hdi_trimer
normalization.groups[1].feed_fraction             ≈0.255822 to ≈0.257763
normalization.groups[1].residual_gap              0
normalization.groups[2].group                     solids
normalization.groups[2].members                   catalyst, hdi_trimer, polyester_diol, triol, water
normalization.groups[2].feed_fraction             ≈0.751534 to ≈0.753444
normalization.groups[2].residual_gap              0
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
article.corrected_mass                            ≈122.75 to ≈127.27 g
article.unassigned_net_loss                       ≈34.8079 to ≈38.4401 g
article.remainder_fraction_projection             ≈0.917989 to ≈0.921186
co2_check.model_status                            Estimated
co2_check.admitted                                no
co2_check.used_in_prediction                      no
co2_check.assumption                              PU-CONV-1, two NCO per water, water first, unrestricted escape
co2_check.status                                  water-co2-alone-insufficient
co2_check.excess_loss_lower_g                     ≈34.6872
co2_check.net_loss_g                              ≈34.8079
co2_check.co2_ceiling_g                           ≈0.12068
co2_check.max_water_extent_mol                    ≈0.00274216
co2_check.scale                                   ≈0.99
co2_check.offset_g                                ≈-0.01
co2_check.water_g                                 ≈0.0494
co2_check.residual_water_upper_g                  0
co2_check.isocyanate_g                            ≈40.976
command_match.all_slots_individually_compatible   yes
command_match.status                              compatible
command_match.feasible_scale                      1
command_match.witness.scale                       1
command_match.witness.offset_g                    0
command_match.witness.indicated_g.catalyst        ≈0.05
command_match.witness.indicated_g.hdi_trimer      ≈41.531
command_match.witness.indicated_g.polyester_diol  70
command_match.witness.indicated_g.solvent         40
command_match.witness.indicated_g.triol           10
command_match.witness.indicated_g.water           ≈0.06

slots
  slot            programmed_g  indicated         fraction_projection
  catalyst        ≈0.05         ≈0.05 g           ≈0.000246367 to ≈0.000372672
  hdi_trimer      ≈41.531       ≈41.4 to ≈41.6 g  ≈0.255822 to ≈0.257763
  polyester_diol  70            ≈69.9 to ≈70.1 g  ≈0.431889 to ≈0.434398
  solvent         40            ≈39.9 to ≈40.1 g  ≈0.246556 to ≈0.248466
  triol           10            ≈9.9 to ≈10.1 g   ≈0.0611433 to ≈0.0626126
  water           ≈0.06         ≈0.06 g           ≈0.000308115 to ≈0.000434679

article.retained
  slot      retention_source                fraction_projection
  catalyst  assume all catalyst retained    ≈0.000316684 to ≈0.000484646
  triol     assume all triol mass retained  ≈0.0784976 to ≈0.0815264

command_match.projections
  slot            corrected             contains_programmed
  catalyst        ≈0.0395 to ≈0.0605 g  yes
  hdi_trimer      ≈40.976 to ≈42.026 g  yes
  polyester_diol  ≈69.191 to ≈70.811 g  yes
  solvent         ≈39.491 to ≈40.511 g  yes
  triol           ≈9.791 to ≈10.211 g   yes
  water           ≈0.0494 to ≈0.0706 g  yes

command_match.scope
  - exact programmed feed masses under one shared calibration

Inputs, digests and derivations are in the JSON output (--format json).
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

answer                             The files do not settle which recipe has the higher isocyanate index.
advice                             No single assay can settle it. Measure A:polyester_diol OH number and A:triol OH number together. If both batches use one lot of each common ingredient, add --shared hdi_trimer --shared polyester_diol --shared triol: Recipe B has the higher isocyanate index for every value the files allow.
ranges.A.lo                        100.2465
ranges.A.hi                        110.078
ranges.A.exact_lo                  ≈100.247
ranges.A.exact_hi                  ≈110.078
ranges.B.lo                        103.1106
ranges.B.hi                        113.2231
ranges.B.exact_lo                  ≈103.111
ranges.B.exact_hi                  ≈113.223
ranges.unit                        index
ratio_means                        index of A divided by index of B
ratio.lo                           0.8853
ratio.hi                           1.0676
ratio.exact_lo                     ≈0.885389
ratio.exact_hi                     ≈1.06757
difference.bounds.lo               -12.9766
difference.bounds.hi               6.9673
difference.bounds.exact_lo         ≈-12.9766
difference.bounds.exact_hi         ≈6.96729
assays[0].assay                    A:polyester_diol OH number
assays[0].unit                     mg KOH/g
assays[0].lo                       108
assays[0].hi                       116
assays[0].could_settle             no
assays[0].settling_share_of_range  0
assays[0].settles_when             none
assays[1].assay                    A:triol OH number
assays[1].unit                     mg KOH/g
assays[1].lo                       320
assays[1].hi                       340
assays[1].could_settle             no
assays[1].settling_share_of_range  0
assays[1].settles_when             none
assays[2].assay                    A:hdi_trimer NCO content
assays[2].unit                     mass percent
assays[2].lo                       21.5
assays[2].hi                       22.1
assays[2].could_settle             no
assays[2].settling_share_of_range  0
assays[2].settles_when             none
assays[3].assay                    B:polyester_diol OH number
assays[3].unit                     mg KOH/g
assays[3].lo                       108
assays[3].hi                       116
assays[3].could_settle             no
assays[3].settling_share_of_range  0
assays[3].settles_when             none
assays[4].assay                    B:triol OH number
assays[4].unit                     mg KOH/g
assays[4].lo                       320
assays[4].hi                       340
assays[4].could_settle             no
assays[4].settling_share_of_range  0
assays[4].settles_when             none
assays[5].assay                    B:hdi_trimer NCO content
assays[5].unit                     mass percent
assays[5].lo                       21.5
assays[5].hi                       22.1
assays[5].could_settle             no
assays[5].settling_share_of_range  0
assays[5].settles_when             none
witnesses[0].A                     100.2465
witnesses[0].B                     113.223
witnesses[0].exact_ratio           ≈0.885389
witnesses[1].A                     110.0779
witnesses[1].B                     103.1106
witnesses[1].exact_ratio           ≈1.06757

witnesses[0].at
  assay                       value  unit
  A:polyester_diol OH number  116    mg KOH/g
  A:triol OH number           340    mg KOH/g
  A:hdi_trimer NCO content    ≈21.5  mass percent
  B:polyester_diol OH number  108    mg KOH/g
  B:triol OH number           320    mg KOH/g
  B:hdi_trimer NCO content    ≈22.1  mass percent

witnesses[1].at
  assay                       value  unit
  A:polyester_diol OH number  108    mg KOH/g
  A:triol OH number           320    mg KOH/g
  A:hdi_trimer NCO content    ≈22.1  mass percent
  B:polyester_diol OH number  116    mg KOH/g
  B:triol OH number           340    mg KOH/g
  B:hdi_trimer NCO content    ≈21.5  mass percent

assumptions
  - Every true value lies inside its stated range.
  - Ingredients are separate lots unless --shared says otherwise.
  - Masses are the commanded ones. Weighing error is not included.
  - The settling results are for an exact assay. The whole error range of a real one must clear the limit.
  - The settling share is a share of the stated range, not a probability.

Inputs, digests and derivations are in the JSON output (--format json).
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

answer                             The files do not settle which recipe has the higher gel conversion.
advice                             No single assay can settle it. Measure A:polyester_diol OH number and A:triol OH number together. If both batches use one lot of each common ingredient, add --shared hdi_trimer --shared polyester_diol --shared triol: Recipe B has the higher gel conversion for every value the files allow.
ranges.A.lo                        0.6243
ranges.A.hi                        0.6539
ranges.A.exact_lo_squared          ≈0.389802
ranges.A.exact_hi_squared          ≈0.427515
ranges.B.lo                        0.6331
ranges.B.hi                        0.6632
ranges.B.exact_lo_squared          ≈0.400939
ranges.B.exact_hi_squared          ≈0.43973
ranges.unit                        conversion of active hydrogens
ratio_means                        squared gel conversion of A divided by that of B
ratio.lo                           0.8864
ratio.hi                           1.0663
ratio.exact_lo                     ≈0.886457
ratio.exact_hi                     ≈1.06629
assays[0].assay                    A:polyester_diol OH number
assays[0].unit                     mg KOH/g
assays[0].lo                       108
assays[0].hi                       116
assays[0].could_settle             no
assays[0].settling_share_of_range  0
assays[0].settles_when             none
assays[1].assay                    A:triol OH number
assays[1].unit                     mg KOH/g
assays[1].lo                       320
assays[1].hi                       340
assays[1].could_settle             no
assays[1].settling_share_of_range  0
assays[1].settles_when             none
assays[2].assay                    A:hdi_trimer NCO content
assays[2].unit                     mass percent
assays[2].lo                       21.5
assays[2].hi                       22.1
assays[2].could_settle             no
assays[2].settling_share_of_range  0
assays[2].settles_when             none
assays[3].assay                    B:polyester_diol OH number
assays[3].unit                     mg KOH/g
assays[3].lo                       108
assays[3].hi                       116
assays[3].could_settle             no
assays[3].settling_share_of_range  0
assays[3].settles_when             none
assays[4].assay                    B:triol OH number
assays[4].unit                     mg KOH/g
assays[4].lo                       320
assays[4].hi                       340
assays[4].could_settle             no
assays[4].settling_share_of_range  0
assays[4].settles_when             none
assays[5].assay                    B:hdi_trimer NCO content
assays[5].unit                     mass percent
assays[5].lo                       21.5
assays[5].hi                       22.1
assays[5].could_settle             no
assays[5].settling_share_of_range  0
assays[5].settles_when             none
witnesses[0].A                     0.6243
witnesses[0].B                     0.6631
witnesses[0].exact_ratio           ≈0.886457
witnesses[1].A                     0.6538
witnesses[1].B                     0.6332
witnesses[1].exact_ratio           ≈1.06629

witnesses[0].at
  assay                       value  unit
  A:polyester_diol OH number  116    mg KOH/g
  A:triol OH number           340    mg KOH/g
  A:hdi_trimer NCO content    ≈21.5  mass percent
  B:polyester_diol OH number  108    mg KOH/g
  B:triol OH number           320    mg KOH/g
  B:hdi_trimer NCO content    ≈22.1  mass percent

witnesses[1].at
  assay                       value  unit
  A:polyester_diol OH number  108    mg KOH/g
  A:triol OH number           320    mg KOH/g
  A:hdi_trimer NCO content    ≈22.1  mass percent
  B:polyester_diol OH number  116    mg KOH/g
  B:triol OH number           340    mg KOH/g
  B:hdi_trimer NCO content    ≈21.5  mass percent

assumptions
  - Every true value lies inside its stated range.
  - Ingredients are separate lots unless --shared says otherwise.
  - Masses are the commanded ones. Weighing error is not included.
  - The settling results are for an exact assay. The whole error range of a real one must clear the limit.
  - The settling share is a share of the stated range, not a probability.

Inputs, digests and derivations are in the JSON output (--format json).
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
- **Payload:** `schema`, `quantity`, `answer`, `verdict`, `advice`, `ranges`, `ranges_overlap`, `difference`, `witnesses`, `assays`, `next_measurements`, `shared_lots`, `same_conversion`, `if_one_lot_each`, `stated_as_one_value`, `formulation_ids`, `model`, `declared_functionality`, `not_in_the_network`, `assumptions`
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

answer                             The files do not settle which recipe has the higher sol fraction.
advice                             No single measurement can settle it, whatever it shows. If both batches use one lot of each common ingredient, add --shared hdi_trimer --shared polyester_diol --shared triol: Recipe B has the higher sol fraction for every value the files allow.
ranges.A.lo                        0.0000
ranges.A.hi                        0.0066
ranges.A.attained                  yes
ranges.B.lo                        0.0001
ranges.B.hi                        0.0092
ranges.B.attained                  yes
ranges.unit                        mass fraction of the reactive ingredients
difference.bounds.lo               -0.0069
difference.bounds.hi               0.0036
difference.bounds.attained         yes
assays[0].assay                    A:polyester_diol OH number
assays[0].unit                     mg KOH/g
assays[0].lo                       108
assays[0].hi                       116
assays[0].could_settle             no
assays[0].settling_share_of_range  0.0000
assays[0].open_share_of_range      0.0000
assays[0].settles_when             none
assays[1].assay                    A:triol OH number
assays[1].unit                     mg KOH/g
assays[1].lo                       320
assays[1].hi                       340
assays[1].could_settle             no
assays[1].settling_share_of_range  0.0000
assays[1].open_share_of_range      0.0000
assays[1].settles_when             none
assays[2].assay                    A:hdi_trimer NCO content
assays[2].unit                     mass percent
assays[2].lo                       21.5
assays[2].hi                       22.1
assays[2].could_settle             no
assays[2].settling_share_of_range  0.0000
assays[2].open_share_of_range      0.0000
assays[2].settles_when             none
assays[3].assay                    B:polyester_diol OH number
assays[3].unit                     mg KOH/g
assays[3].lo                       108
assays[3].hi                       116
assays[3].could_settle             no
assays[3].settling_share_of_range  0.0000
assays[3].open_share_of_range      0.0000
assays[3].settles_when             none
assays[4].assay                    B:triol OH number
assays[4].unit                     mg KOH/g
assays[4].lo                       320
assays[4].hi                       340
assays[4].could_settle             no
assays[4].settling_share_of_range  0.0000
assays[4].open_share_of_range      0.0000
assays[4].settles_when             none
assays[5].assay                    B:hdi_trimer NCO content
assays[5].unit                     mass percent
assays[5].lo                       21.5
assays[5].hi                       22.1
assays[5].could_settle             no
assays[5].settling_share_of_range  0.0000
assays[5].open_share_of_range      0.0000
assays[5].settles_when             none
assays[6].assay                    A+B:conversion
assays[6].unit                     fraction of the scarcer groups
assays[6].lo                       0.95
assays[6].hi                       0.99
assays[6].could_settle             no
assays[6].settling_share_of_range  0.0000
assays[6].open_share_of_range      0.0000
assays[6].settles_when             none
witnesses[0].A                     0.002235 to 0.002236
witnesses[0].B                     0.009107 to 0.009108
witnesses[1].A                     0.006541 to 0.006542
witnesses[1].B                     0.002998 to 0.002999

witnesses[0].at
  assay                       value  unit
  A:polyester_diol OH number  116    mg KOH/g
  A:triol OH number           340    mg KOH/g
  A:hdi_trimer NCO content    ≈21.5  mass percent
  B:polyester_diol OH number  108    mg KOH/g
  B:triol OH number           320    mg KOH/g
  B:hdi_trimer NCO content    ≈22.1  mass percent
  A+B:conversion              ≈0.95  fraction of the scarcer groups

witnesses[1].at
  assay                       value  unit
  A:polyester_diol OH number  108    mg KOH/g
  A:triol OH number           320    mg KOH/g
  A:hdi_trimer NCO content    ≈22.1  mass percent
  B:polyester_diol OH number  116    mg KOH/g
  B:triol OH number           340    mg KOH/g
  B:hdi_trimer NCO content    ≈21.5  mass percent
  A+B:conversion              ≈0.95  fraction of the scarcer groups

assumptions
  - Every true value lies inside its stated range.
  - Ingredients are separate lots unless --shared says otherwise, and each batch has its own conversion unless --same-conversion is given.
  - Masses are the commanded ones. Weighing error is not included.
  - The sol fraction is a share of the reactive ingredients and water. Fillers, capsules and additives without reactive groups are left out.
  - Water keeps its whole mass in the network. The carbon dioxide that leaves is not subtracted.
  - The bounds are proved by interval arithmetic for this model. A real network has loops and side reactions, so its sol fraction differs.
  - The settling results are for an exact measurement. The whole error range of a real one must clear the limit.
  - The settling share is a share of the stated range, not a probability. The open share was not decided either way.

Inputs, digests and derivations are in the JSON output (--format json).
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

Inputs, digests and derivations are in the JSON output (--format json).
```

## `fchem network`

Gel point, sol fraction and strand statistics of an ideal network.

```text
fchem network --illustrative | fchem network [options] --bound-pu --recipe FILE ...
```

- **Claim class:** `Estimated`
- **Regime:** equal reactivity, random A-B bonds, no loops
- **Uncertainty:** declared input ranges only; the error of the model is not estimated
- **Reads:** the files you name
- **Payload:** `schema`, `ok`, `authority`, `model_status`, `grants`, `model`, `bound_pu`, `binding`, `gel_point`, `network`, `densities`, `plateau`, `point`, `scission`, `gel_assay_range` (sometimes)
- **Refuses with:** `FCHEM-CLM-BOUND-UNPROVEN`, `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DATA-COMPOSITION-ENCLOSURE`, `FCHEM-DATA-MARGINAL-COMPOSITION`, `FCHEM-GYM-WITNESS-SCOPE`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-ID-UNKNOWN-COMPOSITION`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-TAIL-UNBOUNDED`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-PLATEAU-PREMISE`, `FCHEM-RUNG-SLOT-SEMANTICS`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem network --illustrative
fchem network
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain not-checked | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{ideal-network}
What would help: lab.sheet PROT-SOL-01; lab.sheet PROT-RHEO-01

Regime: equal reactivity, random A-B bonds, no loops
Uncertainty: declared input ranges only; the error of the model is not estimated

binding.conversion_a                     ≈0.95 (illustrative)
gel_point.squared_conversion             ≈0.816095
gel_point.conversion                     0.9033799003807139 to 0.9033799003807146
gel_point.maximum_feasible_conversion_a  1
gel_point.threshold_reachable            yes
network.sol_fraction                     0.30589973512104696 to 0.30589973512108076
network.dangling_fraction                0.4845460985487986 to 0.48454609854880837
network.effective_junction_mol           0.0015563711330217247 to 0.001556371133022054 mol
network.effective_strand_mol             0.002334556699532586 to 0.002334556699533082 mol
network.phantom_effective_strand_mol     0.0007781855665108621 to 0.0007781855665110271 mol
densities.status                         absent
densities.reason                         Supply --dry-volume-m3 to derive molar densities; --dry-mass-g additionally enables mass density and M_c.
plateau.status                           absent
plateau.reason                           Supply the plateau scope, use temperature, frequency, measured Tg and temperature margin.
scission.status                          absent
scission.reason                          no declared bond-scission support

binding.populations
  name                 slot        side  functionality  amount_mol   mass_g
  participating-water  not given   A     2              ≈0.00333056  ≈0.06
  slot-1/f-2           diol        A     2              ≈0.069869    70
  slot-4/f-3           triol       A     3              ≈0.0196061   10
  slot-2/f-2           isocyanate  B     2              ≈0.107739    ≈23.9396

network.species_sol
  name                 side  initial_mass_fraction  sol_share
  participating-water  A     ≈0.000576925           0.00018759127932746155 to 0.0001875912793274814
  slot-1/f-2           A     ≈0.673079              0.21885649254870518 to 0.21885649254872827
  slot-2/f-2           B     ≈0.23019               0.06902743066233896 to 0.06902743066234654
  slot-4/f-3           A     ≈0.0961542             0.017828220630675476 to 0.01782822063067829

Inputs, digests and derivations are in the JSON output (--format json).
```

## `fchem network cure-tg`

Glass transition at a declared conversion (DiBenedetto).

```text
fchem network cure-tg --uncured-tg-k ... --fully-cured-tg-k ... --lambda ... --validity ... --conversion ...
```

- **Claim class:** `Estimated`
- **Regime:** equal reactivity, random A-B bonds, no loops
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

Regime: equal reactivity, random A-B bonds, no loops
Uncertainty: declared input ranges only; the error of the model is not estimated

model_status                           Estimated
model                                  DiBenedetto
parameters.uncured_tg.method           DSC midpoint
parameters.uncured_tg.temperature      250 K (illustrative)
parameters.fully_cured_tg.method       DSC midpoint
parameters.fully_cured_tg.temperature  350 K (illustrative)
parameters.lambda                      ≈0.5 (illustrative)
validity.material                      single-phase thermoset
validity.process                       during cure
validity.conversion_domain             0 to 1
validity.source                        declared synthetic applicability
validity.status                        declared applicability, not validation
conversion                             ≈0.5 (illustrative)
normalized_shift                       ≈0.333333
predicted_tg                           ≈283.333 K (derived calculation)
numerics                               exact rational envelope over full parameter and conversion supports
uncertainty                            Cartesian support; no joint probability law or physical model-error bound inferred
plateau_premise                        predicted Tg is Derived and cannot substitute for a method-keyed measured Tg band

parameters.uncured_tg.scope
  - synthetic phase

parameters.fully_cured_tg.scope
  - synthetic phase

Inputs, digests and derivations are in the JSON output (--format json).
```

## `fchem meso thermal`

Composite conductivity bounds, effusivity and ideal contact temperature.

```text
fchem meso thermal conductivity|properties|contact|cellular [options]
```

- **Claim class:** `Estimated`
- **Regime:** the applicability ranges the inputs declare; the command refuses outside them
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

Regime: the applicability ranges the inputs declare; the command refuses outside them
Uncertainty: declared input ranges only; the error of the model is not estimated

operation                                conductivity
model_status                             Estimated
model.enclosure_arithmetic               checked rational
model.enclosure_support                  independent input box
inputs.phase1_k                          ≈0.2 W/(m K) (illustrative)
inputs.phase2_k                          ≈0.5 W/(m K) (illustrative)
inputs.phase2_volume_fraction            ≈0.3 (illustrative)
conductivity.wiener_series               ≈0.243902 W/(m K)
conductivity.hashin_shtrikman_lower      ≈0.266667 W/(m K)
conductivity.maxwell_phase1_continuous   ≈0.266667 W/(m K)
conductivity.maxwell_phase2_continuous   ≈0.276596 W/(m K)
conductivity.hashin_shtrikman_upper      ≈0.276596 W/(m K)
conductivity.wiener_parallel             ≈0.29 W/(m K)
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

## `fchem meso foam-thermal`

Thermal properties and first contact of a foam bound to its recipe.

```text
fchem meso foam-thermal --illustrative | fchem meso foam-thermal [options] --foam ...
```

- **Claim class:** `Estimated`
- **Regime:** the applicability ranges the inputs declare; the command refuses outside them
- **Uncertainty:** declared input ranges only; the error of the model is not estimated
- **Reads:** the files you name
- **Payload:** `schema`, `ok`, `authority`, `model_status`, `grants`, `scope`, `binding_scope`, `foam`, `thermal_card`, `selected_article`, `implied_bulk_volume`, `contact_inputs`, `ideal_contact`, `observed_contact`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DATA-COMPOSITION-ENCLOSURE`, `FCHEM-DATA-MARGINAL-COMPOSITION`, `FCHEM-GYM-WITNESS-SCOPE`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-ID-UNKNOWN-COMPOSITION`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-SCALE-SEPARATION`, `FCHEM-PROT-TAIL-UNBOUNDED`, `FCHEM-RUNG-ENDPOINT`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem meso foam-thermal --illustrative
fchem meso foam-thermal
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain inside-declared | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{composite-conductivity}
What would help: lab.sheet PROT-TOUCH-01

Regime: the applicability ranges the inputs declare; the command refuses outside them
Uncertainty: declared input ranges only; the error of the model is not estimated

ideal_contact.diagnostic.contact.contact_temperature      306.75365957219555 to 306.75365957219617 K
ideal_contact.diagnostic.contact.heat_flux_into_body2     335.4167113589481 to 335.41671135894984 W/m^2
ideal_contact.diagnostic.contact.cumulative_heat_into_body2  670.833422717896 to 670.8334227178999 J/m^2
ideal_contact.diagnostic.contact.diffusion_length_body1   0.0003333333333333331 to 0.00033333333333333365 m
ideal_contact.diagnostic.contact.diffusion_length_body2   0.0006831300510639728 to 0.0006831300510639737 m
ideal_contact.diagnostic.properties.body1_effusivity      1499.9999999999984 to 1500.0000000000016 W s^(1/2)/(m^2 K)
ideal_contact.diagnostic.properties.body2_effusivity      51.23475382979794 to 51.23475382979804 W s^(1/2)/(m^2 K)
ideal_contact.diagnostic.properties.body1_diffusivity     ≈0.000000111111 m^2/s
ideal_contact.diagnostic.properties.body2_diffusivity     ≈0.000000466667 m^2/s
observed_contact.status                                   refused
observed_contact.code                                     FCHEM-PROT-SCALE-SEPARATION
observed_contact.reason                                   this foam contact query has no declared measured time window
observed_contact.next_actions                             Supply a caller-declared measured contact-time window for these exact specimen and counterface declarations and their temperature supports; otherwise use the separately labelled ideal diagnostic.
selected_article.basis                                    final-after-co2
selected_article.selection_status                         declared point on original joint support
selected_article.escaped_co2_g                            4
selected_article.capsule_core_share                       ≈0.85
selected_article.final_mass_g                             ≈160.328
selected_article.core_mass_g                              ≈12.75
selected_article.shell_mass_g                             ≈2.25
selected_article.matrix_mass_g                            ≈145.328
selected_article.capsule_fraction                         ≈0.0935579
selected_article.core_fraction                            ≈0.0795242
selected_article.shell_fraction                           ≈0.0140337
selected_article.matrix_fraction                          ≈0.906442
implied_bulk_volume.quantity                              ≈0.00320657 m^3

scope
  - conditional effective bulk foam thermal properties and ideal contact diagnostics

Inputs, digests and derivations are in the JSON output (--format json).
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

recovered_latent_fraction        0.5384191268417976 to 0.538419126841804
uncrystallized_latent_fraction   0.4615808731581959 to 0.46158087315820245
never_nucleated_latent_fraction  0.46158087315819624 to 0.4615808731582023
inputs.temperature               295 K (illustrative)
inputs.hold                      600 s (illustrative)
heterogeneity.quenched_mean      0.5384191268417976 to 0.538419126841804
heterogeneity.annealed_mean      0.5384191268417976 to 0.538419126841804
heterogeneity.cycle_correlation  unidentified
physical_recharge_claim          Indeterminate

scope
  - conditional isothermal population diagnostic

Inputs, digests and derivations are in the JSON output (--format json).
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
final.recovered_latent_fraction        0.3022174465251151 to 0.30221744652516935
final.uncrystallized_latent_fraction   0.6977825534748305 to 0.697782553474885
final.never_nucleated_latent_fraction  0.5311418359653169 to 0.5311418359653359
initial_latent_capacity                1000 J (illustrative)
heterogeneity.quenched_mean            0.3022174465251151 to 0.30221744652516935
heterogeneity.annealed_mean            0.3022174465251151 to 0.30221744652516935
heterogeneity.cycle_correlation        unidentified
physical_recharge_claim                Indeterminate

scope
  - illustrative prescribed-history population diagnostic

Inputs, digests and derivations are in the JSON output (--format json).
```

## `fchem meso foam-recharge`

Melting capacity a foam recovers between uses, from its recipe.

```text
fchem meso foam-recharge --illustrative | fchem meso foam-recharge [options] --foam ... | ... --weighed-article RECIPE RECORD
```

- **Claim class:** `Estimated`
- **Regime:** the applicability ranges the inputs declare; the command refuses outside them
- **Uncertainty:** declared input ranges only; the error of the model is not estimated
- **Reads:** the files you name
- **Payload:** fchem.foam-recharge.v1: `schema`, `ok`, `model_status`, `authority`, `grants`, `evidence_origin`, `measured_data`, `scope`, `formulation_id`, `capsule_id`, `capsule_slot`, `specimen_state`, `transfer_assumption`, `recharge_cycle_index`, `recipe`, `pu_inputs`, `inventory`, `melting_reference`, `thermal_reduction`, `temperature`, `hold`, `classes`, `recovered_latent_fraction`, `uncrystallized_latent_fraction`, `never_nucleated_latent_fraction`, `available_melting_total`, `available_melting_per_final_g`, `unrecharged_melting_total`, `unrecharged_melting_per_final_g`, `capacity_balance_residual`, `integrity_identified_set`, `retained_core_reservoirs`, `crystallization_heat`, `physical_recharge_claim`; fchem.recipe-foam-recharge.v1: `schema`, `ok`, `authority`, `admitted`, `model_status`, `grants`, `scope`, `physical_recharge_claim`, `source_documents_verified`, `foam`, `population_binding`, `inventory`, `model`, `population`, `stages`, `final`, `heterogeneity`, `capsule_state`, `scope_limits`; fchem.weighed-article-recharge.v1: `schema`, `ok`, `model_status`, `authority`, `admitted`, `grants`, `physical_recharge_claim`, `origin`, `recipe_blake3`, `weighing_record_blake3`, `formulation_id`, `composition`, `weighing`, `inventory`, `melting_dsc`, `population_binding`, `thermal_reduction`, `population`, `stages`, `final`, `capsule_integrity`, `retention_is_a_sourced_assumption`, `source_documents_verified`
- **Refuses with:** `FCHEM-CLM-UNSTATED-UNCERTAINTY`, `FCHEM-DATA-COMPOSITION-ENCLOSURE`, `FCHEM-DATA-MARGINAL-COMPOSITION`, `FCHEM-GYM-WITNESS-SCOPE`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-FORMULA-SYNTAX`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-ID-UNKNOWN-COMPOSITION`, `FCHEM-ID-UNKNOWN-ELEMENT`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-PROT-CAPSULE-INTEGRITY`, `FCHEM-PROT-TAIL-UNBOUNDED`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-SCALAR-REDUCTION-UNADMITTED`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem meso foam-recharge --illustrative --time 600
fchem meso foam-recharge
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain inside-declared | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{capsule-crystallisation}
What would help: lab.sheet PROT-DSC-60; lab.sheet PROT-DSC-02

Regime: the applicability ranges the inputs declare; the command refuses outside them
Uncertainty: declared input ranges only; the error of the model is not estimated

available_melting_per_final_g        20.352242994619946 to 24.84229598532484 J/g final article
available_melting_total              2035.2242994619946 to 2455.191218398627 J
unrecharged_melting_per_final_g      17.4477570053798 to 21.297030696923684 J/g final article
unrecharged_melting_total            1744.7757005379804 to 2104.8087816014036 J
recovered_latent_fraction            0.5384191268417976 to 0.538419126841804
inventory.batch_mass_g               100
inventory.capsule_mass_g             30
inventory.within_capsule_core_share  ≈0.7 to ≈0.8 g/g capsule
inventory.retained_co2_fraction      ≈0.2 to ≈0.4 (illustrative)
inventory.escaped_co2                0 to ≈1.16891 g
inventory.full_melting_total         3780 to 4560 J
inventory.full_melting_per_final_g   ≈37.8 to ≈46.1393 J/g final article
temperature                          295 K (illustrative)
hold                                 600 s (illustrative)
physical_recharge_claim              Indeterminate

scope
  - conditional next-melt capacity under the reference protocol; not heat release or a contact-cooling prediction

Inputs, digests and derivations are in the JSON output (--format json).
```

## `fchem meso phase-stability`

Whether a blend stays one phase (Flory-Huggins).

```text
fchem meso phase-stability --segments N1 N2 [N3] --chi CHI12 [CHI13 CHI23] --feed PHI1 PHI2 [PHI3] --source TEXT
```

- **Claim class:** `Estimated`
- **Regime:** the applicability ranges the inputs declare; the command refuses outside them
- **Uncertainty:** declared input ranges only; the error of the model is not estimated
- **Reads:** its arguments only
- **Payload:** `schema`, `model`, `parameter_source`, `colour`, `admitted`, `verdict`, `lower_phase` (sometimes), `tangent_plane_distance` (sometimes), `local_curvature`, `transient_refusal`, `boxes_checked`
- **Refuses with:** `FCHEM-CLM-BOUND-UNPROVEN`, `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-NONFINITE`, `FCHEM-NUM-OVERFLOW`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-SPINODAL-UNREGULARIZED`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem meso phase-stability --segments 100 100 --chi 0.05 --feed 1/2 1/2 --source 'synthetic symmetric blend'
fchem meso phase-stability
Estimated | not admitted | annex:fchem

Passport: declared Estimated | form Absolute | domain not-checked | replay same-isa
Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{flory-huggins}
What would help: no step is known (NoKnownIdentifyingAction)

Regime: the applicability ranges the inputs declare; the command refuses outside them
Uncertainty: declared input ranges only; the error of the model is not estimated

model                   flory-huggins
parameter_source        synthetic symmetric blend
admitted                no
verdict                 splits
lower_phase             ≈0.25, ≈0.75
tangent_plane_distance  -1.8168796405886513e-3, -1.816879640588611e-3
local_curvature         spinodal
transient_refusal       FCHEM-RUNG-SPINODAL-UNREGULARIZED
boxes_checked           2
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

records.last.payload.species_balance_closed     yes
records.last.payload.element_and_charge_closed  yes

records.last.payload.balances
  species  location  initial      current       transfer_delta  binding_delta  reaction_delta  residual
  acid     bulk      0 mol        ≈0.00015 mol  ≈-0.00005 mol   0 mol          ≈0.0002 mol     0 mol
  acid     wipe      0 mol        ≈0.00005 mol  ≈0.00005 mol    0 mol          0 mol           0 mol
  alcohol  bulk      0 mol        ≈0.0002 mol   0 mol           0 mol          ≈0.0002 mol     0 mol
  ester    bulk      ≈0.001 mol   ≈0.0008 mol   0 mol           0 mol          ≈-0.0002 mol    0 mol
  water    bulk      ≈0.0005 mol  ≈0.0003 mol   0 mol           0 mol          ≈-0.0002 mol    0 mol

Inputs, digests and derivations are in the JSON output (--format json).
```

## `fchem migrate film`

Carry a booked inventory through a film into its surroundings.

```text
fchem migrate film --ledger FILE --transport FILE
```

- **Claim class:** `Estimated`
- **Regime:** molar bookkeeping of declared transitions; no rate is predicted from chemistry
- **Uncertainty:** exact balances for the ledger, numerical bounds for film transport; the error of the model is not estimated
- **Reads:** the files you name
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
Uncertainty: exact balances for the ledger, numerical bounds for film transport; the error of the model is not estimated

records.last.payload.duration_s                           3600
records.last.payload.species[0].id                        acid
records.last.payload.species[0].selection_source          exact acid remaining after the booked wipe distributed uniformly by explicit premise
records.last.payload.species[0].selected_d_m2_s           ≈0
records.last.payload.species[0].diffusion.kind            fick-mutual
records.last.payload.species[0].diffusion.frame           polymer
records.last.payload.species[0].diffusion.basis           moles-per-current-volume
records.last.payload.species[0].diffusion.support.lo      ≈0
records.last.payload.species[0].diffusion.support.hi      ≈0
records.last.payload.species[0].diffusion.support.unit    m2/s
records.last.payload.species[0].diffusion.support.kind    Illustrative
records.last.payload.species[0].diffusion.support.source  synthetic neutral-acid mutual D in m2/s
records.last.payload.species[0].diffusion.temperature_k   300, 300
records.last.payload.species[0].diffusion.concentration_mol_m3  0, 100
records.last.payload.species[0].diffusion.state           post-hydrolysis-fixed-film
records.last.payload.species[0].diffusion.constant_model_source  this declared neutral molecular member has no dissociation or continuing reaction
records.last.payload.species[0].gamma.lo                  1
records.last.payload.species[0].gamma.hi                  1
records.last.payload.species[0].gamma.unit                1
records.last.payload.species[0].gamma.kind                Illustrative
records.last.payload.species[0].gamma.source              synthetic stable neutral-region premise
records.last.payload.species[0].substrate.kind            sealed
records.last.payload.species[0].substrate.source          no acid transfer through the backing
records.last.payload.species[0].top.kind                  partition
records.last.payload.species[0].top.reservoir             medium
records.last.payload.species[0].top.volume_m3             ≈0.0001
records.last.payload.species[0].top.initial_mol           0
records.last.payload.species[0].top.partition_reservoir_over_film.support.lo  1
records.last.payload.species[0].top.partition_reservoir_over_film.support.hi  1
records.last.payload.species[0].top.partition_reservoir_over_film.support.unit  1
records.last.payload.species[0].top.partition_reservoir_over_film.support.kind  Illustrative
records.last.payload.species[0].top.partition_reservoir_over_film.support.source  same finite receiver volume with explicitly supplied neutral-acid K and h
records.last.payload.species[0].top.partition_reservoir_over_film.selected  1
records.last.payload.species[0].top.partition_reservoir_over_film.selection_source  explicit point coefficient in this transport document
records.last.payload.species[0].top.transfer_m_s.support.lo  ≈0.000001
records.last.payload.species[0].top.transfer_m_s.support.hi  ≈0.000001
records.last.payload.species[0].top.transfer_m_s.support.unit  m/s
records.last.payload.species[0].top.transfer_m_s.support.kind  Illustrative
records.last.payload.species[0].top.transfer_m_s.support.source  same finite receiver volume with explicitly supplied neutral-acid K and h
records.last.payload.species[0].top.transfer_m_s.selected  ≈0.000001
records.last.payload.species[0].top.transfer_m_s.selection_source  explicit point coefficient in this transport document
records.last.payload.species[0].top.source                same finite receiver volume with explicitly supplied neutral-acid K and h
records.last.payload.species[0].bulk_mol                  0.0001228132715122805
records.last.payload.species[0].substrate_mol             0
records.last.payload.species[0].top_mol                   0.000027186728487708647
records.last.payload.species[0].face_net_transfers_mol    -0, 0.000027186728487709037
records.last.payload.species[0].numerical_audit.attempted_steps  413
records.last.payload.species[0].numerical_audit.accepted_steps  413
records.last.payload.species[0].numerical_audit.positivity_rejections  0
records.last.payload.species[0].numerical_audit.bounds_rejections  0
records.last.payload.species[0].numerical_audit.error_rejections  0
records.last.payload.species[0].numerical_audit.amount_balance_rejections  0
records.last.payload.species[0].numerical_audit.max_amount_balance_relative_error  0.00000000000007228014483236697
records.last.payload.species[0].numerical_audit.max_node_balance_relative_error  0.000000000000007087876834933893
records.last.payload.species[0].numerical_audit.accumulated_local_error_estimate_mol  0.0000000002091181954298068
records.last.payload.species[1].id                        alcohol
records.last.payload.species[1].selection_source          exact created alcohol bulk distributed uniformly by explicit premise
records.last.payload.species[1].selected_d_m2_s           ≈0.000000000001
records.last.payload.species[1].diffusion.kind            fick-mutual
records.last.payload.species[1].diffusion.frame           polymer
records.last.payload.species[1].diffusion.basis           moles-per-current-volume
records.last.payload.species[1].diffusion.support.lo      ≈0.000000000001
records.last.payload.species[1].diffusion.support.hi      ≈0.000000000001
records.last.payload.species[1].diffusion.support.unit    m2/s
records.last.payload.species[1].diffusion.support.kind    Illustrative
records.last.payload.species[1].diffusion.support.source  synthetic alcohol mutual D in m2/s
records.last.payload.species[1].diffusion.temperature_k   300, 300
records.last.payload.species[1].diffusion.concentration_mol_m3  0, 100
records.last.payload.species[1].diffusion.state           post-hydrolysis-fixed-film
records.last.payload.species[1].diffusion.constant_model_source  D is constant throughout this declared molar T/c/state domain
records.last.payload.species[1].gamma.lo                  1
records.last.payload.species[1].gamma.hi                  1
records.last.payload.species[1].gamma.unit                1
records.last.payload.species[1].gamma.kind                Illustrative
records.last.payload.species[1].gamma.source              synthetic stable ideal-region premise
records.last.payload.species[1].substrate.kind            sealed
records.last.payload.species[1].substrate.source          no alcohol transfer through the backing
records.last.payload.species[1].top.kind                  partition
records.last.payload.species[1].top.reservoir             medium
records.last.payload.species[1].top.volume_m3             ≈0.0001
records.last.payload.species[1].top.initial_mol           0
records.last.payload.species[1].top.partition_reservoir_over_film.support.lo  1
records.last.payload.species[1].top.partition_reservoir_over_film.support.hi  1
records.last.payload.species[1].top.partition_reservoir_over_film.support.unit  1
records.last.payload.species[1].top.partition_reservoir_over_film.support.kind  Illustrative
records.last.payload.species[1].top.partition_reservoir_over_film.support.source  same finite receiver volume with explicitly supplied alcohol K and h
records.last.payload.species[1].top.partition_reservoir_over_film.selected  1
records.last.payload.species[1].top.partition_reservoir_over_film.selection_source  explicit point coefficient in this transport document
records.last.payload.species[1].top.transfer_m_s.support.lo  ≈0.000001
records.last.payload.species[1].top.transfer_m_s.support.hi  ≈0.000001
records.last.payload.species[1].top.transfer_m_s.support.unit  m/s
records.last.payload.species[1].top.transfer_m_s.support.kind  Illustrative
records.last.payload.species[1].top.transfer_m_s.support.source  same finite receiver volume with explicitly supplied alcohol K and h
records.last.payload.species[1].top.transfer_m_s.selected  ≈0.000001
records.last.payload.species[1].top.transfer_m_s.selection_source  explicit point coefficient in this transport document
records.last.payload.species[1].top.source                same finite receiver volume with explicitly supplied alcohol K and h
records.last.payload.species[1].bulk_mol                  0.0001154161438563616
records.last.payload.species[1].substrate_mol             0
records.last.payload.species[1].top_mol                   0.00008458385614362937
records.last.payload.species[1].face_net_transfers_mol    -0, 0.00008458385614362977
records.last.payload.species[1].numerical_audit.attempted_steps  572
records.last.payload.species[1].numerical_audit.accepted_steps  572
records.last.payload.species[1].numerical_audit.positivity_rejections  0
records.last.payload.species[1].numerical_audit.bounds_rejections  0
records.last.payload.species[1].numerical_audit.error_rejections  0
records.last.payload.species[1].numerical_audit.amount_balance_rejections  0
records.last.payload.species[1].numerical_audit.max_amount_balance_relative_error  0.000000000000047704895589362195
records.last.payload.species[1].numerical_audit.max_node_balance_relative_error  0.000000000000004378442053365461
records.last.payload.species[1].numerical_audit.accumulated_local_error_estimate_mol  0.0000000008761310259876422
records.last.payload.species[2].id                        ester
records.last.payload.species[2].selection_source          exact remaining ester bulk distributed uniformly by explicit premise
records.last.payload.species[2].selected_d_m2_s           ≈0
records.last.payload.species[2].diffusion.kind            fick-mutual
records.last.payload.species[2].diffusion.frame           polymer
records.last.payload.species[2].diffusion.basis           moles-per-current-volume
records.last.payload.species[2].diffusion.support.lo      ≈0
records.last.payload.species[2].diffusion.support.hi      ≈0
records.last.payload.species[2].diffusion.support.unit    m2/s
records.last.payload.species[2].diffusion.support.kind    Illustrative
records.last.payload.species[2].diffusion.support.source  synthetic ester mutual D in m2/s
records.last.payload.species[2].diffusion.temperature_k   300, 300
records.last.payload.species[2].diffusion.concentration_mol_m3  0, 100
records.last.payload.species[2].diffusion.state           post-hydrolysis-fixed-film
records.last.payload.species[2].diffusion.constant_model_source  D is constant throughout this declared molar T/c/state domain
records.last.payload.species[2].gamma.lo                  1
records.last.payload.species[2].gamma.hi                  1
records.last.payload.species[2].gamma.unit                1
records.last.payload.species[2].gamma.kind                Illustrative
records.last.payload.species[2].gamma.source              synthetic stable ideal-region premise
records.last.payload.species[2].substrate.kind            sealed
records.last.payload.species[2].substrate.source          no ester transfer through the backing
records.last.payload.species[2].top.kind                  partition
records.last.payload.species[2].top.reservoir             medium
records.last.payload.species[2].top.volume_m3             ≈0.0001
records.last.payload.species[2].top.initial_mol           0
records.last.payload.species[2].top.partition_reservoir_over_film.support.lo  1
records.last.payload.species[2].top.partition_reservoir_over_film.support.hi  1
records.last.payload.species[2].top.partition_reservoir_over_film.support.unit  1
records.last.payload.species[2].top.partition_reservoir_over_film.support.kind  Illustrative
records.last.payload.species[2].top.partition_reservoir_over_film.support.source  synthetic finite clean receiver with K=c_medium/c_film and polymer-side h
records.last.payload.species[2].top.partition_reservoir_over_film.selected  1
records.last.payload.species[2].top.partition_reservoir_over_film.selection_source  explicit point coefficient in this transport document
records.last.payload.species[2].top.transfer_m_s.support.lo  ≈0.000001
records.last.payload.species[2].top.transfer_m_s.support.hi  ≈0.000001
records.last.payload.species[2].top.transfer_m_s.support.unit  m/s
records.last.payload.species[2].top.transfer_m_s.support.kind  Illustrative
records.last.payload.species[2].top.transfer_m_s.support.source  synthetic finite clean receiver with K=c_medium/c_film and polymer-side h
records.last.payload.species[2].top.transfer_m_s.selected  ≈0.000001
records.last.payload.species[2].top.transfer_m_s.selection_source  explicit point coefficient in this transport document
records.last.payload.species[2].top.source                synthetic finite clean receiver with K=c_medium/c_film and polymer-side h
records.last.payload.species[2].bulk_mol                  0.0007522236049306197
records.last.payload.species[2].substrate_mol             0
records.last.payload.species[2].top_mol                   0.00004777639506935383
records.last.payload.species[2].face_net_transfers_mol    -0, 0.00004777639506935386
records.last.payload.species[2].numerical_audit.attempted_steps  205
records.last.payload.species[2].numerical_audit.accepted_steps  205
records.last.payload.species[2].numerical_audit.positivity_rejections  0
records.last.payload.species[2].numerical_audit.bounds_rejections  0
records.last.payload.species[2].numerical_audit.error_rejections  0
records.last.payload.species[2].numerical_audit.amount_balance_rejections  0
records.last.payload.species[2].numerical_audit.max_amount_balance_relative_error  0.000000000000033203691532368573
records.last.payload.species[2].numerical_audit.max_node_balance_relative_error  0.0000000000000032966544409403337
records.last.payload.species[2].numerical_audit.accumulated_local_error_estimate_mol  0.00000000027330213519426655
records.last.payload.species[3].id                        water
records.last.payload.species[3].selection_source          exact remaining water bulk distributed uniformly by explicit premise
records.last.payload.species[3].selected_d_m2_s           ≈0.000000000002
records.last.payload.species[3].diffusion.kind            fick-mutual
records.last.payload.species[3].diffusion.frame           polymer
records.last.payload.species[3].diffusion.basis           moles-per-current-volume
records.last.payload.species[3].diffusion.support.lo      ≈0.000000000002
records.last.payload.species[3].diffusion.support.hi      ≈0.000000000002
records.last.payload.species[3].diffusion.support.unit    m2/s
records.last.payload.species[3].diffusion.support.kind    Illustrative
records.last.payload.species[3].diffusion.support.source  synthetic water mutual D in m2/s
records.last.payload.species[3].diffusion.temperature_k   300, 300
records.last.payload.species[3].diffusion.concentration_mol_m3  0, 100
records.last.payload.species[3].diffusion.state           post-hydrolysis-fixed-film
records.last.payload.species[3].diffusion.constant_model_source  D is constant throughout this declared molar T/c/state domain
records.last.payload.species[3].gamma.lo                  1
records.last.payload.species[3].gamma.hi                  1
records.last.payload.species[3].gamma.unit                1
records.last.payload.species[3].gamma.kind                Illustrative
records.last.payload.species[3].gamma.source              synthetic stable ideal-region premise
records.last.payload.species[3].substrate.kind            sealed
records.last.payload.species[3].substrate.source          no water transfer through the backing
records.last.payload.species[3].top.kind                  partition
records.last.payload.species[3].top.reservoir             medium
records.last.payload.species[3].top.volume_m3             ≈0.0001
records.last.payload.species[3].top.initial_mol           0
records.last.payload.species[3].top.partition_reservoir_over_film.support.lo  1
records.last.payload.species[3].top.partition_reservoir_over_film.support.hi  1
records.last.payload.species[3].top.partition_reservoir_over_film.support.unit  1
records.last.payload.species[3].top.partition_reservoir_over_film.support.kind  Illustrative
records.last.payload.species[3].top.partition_reservoir_over_film.support.source  same finite receiver volume with explicitly supplied water K and h
records.last.payload.species[3].top.partition_reservoir_over_film.selected  1
records.last.payload.species[3].top.partition_reservoir_over_film.selection_source  explicit point coefficient in this transport document
records.last.payload.species[3].top.transfer_m_s.support.lo  ≈0.000001
records.last.payload.species[3].top.transfer_m_s.support.hi  ≈0.000001
records.last.payload.species[3].top.transfer_m_s.support.unit  m/s
records.last.payload.species[3].top.transfer_m_s.support.kind  Illustrative
records.last.payload.species[3].top.transfer_m_s.support.source  same finite receiver volume with explicitly supplied water K and h
records.last.payload.species[3].top.transfer_m_s.selected  ≈0.000001
records.last.payload.species[3].top.transfer_m_s.selection_source  explicit point coefficient in this transport document
records.last.payload.species[3].top.source                same finite receiver volume with explicitly supplied water K and h
records.last.payload.species[3].bulk_mol                  0.00015566077413672744
records.last.payload.species[3].substrate_mol             0
records.last.payload.species[3].top_mol                   0.000144339225863254
records.last.payload.species[3].face_net_transfers_mol    -0, 0.00014433922586325884
records.last.payload.species[3].numerical_audit.attempted_steps  619
records.last.payload.species[3].numerical_audit.accepted_steps  619
records.last.payload.species[3].numerical_audit.positivity_rejections  0
records.last.payload.species[3].numerical_audit.bounds_rejections  0
records.last.payload.species[3].numerical_audit.error_rejections  0
records.last.payload.species[3].numerical_audit.amount_balance_rejections  0
records.last.payload.species[3].numerical_audit.max_amount_balance_relative_error  0.00000000000006414862853872569
records.last.payload.species[3].numerical_audit.max_node_balance_relative_error  0.000000000000017985612998927536
records.last.payload.species[3].numerical_audit.accumulated_local_error_estimate_mol  0.0000000017022277627354619

records.last.payload.retained
  species  location  amount    unit  reason
  acid     wipe      ≈0.00005  mol   the already removed 1/20000 mol acid remains in the earlier used wipe and does not re-enter this contact

records.last.payload.numerical_species_balance
  species  initial_mol  final_mol               residual_mol                          relative_error
  acid     ≈0.0002      0.00019999999999998914  -0.000000000000000010869126779167182  0.00000000000005434563389583591
  alcohol  ≈0.0002      0.00019999999999999098  -0.000000000000000009025983085941824  0.00000000000004512991542970912
  ester    ≈0.0008      0.0007999999999999735   -0.00000000000000002656295322589486   0.000000000000033203691532368573
  water    ≈0.0003      0.00029999999999998143  -0.000000000000000018539857149502126  0.00000000000006179952383167375

Inputs, digests and derivations are in the JSON output (--format json).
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

Inputs, digests and derivations are in the JSON output (--format json).
```

## `fchem decide touch contact`

Whether a rival foam takes up more heat on touch than the reference foam.

```text
fchem decide touch contact MELTING_C FUSION_J_G [--errors K J_G] [--reference-errors K J_G] [--seconds 60|1800|28800]
```

- **Claim class:** `Estimated`
- **Regime:** the study's grid: 18 to 38 °C and 50 to 250 J/g for contact, freezing at 20 to 28 °C for recharge
- **Uncertainty:** the error ranges on the command line; the error of the slab model is not included
- **Reads:** its arguments only
- **Payload:** `schema`, `question`, `requirement`, `verdict`, `at_center`, `difference`, `flipping`, `distance_to_change`, `inputs`, `source`, `limitations`
- **Refuses with:** `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-OVERFLOW`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-SOURCE-UNRESOLVED`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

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
difference.exact_center                      ≈0.461563
difference.exact_lo                          ≈-0.136804
difference.exact_hi                          ≈1.06016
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
  - Heat taken up is not a comfort or coolness rating.

Inputs, digests and derivations are in the JSON output (--format json).
```

## `fchem decide touch recharge`

Whether a foam gives back enough of its fusion heat overnight.

```text
fchem decide touch recharge MELTING_C FUSION_J_G [--errors K J_G] [--supercooling K] [--supercooling-error K] [--threshold 0.8|0.9|0.95]
```

- **Claim class:** `Estimated`
- **Regime:** the study's grid: 18 to 38 °C and 50 to 250 J/g for contact, freezing at 20 to 28 °C for recharge
- **Uncertainty:** the error ranges on the command line; the error of the slab model is not included
- **Reads:** its arguments only
- **Payload:** `schema`, `question`, `requirement`, `verdict`, `at_center`, `difference`, `flipping`, `distance_to_change`, `inputs`, `source`, `limitations`
- **Refuses with:** `FCHEM-IO-SCHEMA-INVALID`, `FCHEM-NUM-OVERFLOW`, `FCHEM-RUNG-OUT-OF-DOMAIN`, `FCHEM-RUNG-SOURCE-UNRESOLVED`, `FCHEM-SUB-INTERNAL`, `FCHEM-WK-BUDGET`

```console
$ fchem decide touch recharge 27.10 100 --supercooling 4 --supercooling-error 0.10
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
difference.exact_center                          ≈0.01077
difference.exact_lo                              ≈-0.03003
difference.exact_hi                              ≈0.05158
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

Inputs, digests and derivations are in the JSON output (--format json).
```

## `fchem durability screen`

Whether a durability question can be answered, and what to measure if not.

```text
fchem durability screen REQUIREMENT|- [--plan PLAN]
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
What would help: Ask about a state after a declared exposure instead, and measure it. In order: dry-and-retest reversibility, with a dry-control arm; humidity-only / migrant-only / light-only factorial (light arm with its dark control at matched specimen T and RH); surface state before and after a cleaner-wipe program; extraction, with GPC/IR of the extract; DMA near 1 Hz at 32-37 °C; probe tack with every mandatory axis, before and after each arm.
Deciding measurement: dry-and-retest reversibility, with a dry-control arm
Protocols: PROT-AGE-05, PROT-DMA-01, PROT-AGE-01, PROT-AGE-03, PROT-AGE-06, PROT-SURF-01, PROT-AGE-07, PROT-SOL-01, PROT-TACK-01

Regime: whether the question can be answered at all; no durability is predicted
Uncertainty: a requirement written with the wrong horizon is screened as written

task                 TASK-J-B-02-01
question             Won't turn sticky over time
horizon              over-time
screen               refused
plan_source          data/journeys/j-b-02-coating-refusal/protocols.toml
steps[0].measure     dry-and-retest reversibility, with a dry-control arm
steps[0].protocols   PROT-AGE-05, PROT-DMA-01
steps[0].cost        ≈0.5 to 2 relative cost units
steps[0].cost_basis  illustrative
steps[1].measure     humidity-only / migrant-only / light-only factorial (light arm with its dark control at matched specimen T and RH)
steps[1].protocols   PROT-AGE-01, PROT-AGE-03, PROT-AGE-06
steps[1].cost        1 to 4 relative cost units
steps[1].cost_basis  illustrative
steps[2].measure     surface state before and after a cleaner-wipe program
steps[2].protocols   PROT-SURF-01, PROT-AGE-07
steps[2].cost        2 to 5 relative cost units
steps[2].cost_basis  illustrative
steps[3].measure     extraction, with GPC/IR of the extract
steps[3].protocols   PROT-SOL-01
steps[3].cost        3 to 6 relative cost units
steps[3].cost_basis  illustrative
steps[4].measure     DMA near 1 Hz at 32-37 °C
steps[4].protocols   PROT-DMA-01
steps[4].cost        4 to 7 relative cost units
steps[4].cost_basis  illustrative
steps[5].measure     probe tack with every mandatory axis, before and after each arm
steps[5].protocols   PROT-TACK-01
steps[5].cost        5 to 8 relative cost units
steps[5].cost_basis  illustrative
still_open           the mapping from chamber or model time to field time: no measurement in the plan supplies it (MR47; DUR4 (§9.6) is the only route to a duty bound), owner input `thresholds` is unset (OPEN-OWN-11), owner input `duty` is unset (OPEN-OWN-11), owner input `polyol-class` is unset (OPEN-OWN-10)

contingencies
  after                                                                                                               if_observed                                                 then
  dry-and-retest reversibility, with a dry-control arm                                                                drying reverses the tack (the dry control does not change)  run the humidity-only arm of the factorial first: the water-uptake channel leads
  dry-and-retest reversibility, with a dry-control arm                                                                the tack persists after drying                              run the migrant-only and light-only arms and the extraction first: an irreversible channel (scission or migrant) leads
  humidity-only / migrant-only / light-only factorial (light arm with its dark control at matched specimen T and RH)  the light arm changes tack and its dark control does not    add PROT-SPEC-01 carbonyl and formate markers before attributing the change to photo-oxidation
  surface state before and after a cleaner-wipe program                                                               the wipe changes the surface readouts but not the bulk DMA  treat the tack as a surface-state effect and keep the bulk G' rank screen out of the verdict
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

Inputs, digests and derivations are in the JSON output (--format json).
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

Inputs, digests and derivations are in the JSON output (--format json).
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

artefact                fchem-pcm-ma11101896
basis                   Licence(CC-BY-4.0)
licence_tier            T-OPEN
as_of                   no date given: grants that can expire are denied
purposes[0].purpose     Obtain
purposes[0].allowed     yes
purposes[0].conditions  attribution
purposes[1].purpose     Retain
purposes[1].allowed     yes
purposes[1].conditions  attribution
purposes[2].purpose     Compute
purposes[2].allowed     yes
purposes[2].conditions  attribution
purposes[3].purpose     Train
purposes[3].allowed     yes
purposes[3].conditions  attribution
purposes[4].purpose     Validate
purposes[4].allowed     yes
purposes[4].conditions  attribution
purposes[5].purpose     Publish
purposes[5].allowed     yes
purposes[5].conditions  attribution
purposes[6].purpose     RedistributeRaw
purposes[6].allowed     yes
purposes[6].conditions  attribution
purposes[7].purpose     RedistributeDerived
purposes[7].allowed     yes
purposes[7].conditions  attribution

purposes[0].scope
  - AnyUse

purposes[1].scope
  - AnyUse

purposes[2].scope
  - AnyUse

purposes[3].scope
  - AnyUse

purposes[4].scope
  - AnyUse

purposes[5].scope
  - AnyUse

purposes[6].scope
  - AnyUse

purposes[7].scope
  - AnyUse

Inputs, digests and derivations are in the JSON output (--format json).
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

label                         Estimated, sealed-scored (unwitnessed)
entry_id                      synthetic-example/bulk-density
scores[0].arm                 NULL-0
scores[0].rule                WeightedIntervalScore
scores[0].mean                9.633333333333333
scores[0].interval_90.mean    60
scores[0].interval_90.inside  4
scores[1].arm                 NULL-1
scores[1].rule                IntervalWinklerScore
scores[1].mean                186.66666666666666
scores[1].interval_90.mean    186.66666666666666
scores[1].interval_90.inside  2
scores[2].arm                 model
scores[2].rule                IntervalWinklerScore
scores[2].mean                113.33333333333333
scores[2].interval_90.mean    113.33333333333333
scores[2].interval_90.inside  1
lowest_interval_90            NULL-0
unit                          kg/m^3
observations.count            4
observations.groups           3
observations.ingested_at      2026-01-02T00:00:00Z
observations.source           synthetic example
exposure.class                synthetic
exposure.note                 Synthetic. Nothing was predicted or measured.
horizon                       synthetic
seal.sealed_at                2026-01-01T00:00:00Z
seal.witness_status           unwitnessed

limitations
  - Lower is better. Compare forecasts by interval_90 only: their registered rules can have different scales.
  - No forecast registered a comparison by interval_90. It describes these observations and is no test. With few groups, chance alone can decide it.
  - Each group counts once, however many observations it has. The file says which observations belong together; nothing checks it.
  - Only the arrival of the observations is later than the seal. The files do not say when they were measured, or whether they were public already: read `exposure`.
  - The order of seal and arrival rests on the dates in the two files. No witness confirms them. The root digest does not cover the date of the seal, its witness status or its marks for excluded forecasts.
  - Anyone can seal other forecasts and get a consistent seal. Compare `seal.root_blake3` with the root that was published before the data arrived.
  - Only the observations that were sent are scored. This says nothing about those that were not. The registered horizon is printed and not checked.

Inputs, digests and derivations are in the JSON output (--format json).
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
receipt.properties.w_pcm                      ≈0.3

limitations
  - Green means that every stage ended in a way the journey allows at this phase. It is not a claim about a material.
  - The admission receipts in `receipt` were issued to the test harness while it ran. This program admits nothing.
  - A profile that runs on synthetic cards, such as `known-answer`, checks the calculation. Its numbers describe no real foam.
  - The revision is the one that the program was built from. The journey files are read when it runs.

Inputs, digests and derivations are in the JSON output (--format json).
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

Inputs, digests and derivations are in the JSON output (--format json).
```

## Refusal codes

| Code | Verbs | What it means, or what would decide the question |
|---|---|---|
| `FCHEM-CLM-BOUND-UNPROVEN` | `compare gel`, `compare sol`, `network`, `meso phase-stability`, `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-ENDPOINT-SCOPE` | `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-FLIP-UNCALIBRATED` | `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-GATE-AS-EVIDENCE` | `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-INSUFFICIENT-CLUSTERS` | `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-MISSING-ANCHOR` | `pack inspect`, `pack verify`, `pack rights`, `journey run` | The refusal carries the reason. |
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
| `FCHEM-CLM-UNSTATED-UNCERTAINTY` | `formulate pu`, `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `network cure-tg`, `meso thermal`, `meso foam-thermal`, `meso recharge`, `meso recharge-history`, `meso foam-recharge`, `migrate ledger`, `migrate film`, `pack inspect`, `pack verify`, `pack rights`, `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-VERIFIER-DENY` | `journey run` | The refusal carries the reason. |
| `FCHEM-CLM-VVREG-CAP` | `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-AXES-MISSING` | `pack inspect`, `pack verify`, `pack rights`, `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-CIRCULAR-TARGET` | `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-COMPOSITION-ENCLOSURE` | `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `meso foam-thermal`, `meso foam-recharge`, `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-EMIT-FAMILY-LIMIT` | `pack inspect`, `pack verify`, `pack rights`, `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-EMIT-GRAMMAR` | `pack inspect`, `pack verify`, `pack rights`, `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-EXTENSION-MISSING` | `pack inspect`, `pack verify`, `pack rights`, `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-LINEAGE-AUDIT-MISSING` | `pack inspect`, `pack verify`, `pack rights`, `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-MARGINAL-COMPOSITION` | `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `meso foam-thermal`, `meso foam-recharge`, `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-PACK-RULE` | `pack inspect`, `pack verify`, `pack rights`, `journey run` | Not in the catalogue yet. The refusal carries the reason. |
| `FCHEM-DATA-POOLING-UNREGISTERED` | `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-RIGHTS-PURPOSE` | `pack inspect`, `pack verify`, `pack rights`, `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-ROLE-DESTINATION` | `pack inspect`, `pack verify`, `pack rights`, `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-SPLIT-CUTS-GROUP` | `pack inspect`, `pack verify`, `pack rights`, `journey run` | The refusal carries the reason. |
| `FCHEM-DATA-SPREAD-AS-UNCERTAINTY` | `journey run` | The refusal carries the reason. |
| `FCHEM-DUR-BELOW-TESTED-T` | `durability screen`, `journey run` | The refusal carries the reason. |
| `FCHEM-DUR-OUT-OF-HORIZON` | `journey run` | The refusal carries the reason. |
| `FCHEM-DUR-PATH-LAW-UNDECLARED` | `journey run` | The refusal carries the reason. |
| `FCHEM-DUR-SERVICE-LIFE` | `durability screen`, `journey run` | Virtual record offered as Validated; "years" outside a conforming ConditionalPrognosis (§9.7); extrapolation across a mechanism flag. Decided by: predict.seal; "after exposure X"; one regime |
| `FCHEM-DUR-TRANSITION-UNDECLARED` | `migrate ledger`, `migrate film`, `journey run` | The refusal carries the reason. |
| `FCHEM-GYM-EXCEEDS-MACHINE-LAW` | `journey run` | Run without dry run; op outside the closed set; VOI before G-GYM-08; envelope; slicing; missing capability; reused key. Decided by: study.estimate; a supported op; the gap ladder; cheaper method or owner override; owner CLI; new key |
| `FCHEM-GYM-JOURNEY-RED` | `journey run` | Not in the catalogue yet. The refusal carries the reason. |
| `FCHEM-GYM-NULL-MISSING` | `score`, `journey run` | Binary use of a bounds-only task; unaudited task; a foil-role assignment (by assignment ID in the frozen cohort, not by material; R3X review, EP-23) offered as a candidate; scored claim without null arms. Decided by: Owner ruling; task.audit; remove the control assignment, or submit a new candidate design with its own identity; add nulls |
| `FCHEM-GYM-PRESEAL-INGEST` | `score`, `journey run` | Lane violations: sealed read, uncommitted request, α budget, sealed lineage, cluster reuse, citation without receipt; scoring a pre-seal ingest; a seal without an accepted acquisition commitment. Decided by: As robotics FROB-REF-840…845; a fresh seal; report as sealed-scored (unwitnessed) |
| `FCHEM-GYM-PSEUDOREPLICATION` | `journey run` | The refusal carries the reason. |
| `FCHEM-GYM-SCORE-REPRESENTATION` | `score`, `journey run` | A scoring rule not proper for the registered representation (CRPS on a quantile-only forecast; a probability score on a forecast that emitted none); a latent-property forecast scored directly against noisy observations without applying the registered measurement operator or error-corrected rule, or quantile-only convolution without a full distribution or bounds (§10.2; R6X review, ED-10); a population score or calibration claim from complete cases under outcome-dependent withdrawal, from capped IPCW without a valid bias bound, or from a cap applied to a zero-ascertainment subgroup (§10.2; fchem-vv scores, fchem-gym registry; R3X review, EP-12, EP-13; R6X review, ED-02). Decided by: Weighted interval score on the grid, or register a full distribution; bind ScoringTarget observation law or error-corrected rule; partial-identification bounds, uncapped/restricted IPCW or capped IPCW with tilted target or valid bias bound, or "conditional on ascertainment" |
| `FCHEM-GYM-SCORING-TARGET` | `score`, `journey run` | A scoring rule not proper for the registered representation (CRPS on a quantile-only forecast; a probability score on a forecast that emitted none); a latent-property forecast scored directly against noisy observations without applying the registered measurement operator or error-corrected rule, or quantile-only convolution without a full distribution or bounds (§10.2; R6X review, ED-10); a population score or calibration claim from complete cases under outcome-dependent withdrawal, from capped IPCW without a valid bias bound, or from a cap applied to a zero-ascertainment subgroup (§10.2; fchem-vv scores, fchem-gym registry; R3X review, EP-12, EP-13; R6X review, ED-02). Decided by: Weighted interval score on the grid, or register a full distribution; bind ScoringTarget observation law or error-corrected rule; partial-identification bounds, uncapped/restricted IPCW or capped IPCW with tilted target or valid bias bound, or "conditional on ascertainment" |
| `FCHEM-GYM-WITNESS-SCOPE` | `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `meso foam-thermal`, `meso foam-recharge`, `journey run` | The refusal carries the reason. |
| `FCHEM-ID-COMPOSITION-UNCLOSED` | `formula parse`, `formula reaction`, `formula balance`, `formulate pu`, `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `network cure-tg`, `meso thermal`, `meso foam-thermal`, `meso recharge`, `meso recharge-history`, `meso foam-recharge`, `meso phase-stability`, `migrate ledger`, `migrate film`, `screen melting`, `journey run` | The refusal carries the reason. |
| `FCHEM-ID-EQUIVALENCE-TRANSPORT` | `journey run` | The refusal carries the reason. |
| `FCHEM-ID-ESTIMAND-MISMATCH` | `compare index`, `compare gel`, `compare sol`, `compare latent`, `journey run` | The refusal carries the reason. |
| `FCHEM-ID-FORMULA-SYNTAX` | `formula parse`, `formula reaction`, `formula balance`, `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `meso foam-thermal`, `meso foam-recharge`, `migrate ledger`, `migrate film`, `journey run` | The refusal carries the reason. |
| `FCHEM-ID-HISTORY-MISMATCH` | `journey run` | The refusal carries the reason. |
| `FCHEM-ID-ISOTOPE-CONVENTION` | `journey run` | The refusal carries the reason. |
| `FCHEM-ID-JOINT-SUPPORT` | `journey run` | The refusal carries the reason. |
| `FCHEM-ID-MISSING-AXIS` | `formulate pu`, `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `network cure-tg`, `meso thermal`, `meso foam-thermal`, `meso recharge`, `meso recharge-history`, `meso foam-recharge`, `migrate ledger`, `migrate film`, `journey run` | The refusal carries the reason. |
| `FCHEM-ID-POOLED-METHOD` | `journey run` | The refusal carries the reason. |
| `FCHEM-ID-REFERENCE-SCOPE` | `journey run` | The refusal carries the reason. |
| `FCHEM-ID-SOURCE-AMBIGUOUS` | `compare index`, `compare gel`, `compare sol`, `compare latent`, `journey run` | The refusal carries the reason. |
| `FCHEM-ID-STATE-REQUIRED` | `journey run` | The refusal carries the reason. |
| `FCHEM-ID-UNKNOWN-COMPOSITION` | `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `meso foam-thermal`, `meso foam-recharge`, `journey run` | The refusal carries the reason. |
| `FCHEM-ID-UNKNOWN-ELEMENT` | `formula parse`, `formula reaction`, `formula balance`, `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `meso foam-thermal`, `meso foam-recharge`, `migrate ledger`, `migrate film`, `journey run` | The refusal carries the reason. |
| `FCHEM-IO-BIGSMILES-DESC` | `journey run` | The refusal carries the reason. |
| `FCHEM-IO-GRAPH-SIZE-CAP` | `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `screen melting`, `journey run` | The refusal carries the reason. |
| `FCHEM-IO-MWD-INVALID` | `journey run` | The refusal carries the reason. |
| `FCHEM-IO-SCHEMA-INVALID` | all | Not in the catalogue yet. The refusal carries the reason. |
| `FCHEM-IO-SMARTS-UNSUPPORTED` | `journey run` | The refusal carries the reason. |
| `FCHEM-IO-SMILES-STEREO-AMBIG` | `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `screen melting`, `journey run` | The refusal carries the reason. |
| `FCHEM-IO-SMILES-SYNTAX` | `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `screen melting`, `journey run` | The refusal carries the reason. |
| `FCHEM-IO-SMILES-VALENCE` | `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `screen melting`, `journey run` | The refusal carries the reason. |
| `FCHEM-NUM-NONFINITE` | `formula balance`, `formulate pu`, `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `network cure-tg`, `meso thermal`, `meso foam-thermal`, `meso recharge`, `meso recharge-history`, `meso foam-recharge`, `meso phase-stability`, `migrate ledger`, `migrate film`, `pack inspect`, `pack verify`, `pack rights`, `score`, `journey run` | The refusal carries the reason. |
| `FCHEM-NUM-OVERFLOW` | `formula parse`, `formula reaction`, `formula balance`, `formulate pu`, `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `network cure-tg`, `meso thermal`, `meso foam-thermal`, `meso recharge`, `meso recharge-history`, `meso foam-recharge`, `meso phase-stability`, `migrate ledger`, `migrate film`, `screen melting`, `decide touch contact`, `decide touch recharge`, `pack inspect`, `pack verify`, `pack rights`, `score`, `journey run` | The refusal carries the reason. |
| `FCHEM-PROT-CAPSULE-INTEGRITY` | `meso recharge`, `meso recharge-history`, `meso foam-recharge`, `journey run` | Physics a card or law does not cover (§38.7): frequency outside the fit support (wraps FS-MAT-VISCO-OUT-OF-BAND); recharge from equilibrium PcmComposite; a homogenised contact result below the validated time; humidity-dependent viscoelastic output; capsule integrity inferred, or read from a DSC enthalpy ratio alone, not measured (INV-RUNG-490; R6X review, S04); cell-gas drift without measured gas (R2 review). Decided by: The §38.7 evidence-action plan head: DMA in band; slow-rate DSC cooling; a measured contact transient; dry against humid DMA; an orthogonal integrity observation (SEM or micro-CT, labelling, extraction) of excised foam, with its DSC; a gas-composition and k series |
| `FCHEM-PROT-EXTRACT-UNDEFINED` | `journey run` | Condition outside the card's box; rule undefined on the trace. Decided by: Admitted condition; new card or task |
| `FCHEM-PROT-NO-CONDITIONING` | `journey run` | "Conformant" without a pinned licensed edition; card edited after first run; missing representation field or conditioning. Decided by: InspiredBy; new id; supply the field |
| `FCHEM-PROT-SCALE-SEPARATION` | `meso thermal`, `meso foam-thermal`, `journey run` | Physics a card or law does not cover (§38.7): frequency outside the fit support (wraps FS-MAT-VISCO-OUT-OF-BAND); recharge from equilibrium PcmComposite; a homogenised contact result below the validated time; humidity-dependent viscoelastic output; capsule integrity inferred, or read from a DSC enthalpy ratio alone, not measured (INV-RUNG-490; R6X review, S04); cell-gas drift without measured gas (R2 review). Decided by: The §38.7 evidence-action plan head: DMA in band; slow-rate DSC cooling; a measured contact transient; dry against humid DMA; an orthogonal integrity observation (SEM or micro-CT, labelling, extraction) of excised foam, with its DSC; a gas-composition and k series |
| `FCHEM-PROT-TAIL-UNBOUNDED` | `formulate recipe`, `formulate weighed`, `compare index`, `compare gel`, `compare sol`, `compare latent`, `network`, `meso foam-thermal`, `meso foam-recharge`, `journey run` | The refusal carries the reason. |
| `FCHEM-RUNG-DIFFUSION-KIND` | `migrate film`, `journey run` | The refusal carries the reason. |
| `FCHEM-RUNG-ENDPOINT` | `meso thermal`, `meso foam-thermal`, `journey run` | The refusal carries the reason. |
| `FCHEM-RUNG-OUT-OF-DOMAIN` | `compare gel`, `compare sol`, `compare latent`, `network`, `network cure-tg`, `meso thermal`, `meso foam-thermal`, `meso recharge`, `meso recharge-history`, `meso foam-recharge`, `meso phase-stability`, `migrate ledger`, `migrate film`, `screen melting`, `decide touch contact`, `decide touch recharge`, `journey run` | The refusal carries the reason. |
| `FCHEM-RUNG-PLATEAU-PREMISE` | `compare gel`, `compare sol`, `network`, `migrate ledger`, `migrate film`, `journey run` | The refusal carries the reason. |
| `FCHEM-RUNG-SCALAR-REDUCTION-UNADMITTED` | `meso recharge`, `meso recharge-history`, `meso foam-recharge`, `journey run` | The refusal carries the reason. |
| `FCHEM-RUNG-SLOT-SEMANTICS` | `compare gel`, `compare sol`, `network`, `network cure-tg`, `migrate ledger`, `migrate film`, `journey run` | The refusal carries the reason. |
| `FCHEM-RUNG-SOURCE-UNRESOLVED` | `migrate film`, `screen melting`, `decide touch contact`, `decide touch recharge`, `journey run` | The refusal carries the reason. |
| `FCHEM-RUNG-SPINODAL-UNREGULARIZED` | `meso phase-stability`, `migrate film`, `journey run` | The refusal carries the reason. |
| `FCHEM-RUNG-TRANSPORT-KINEMATICS` | `migrate film`, `journey run` | The refusal carries the reason. |
| `FCHEM-SUB-CAMPAIGN-UNAPPROVED` | `journey run` | The refusal carries the reason. |
| `FCHEM-SUB-CHECKPOINT-MISMATCH` | `journey run` | The refusal carries the reason. |
| `FCHEM-SUB-HOST-UNQUALIFIED` | `journey run` | The refusal carries the reason. |
| `FCHEM-SUB-INTERNAL` | all | Not in the catalogue yet. The refusal carries the reason. |
| `FCHEM-SUB-RUNTIME-PROFILE` | `journey run` | The refusal carries the reason. |
| `FCHEM-WK-BUDGET` | all | The refusal carries the reason. |
