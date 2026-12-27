# The staged `fchem` command line

One binary over commands that already work (FW-51.08). Each verb calls a library function, or an example file of
`crates/`, and puts its record in one `fchem.cli-envelope.v1` result. The logic of two verbs lives here. `compare`
(FW-51.10) is `src/compare.rs` with `src/compare/exact.rs` and `src/compare/sol.rs`, on equivalents computed by
`fchem-formulation`. `score` (FW-78.04) is `src/score.rs`, on the interval score of `fchem-vv`. Its weighted interval
score belongs in `fchem-vv`, beside the other scores. FW-51.02 moves this crate to `crates/fchem-cli` when the root
workspace may hold it.

The interface is the [v1 CLI contract](../../docs/delivery/FW-51/FCHEM_CLI_V1_CONTRACT.md). This file covers what the
staged build adds or does differently.

## What a result says

- `provenance` is `annex:fchem`.
- `claim_class` is `NoClaim`, `Estimated` or `Refused`. The type that holds it has no other success values, so no verb can
  print `Verified` or `Validated`. Exact arithmetic prints `NoClaim` here because this binary has no admission path.
- `admitted` is `false`, `grants` is empty and `writes_to_chemdb` is `false`. These are literals in the writer.
- `payload` is the wrapped command's own record, unchanged. A command that prints several lines becomes
  `{"records":[…]}`.
- `conservation_residuals` appears for `formula balance` and `formula reaction`. The wrapper recomputes the atom and
  charge sums from the printed coefficients.
- A table rounds a number with more than nine significant digits to six. When the ends of a range agree that far, it prints
  one number. `≈` marks a rounded number and every fraction written as a decimal, also an exact one such as 1/20. The JSON
  has every digit.
- What a refusal says is wrong has its exact fractions as decimals, in the JSON too. Here a decimal without `≈` is exact. One with
  `≈` is rounded or has more than nine places. It has six significant digits, and a whole number above that all of its digits. It
  gets up to 15 if it would read like another number of the sentence, or like a round number that it is not. If 15 are not
  enough, the sentence stays exact. Values in quotation marks, values that were typed on the command line and those in the
  advice also stay exact. So do short fractions, except before g, kg, mg, g/cm³, kg/m³, m, m³, eq, g/eq, J/g, kJ/kg and %.
- A table names each top-level field of the payload that it leaves out, and marks with `(part)` one that it shows only in
  part. A verb's help has each option on a line of its own, and its example as a command to paste.
- `git_rev` is the value of `FCHEM_GIT_REV` when the binary was compiled, and `unrecorded` without it. Setting the
  variable later changes nothing. The binary never asks Git.
- `fchem --version`, `-V` and `fchem version` print the version, the commit and the compiler as plain text, or with
  `--format json` as one `fchem.cli-version.v1` object. The commit and the compiler are those that every result names.
  `fchem help VERB` and `fchem --help VERB` give what `fchem VERB --help` gives.
- `peak_rss_mib` is read from `/proc` and is `null` where that does not exist, including macOS.

## Comparing two recipes

`compare index`, `compare gel`, `compare latent` and `compare sol` decide whether recipe A is higher than recipe B for
**every** value in the stated ranges. The first three are exact as long as their fractions fit into 128 bits.
`compare sol` has its own rules, below.

- Each quantity is a ratio of two sums of products, and an input enters at most one product in each. So the ratio A/B is
  monotone in each input taken alone, and its extremes lie at corners of the ranges. The verdict is exact rational
  arithmetic. `compare gel` compares squared conversions.
- A dose worked out `from_index` is a fraction of about twenty digits, so recipes with four digits per value can outgrow
  128 bits. Then every sum is rounded outwards by less than one part in 10^10. Each printed range holds the exact one,
  each settling range lies inside the exact one, and `difference.attained` is false. `assumptions` says so. A question
  that hangs on less than one part in 10^9 is refused with `FCHEM-NUM-OVERFLOW`. A recipe and its copy are still equal.
- `compare latent` gives the heat that the capsules take up if every core melts, per gram of everything dosed. That is an
  upper limit. It says nothing about melting temperature, contact time or how a surface feels.
  Core and capsule heats use J/g. The comparison refuses an upper endpoint above 3000 J/g to catch common
  unit mistakes. Smaller entries can still have the wrong unit. The caller must check the source units.
- Ingredients count as separate lots unless `--shared` says otherwise. A shared lot has one value in both recipes. The
  result also says what one lot of each common ingredient would change.
- `not_separated` comes with two input points that put a different recipe ahead, or that tie.
- For each assay the result gives the exact part of its range that would settle the question. `excluded_ends` names the
  ends that do not belong to it, because the recipes can tie there. No single assay can settle an open question at every
  value, because the lead changes continuously. The order of the list is by share of the stated range. That is not a
  probability, and cost is not considered.
- `difference` bounds A minus B. The bounds are attained unless a shared input can pull the ratio either way, as a polyol
  lot can. Then they are safe but can be wide. The verdict does not use them.
- `compare gel` answers only when both recipes gel at every stated value, which it decides exactly. A mixture that branches
  too little, or in which one kind of group can run out first, has no gel point to compare.
- Also refused: index and gel comparisons of files on different entry bases or that differ on counting acids; a shared
  slot that names two ingredients, states different quantities or has two functionalities; a missing functionality or heat
  of melting; and a heat given as one number without a range.
- For `eq_weight = [44, 46]` in g/eq, an index target needs a labelled value such as `eq_weight_nominal = 44.25`.
  The compiler fixes the dose at that value. The comparison retains the whole interval. A quoted exact value such as
  `eq_weight = "177/4"` needs no label. An unlabelled range cannot supply the dose.
- Not covered: weighing error and the error of a real assay.

At run time each recipe's index range must equal the one `fchem-formulation` reports, and each gel threshold must equal
`fchem-rung-network`'s. A mismatch is an internal error and prints no comparison.

**`compare sol`** compares the sol fraction: the share of the reactive ingredients that no bond ties to the network. A
solvent can extract it, and it can migrate to a surface. So can every additive without reactive groups, which `dry_film`
counts too.

- The sol fraction is the root of an equation, so its extremes need not lie at corners. `fchem_rung_network::range` bounds
  it over whole boxes of values with outward-rounded intervals, and cuts the boxes until the order is proved. Its module
  text gives the argument. Single points are tried only to find the two that `not_separated` needs.
- `--conversion LO,HI` is required, because a recipe file does not say how far the cure went. It is the conversion of the
  groups that run out first, so 1 means that the reaction could go no further, at any index. Each batch has its own
  conversion unless `--same-conversion` is given.
- The verdict can be `undecided`. Then the search used up its budget because the recipes come very close somewhere in the
  ranges. `not_separated` still needs two printed points. `equal` means that neither recipe gels at any stated value, or
  that both are one recipe with the same lots and the same conversion, in batches of any size.
- For each measurement the result gives the parts of its range that were proved to settle the question. `higher` is `A`,
  `B`, or `neither` where both sol fractions are the same. What was proved to settle nothing and what stayed open are kept
  apart: `open_share_of_range` is the open part. Pairs of measurements are not examined.
- `ranges_overlap` is `null` when the bounds are too loose to tell.
- `ranges` and `difference` are outer bounds. `attained` says whether some stated values come within 0.0002 of both ends.
- Ingredients without reactive groups are left out of the mass and listed in `not_in_the_network`. Water keeps its whole
  mass; the carbon dioxide that leaves is not subtracted.
- `dry_film.loose_share` bounds the loose share of the film that is left when everything volatile has evaporated: the sol and
  all additives without reactive groups, divided by the mass of the film. The recipe decides what is volatile
  outside the network: a `solvent` is, and nothing else, unless its line says `volatile`. Water and every ingredient with
  an assay belong to the network. A `filler`, a `pcm_capsule` and a `matrix` are in the film, and the network holds them.
  Anything else is a loose additive. Below the gel point the whole film is loose.
  `additives`, `solids` and `evaporated` name them with their mass divided by that of the dry film, because a recipe may
  give parts instead of grams.
  `more_in` names the recipe whose lower bound is above the other's upper bound, and is `null` if neither is. Lots that both
  batches share do not narrow these bounds. The verdict and the advice are about the sol fraction alone.
- The model assumes no loops or side reactions. `PROT-SOL-01` measures what a specified solvent removes under the
  stated protocol. Inferring chemical sol requires a registered mapping that establishes exhaustive extraction,
  accounts for other extracted material and rules out damage to the network.

Every printed point, and both ends of all ranges together, is solved again by `fchem_rung_network::solve_at`, which shares
no code with the search. Its inputs are rounded to about 8 digits, because exact fractions can outgrow 128 bits. If the two
differ by more than 0.000001, or a value that was reached contradicts the verdict, the result is an internal error.

## Gel and soluble mass of one recipe

`network formed RECIPE|- --functionality SLOT=F ... --conversion LO,HI` evaluates the commanded dose of one PU
recipe. Give each reacting grade its count of groups per molecule, from 1 to 64. A positive water amount needs
`--water-network bifunctional-linker`. The interval is the fraction of the limiting groups that reacted, in (0,1].
Repeat a known value. Assays vary independently within the recipe ranges. The identity of the limiting family can
change. The dose stays fixed, even if a nominal target index set it.

- `gel` tests conversion strictly above the ideal gel point. `full_branching` gives exact bounds on the factor
  at full conversion. If it can be zero, `gel_conversion` is null. A gel conversion at or above one is unreachable.
- `sol_fraction` bounds the soluble fraction of the reacting mass, including the original water. Nonreacting
  ingredients appear in `excluded_slots`. The zero-sol comparison asks where all reactive mass belongs to the
  ideal gel.
- Without `--sol-max FRACTION`, `verdict` is `bounds_only`. A stated maximum gives an inclusive `within_limit`
  and a joint `verdict`. `all` and `none` cover the entire domain. `mixed` needs both outcomes. An enclosure
  that merely straddles the threshold can give `unresolved`. With a limit of one, every soluble fraction meets
  the limit but the strict gel test still applies.
- Add `--locate-conversion` to seek sufficient conditions in the requested range only. A conversion at or below
  `fails_through` fails the joint test for every assay. At or above `passes_from` it passes for every assay. A
  null endpoint gives no such condition. The intervening range stays open.
- This is an unadmitted `Estimated` result. Check gelation by rheometry. Use matched extraction controls to bound
  material that was already loose before the wash.
  [Derivation and controls](../../docs/implementation/NETWORK_FORMED.md).

## The grams of a batch

For a recipe with a target index, `formulate recipe` and `compare index` apply the same assay limits as a bound PU
calculation. A positive slot can supply NCO only as the single isocyanate. The water and isocyanate slots cannot
also supply an OH number, acid number or equivalent weight. If the balance would drop an assay, the command names
the slot and refuses with `FCHEM-ID-COMPOSITION-UNCLOSED`. A zero command contributes nothing to this balance.
This also applies to `compare gel`, `compare sol` and `network formed`. When an amount comes `from_index`, the balance sets the
programmed masses for `formulate weighed` and the denominator for `compare latent`. Both commands check the assays
in that case. A fixed feed without a PU calculation can still be weighed or compared for latent heat.

`formulate recipe FILE --batch-g GRAMS` adds a `batch` field to the answer. Its grams are the exact feed fractions times the batch
size, so they add up to it exactly. If the recipe has parts, `packages` gives the grams of each. Ingredients that belong to
no part stand there under `null`. The grams hold for the labelled nominal values, from which the isocyanate dose is
calculated. Nothing is rounded to what a balance can show, and no loss in the mixer or the bottle is allowed for. A recipe
in grams stands for one batch, and `recipe_total_g` says how large that one is. At any other size the grams are scaled, and
`formulate weighed` does not take a record of them for this recipe file.

## Last crystal at fixed pressure

`screen fusion FILE|- --origin computed|measured|calibrated|synthetic --source TEXT` reads the
[BD-554 request](../../docs/implementation/FUSION.md) by content. The file identifies one neutral,
connected molecule with resolved stereochemistry. Its supplied phases have a common pressure and
absolute energy and entropy references. The origin and source are the caller's declarations.
Only the phase functions enter the calculation. The molecular identity is checked separately.

`fchem.screen-fusion.v1` uses decimal strings to preserve the outer bounds on `tm_K` and
`fusion_J_mol`. Its `possible_last` rows keep those two intervals per crystal. `earlier` and
`dominated` record distinct reasons for exclusion. `liquid` and `crystals` give each reference
energy at the first grid point, including the integrated range for a linear coupling path.
An unresolved bracket, nonpositive heat bound or inconsistent phase branch refuses.
The result is Estimated. A pure equilibrium crossing cannot supply a foam lot's melting midpoint or
heat per gram without independent information. It is ineligible for `decide touch joint --screen`.

With [finite states](../../docs/implementation/CELL_FUSION.md) the payload schema is
`fchem.screen-cell-fusion.v1`. It retains `molecules_per_cell` and reports `delta_V_cm3_mol`
and `dTm_dP_K_MPa` for each possible last crystal. Each response uses the same fixed cell states
at the requested pressure. The intervals cover arithmetic and crossing uncertainty within this
model. The caller is responsible for phase completeness and normalization.

## Last melt of a mixture

`screen liquidus FILE|- --origin computed|measured|calibrated|synthetic --source TEXT [--fractions] [--solidus] [--heat-from START_K] [--batch-g GRAMS]` uses
the [mixture request](../../docs/implementation/LIQUIDUS.md). It binds a positive absolute pressure,
a liquidus target, integer limits and the phase data for every competing pure form. Different
spellings of the same molecular identity cannot supply separate components. The total counts equal
mole portions. A volume or mass fraction needs conversion before use.

`fchem.screen-liquidus.v1` reports the bounded minimum liquidus and a concrete composition attaining
its upper bound. Each row gives the allowed counts, chosen count, possible last crystals for this recipe
and the sufficient and necessary caps at the requested temperature. Preserve the total when applying
caps. The result for the target is `supported`, `excluded` or `unresolved` in the specified model.
Separate pure crystals compete with one homogeneous liquid. The default liquid is ideal. For a
binary [regular solution](../../docs/implementation/REGULAR_LIQUID.md), add
`inputs.liquid_interaction_J_mol` as two ordered numbers. The output echoes the interval as
decimal strings `lo` and `hi` and identifies the assumption in `limits`, including for explicit zero.
The coefficient multiplies x(1−x) in the molar excess Gibbs energy. An unresolved single-phase
liquid or a possible reversal of the partial fusion heat gives `FCHEM-RUNG-OUT-OF-DOMAIN`.
The calculation supplies no measurement of heat, phase fractions, lot performance or phase identity.

An ingredient may supply complete finite cell states in place of molar functions. The result then
uses `fchem.screen-cell-liquidus.v1`. Its `cells` array lists each such ingredient's SMILES and
molecule count per cell. Counts in the recipe and caps remain equal mole portions.

With `--fractions`, both schemas add [`fractions`](../../docs/implementation/PHASE_FRACTIONS.md)
for the chosen recipe at `target_K`. Its `liquid_mole_fraction` uses the whole feed as denominator.
The state is `solid`, `partial`, `liquid` or `unresolved`. The `amounts` rows follow recipe order.
Each row bounds the liquid portions and the remainder in all pure crystals of that substance.
Portions divide continuously between phases. A tie can leave more than one equilibrium amount.

With `--solidus`, both schemas add [`solidus`](../../docs/implementation/SOLIDUS.md) for that recipe.
`temperature_K` bounds the first melt and `melting_span_K` bounds the gap to its last melt.
`first_liquid` gives mole fractions **within** the first liquid in recipe order, including zeros for absent
ingredients. At this boundary any amount between zero and the maximum can coexist. The limits on that
maximum, relative to the whole feed, are `max_liquid_mole_fraction`. Each switch can occur once.
An unbracketed first melt gives `FCHEM-RUNG-OUT-OF-DOMAIN` only when that boundary was requested.

Use `--heat-from 210K` to add [`heating`](../../docs/implementation/MIXTURE_HEATING.md) to either
schema. Give a positive absolute temperature with the `K` suffix, on the common range and strictly
below the target. It can share a request with the other options. The enthalpy change counts the
supplied phase terms per mole of the original feed, with the same recipe at both temperatures.
`gain_J_mol` is pooled minus separate. The pooled value already includes `mixing_change_J_mol`.
A gain range containing zero gives `unresolved`. Omitted phase-independent terms can change each
heat total even when they cancel from the gain. No rate or article-level performance follows.

Use `--batch-g 100` to [weigh the chosen mole recipe](../../docs/implementation/WEIGH_A_MIXTURE.md)
at a positive total in grams. `batch.ingredients` lists only nonzero components, with gram bounds,
molar masses and the pinned mass conditions used by `structure inspect`. The individual ranges
share a common total. `batch.mean_molar_mass_g_mol` uses the entire feed. With `--heat-from` the
additional `batch.heating` divides the molar heat intervals by that mean. This conversion assumes
pure components, with the labels in each SMILES and normal material for every unlabelled atom.

## Second virial from a molecular graph

`screen virial SMILES --kelvin T` selects neutral unlabelled N₂ or H₂ by canonical molecule ID.
It checks the digests, identities and layout of the compiled counterpoise grids. Only plain decimal
temperatures in the inclusive 20–5000 K (nitrogen) and 8–5000 K (hydrogen) ranges are accepted.
The answer is Estimated. The range is computational and the physical domain remains unchecked.

`fchem.screen-virial.v1` reports the primary second virial, its two magnitudes in cm³/mol, the
numerical Boyle temperature in K, four controls, an angular averaging diagnostic, grid provenance
and the original fluid-screen outcome. The passport points to the primary B₂. Control disagreement
stays in the answer. The [worked examples](../../docs/implementation/PAIR_VIRIAL.md) distinguish
the native dilute integral from a separate research query of the published fluid solver.

## Melting temperatures and touch decisions

`screen melting` and `decide touch` take the FW-73 research rules out of Python. The rules and their numbers were fixed
there. The files that hold them are compiled in, and each is refused if its BLAKE3 digest changes.

**`screen melting TARGET --reference STRUCTURE=KELVIN…`** estimates the melting temperature of one straight-chain
structure from one or two shorter or longer members of its family.

- With one or two references it uses exactly those. With more, the rule picks two by structure alone and
  `references_not_used` lists the others.
- Every answer lists the study's records for its version of the rule: one reference, two around the target, or two on one
  side. A record is the score of a set that includes chains of the same family and carbon parity. Some sets pool two
  families, and their `setup` says so. `worst_past_error_K` is the largest error in the list. Even chains between two
  references have no record of their own, only a pooled one. Until 2026-12-22 the only scores shown were those for two
  references.
- `placed_like_these` is true if the set has a chain of the same family and parity whose references lay on the same side,
  with the nearer one at the same distance. It does not compare the second reference. If it is false for the whole list, a
  limitation says so.
- `missed_this_structure` tells whether the study, with its own references, missed this structure by more than 3 K. It is
  `null` where the study counted the misses without naming them.
- The records are in `docs/delivery/FW-77/past_errors.toml`. `past_errors.py` copies them from the study's score files and
  names the sets that it leaves out. It fails if a score of this rule is in neither group. Only the Bradley score of the
  alkanes with two references has been replayed since.
- There is no interval for the error of the rule. It waits for FW-77.04, which needs permission to use the measurements.
- `if_references_are_off` is the range if each reference is wrong by 0.5 K. Neither it nor a past error bounds the error of
  this estimate.
- Alkanes and odd alcohols need `--exploratory`. The rule was not chosen on them.
- It refuses a target among its own references, a pair that is too far apart or whose temperatures do not rise clearly
  with chain length, and an estimate that leaves 150 to 400 K.
- The caller supplies the reference temperatures. The program cannot check their source.

**`decide touch contact`** asks whether one foam takes up more heat than the reference foam during contact.
**`decide touch recharge`** asks whether a foam gives back more than a target share of its heat overnight.

- Heat values are interpolated between points of a table, `docs/delivery/FW-77/touch_grid.json`. The Python program
  `docs/delivery/FW-77/touch_grid.py` computed it with the slab model `docs/delivery/BD-554/slab.py` and the scenario of
  FW-73.01. **No Rust kernel melts a layer during contact**, and the first limitation of each answer says so.
- The table repeats every value of the FW-73.01 grid and adds rows at most 0.1 K apart, with one at each of the four kinks
  that do not move with the fusion heat. The coarser grid is up to 6.1 kJ/m² off between its rows. Until 2026-12-22 this
  command used it and could settle a question the wrong way. The offline chart and the FW-73 calculator now use the
  same refined table as this command.
- `difference.allowance` widens the range by the error of the table, for contact once for each foam. That error is the
  largest one found at some 4,000 points per table against the solver at half its cell size and time step. It is a
  measurement and not a bound. The error of the slab model itself is unknown and not included.
- The verdict follows plan §22.3. It is `Satisfied` or `Violated` only if the whole range of the difference is strictly on
  one side of zero, and otherwise `Indeterminate`. The arithmetic between table points is exact.
- `flipping` lists every stated error of an open question. `matters` says whether the error changes the range at all.
  `settles_at` says how small it would have to be if the center values and the other errors stay as given, or `null` if
  even an exact value settles nothing.
  `distance_to_change` says how far each input can move before the answer at the centre changes, or that the grid ends
  first.
- `--errors` is needed by both, `--supercooling` and `--supercooling-error` by `recharge`. If one is missing, the refusal
  names it and the measurement that gives it: `FCHEM-PROT-SUPERCOOL-UNMODELLED` without a supercooling, otherwise
  `FCHEM-CLM-UNSTATED-UNCERTAINTY`. Until 2026-12-23 a missing value counted as zero, and the verdict looked firm. A 0 on
  the command line still asks what would hold for an exact value.
- The reference foam is the one that the study declares, so its values count as exact without `--reference-errors`. The
  answer says so.
- Questions outside the table are refused. The recharge target is the caller's choice, because no owner threshold is set
  (OPEN-OWN-11).
- Heat taken up is not a comfort or coolness rating.

**`decide touch joint RECORD.toml`** asks whether one and the same foam meets both duties (FW-81). Two answers of the
commands above do not say that. Each may hold for another melting point within the error, and no single one for both.

- The record (`fchem.foam-duty.v1`, example in `examples/inputs/duty/`) names each lot and gives each value with its lot,
  sample, basis, status, source and error. A value for one lot is used for another only through a `[transfer.NAME]` with
  its own error. An error that is unknown, or stated as a standard deviation, is asked for and never read as zero.
- A value from `screen melting` enters only through `--screen RESULT.json` and a transfer. The saved command runs again,
  and only the new answer is used. If any part that carries meaning differs from the file, such as `admitted`, the refusal
  is `FCHEM-GYM-REPLAY-DIFFERS`. A file that names another command is refused before anything runs.
- `verdict` covers every state in the ranges: `Satisfied` if both duties hold in all of them, `Violated` if none meets
  both, otherwise `Indeterminate`. An error that two values share is counted once. The search is exact and stops after
  4,000 boxes with `Indeterminate`.
- If melting and freezing were both measured, a state in which the foam freezes above its melting point is left out. A
  record that allows no other state is refused.
- If the record also gives supercooling, the command checks it against melting minus freezing. A common offset of the
  same size on both temperatures cancels. The directly supplied freezing point drives the search. The supercooling
  cross-check does not narrow its range.
- `witnesses` shows a state for each outcome that was found, `settled_by` which better values would settle an open
  verdict if they confirm the center values. If the only error of a value is one that it shares, its confirmation fixes
  that error for every value that shares it.
- The two duties start from different states, which the record has to repeat. They are not a cycle, and a record that
  chains them is refused.
- `[alternative.NAME]` gives values in place of those of the evidence. If a record lists alternatives, one of them is
  taken to be the real foam. A recorded value that they replace then counts only if one of them repeats it, and
  `assumptions` says so.
- `[measurement.NAME]` is a planned measurement with its error. `settled_by` gives the smallest sets of planned
  measurements that tell every pair with opposite verdicts apart. `not_told_apart` lists the pairs for which this could
  not be shown. An error that two inputs of the record share is counted twice there.
- If a value is missing, the refusal lists it under `needs` with the measurement that gives it. Without supercooling or a
  freezing temperature the code is `FCHEM-PROT-SUPERCOOL-UNMODELLED`.
- `product_verdict` is always `Indeterminate`, and `--product` is refused with `FCHEM-GYM-THRESHOLD-UNSET`, because the
  owner has set no limit (OPEN-OWN-05, OPEN-OWN-11). A target in a record is only the target of that record.

## Mixed and separate phase-change materials

`meso melt-window` compares the equilibrium melting heat of two pure feeds between two temperatures in K.
For this command and `meso melt-recipes`, give every pure melting point and heating endpoint below 200 K
an explicit `K` suffix, such as `150K`. Higher temperatures take the suffix optionally. The same rule
applies to the two pure melting points in `meso touch --ideal-pair`. Its contact temperatures remain
in °C. The tool reports likely unit slips and never applies a suggested conversion automatically.
Each feed has a name, molar mass in g/mol, melting point in K and heat of fusion in J/g. Supply their source.
`--first-share LOW HIGH` is a continuous mass fraction of the combined feeds. Equal ends give one recipe.
Use integers, decimals or fractions. No property or source has a default.

In all three commands, attach `g/mol` to a positive molar mass below 1 g/mol and `J/g` to a heat of fusion
above 3000 J/g. The same energy rule applies to each `--window` minimum. At the thresholds and for ordinary
values those suffixes are optional. Confirm each field separately, without spaces. For example, `100g/mol`
and `200J/g` give the same properties as `100` and `200`. The input digest distinguishes the spellings.
The CLI refuses an explicit `kg/mol` or `J/kg` with a conversion suggestion. See the
[worked comparison](../../docs/implementation/MELT_WINDOW.md#grams-or-kilograms).

- `pooled_j_g` and `separate_j_g` describe one ideal liquid with pure crystals and two isolated pure feeds.
  Each `min` or `max` holds numerical bounds on one extreme.
- `gain_j_g` takes the difference at each recipe before finding extrema. `pooled-higher` and `separate-higher`
  are strict throughout. `both-signs` requires a witness in each direction. `equal` holds throughout.
  `pooled-or-equal` and `separate-or-equal` exclude a loss on one side with a strict gain somewhere.
  `unresolved` means rounding leaves the comparison open.
- `witnesses` give the mass fraction of the first component at the recipe ends and possible changes of slope.
  The `cold` and `hot` liquid amounts all use the full feed mass, including what remains solid. The component
  amounts describe the pool. `separate_liquid` gives the liquid share across the isolated feeds.
- A pure melting point or unresolved eutectic at an endpoint refuses with `FCHEM-RUNG-OUT-OF-DOMAIN`.
  Shift the temperature or measure the phases. No claim covers cooling, recharge, sensible heat, the shell or
  contact performance. See [the model and controls](../../docs/implementation/MELT_WINDOW.md).

`meso melt-recipes` uses the same pure properties and phase model. Give a nominal batch, step and the
maximum independent error of each weighing in grams. Repeat `--window COLD_K HOT_K MIN_J_G` for one to
eight heating requirements. The passport preserves their order. All must hold at the same nominal setting.

- `batch_steps` is exact. The inclusive `bands` cover each whole step of the first feed for which both actual
  masses stay nonnegative. The second gets the nominal remainder. No tolerance is clipped at zero.
- For `pooled` and `separate`, `covers` means every allowed weighing reaches all minima. `can-miss` means
  each setting in the band has at least one allowed weighing below a target. `unresolved` leaves a numerical tie.
- Each `example` gives one middle setting rounded down, its nominal grams, continuous `first_share` and
  per-window minima in J/g of actual combined feeds. Separate heat is a rational string. Pooled heat has
  outward rounding bounds. The worst compositions can differ by window and arrangement.
- See [limits and checks](../../docs/implementation/MELT_RECIPES.md). No model-error correction or physical grant.

## The heat that a foam of one's own takes up

`decide touch` reads a table for one assumed foam. `meso touch` calculates a layer with the values on the command line.
Skin at constant temperature touches it through a contact resistance. The back is insulated. For the three options
`--pcm-share`, `--melting` and `--fusion-heat`, the phase-change material melts evenly between the two temperatures.
Each length of contact gives the following results.

- `heat_kj_m2`, the heat taken up since the first touch;
- `if_nothing_melted_kj_m2`, the same for a foam that is alike but whose material does not melt. The difference is what
  melting adds. A foam without phase-change material has neither this field nor `melted_share`;
- `numerical_error_kj_m2`, the error of the calculation, for both heats;
- `melted_share`, which counts what was liquid before the touch;
- `heat_flow_w_m2` and `surface_c`, the heat flow and the temperature of the foam's surface, each with its error. Both are
  means over the last tenth of the time, because the calculated flow jumps each time a cell starts to melt.

`most_kj_m2` is the heat that the layer holds once all of it is as warm as the skin.

For two core materials use `--pcm-share SHARE --ideal-pair FIRST_SHARE` with `--first` and `--second` as for
`meso melt-window`. The pure melting points are in kelvin. Contact temperatures remain in °C. SHARE is the total
active mass per mass of foam, FIRST_SHARE is the first mass per active mass. Leave out `--melting`,
`--fusion-heat` and the scan options. Each endpoint must determine a unique equilibrium amount of liquid.

The [paired contact](../../docs/implementation/PAIR_TOUCH.md) returns `fchem.meso-touch-pair.v1`. It reports
`pooled` and `separate` for the same recipe and layer. Both `most_kj_m2` and the heat at each time include
sensible heat. The available fusion heat in `pair` and the fusion uptake at each time count only what melts
after contact starts. Shares weight the components by heat. A positive `gain_kj_m2` means the pool drew more
heat from the skin. The two numerical errors add for the gain. `grid_comparison` can be `pooled-higher`,
`separate-higher` or `unresolved`. These are estimates under the stated assumptions.

For a heating curve, replace all three melting options with
`--instantaneous-scan FILE|- --cycle N --scan-gain G --scan-mass-mg MG`.
Use one complete whole-coupon scan from a [cycling record](../../docs/implementation/PCM_RETENTION.md). This
[conditional calculation](../../docs/implementation/SCAN_TOUCH.md) uses the shape of that scan as an instantaneous
local response. Give the current mass, current properties and sensible heat capacity alone. The `scan` record states
the selected gain, mass basis, file digest and signal already consumed at the start. If no weighing was recorded after
cycling, the supplied mass is an assumption. A nonzero residual correction, negative excess power or unlocated heat
prevents this calculation.

Each row gives the cumulative `scan_heat_share`, the excess heat used during contact (`scan_uptake_kj_m2`) and
a separate run with the excess removed (`if_no_scan_kj_m2`). The signal does not measure a phase fraction.
The two numerical heat estimates cover the total and the comparison only. The ramp may have been taken at a very
different rate from the local heating in the foam. Compare against the heat flow of a matched sheet under contact.

Cells are halved until the numerical error is below 0.1 % of the heat. The error is twice what the last halving changed, and
at least half of what the one before changed. Where the surface melts, up to the heat of fusion of half a cell is added,
because cells that are all thicker than the melted layer miss it alike. For a layer that has warmed through it is 0.01 % of
the heat instead. In the tests the error covers the distance to three
closed formulas, to the solver of `docs/delivery/BD-554/slab.py`, and to finer cells. It says nothing about the errors of
the inputs or of the model. If the next cells would take more than about 10^8 cell updates, the answer stands with a larger
error. If even three sizes of cells take too many, it is refused as `FCHEM-WK-BUDGET`, and a shorter contact can be
answered.

A value outside a wide range is refused as `FCHEM-RUNG-OUT-OF-DOMAIN`, because it is most likely in another unit: g/cm³ or
lb/ft³ for the density, mW/(m K) for the conductivity, J/(kg K) for the heat capacity, metres, centimetres or inches for the
thickness, percent for the share, J/kg for the heat of fusion, W/(m² K), tog or clo for the resistance, kelvin or °F for a
temperature. The refusal gives the converted value for each of these units that fits. A slip that stays inside the range is
not noticed: a thickness of 0.5 cm, 0.5 inches or 0.5 m and more, a density of 5 lb/ft³ or more, a heat capacity in
cal/(g K), a share of up to 1 %, a heat of fusion in cal/g or kJ/mol, a resistance of up to 2 tog, 2 clo or 2 W/(m² K), and a
temperature in °F that is possible in °C too.

## Reading cycled composite scans

`fchem durability retention FILE|-` reads one [cycling record](../../docs/examples/pcm-retention.toml)
and returns `fchem.pcm-retention.v1`. Each entry of `cycles` has exact rational bounds in mJ,
J/g of original composite and fraction and percent of the initial melting heat. The observation
indices, history, power calibration and original input digest travel with the answer.
See [the input guide](../../docs/implementation/PCM_RETENTION.md) for units, uncertainty and the
two permitted tail methods. The result is conditional on one declared coupon and program.
The owner limit is unset (OPEN-OWN-11), so the product verdict stays indeterminate.

Use `--through-k TEMPERATURE` for the cumulative response up to one programmed temperature,
including possible heat before the first sample. Use `--between-k LOW HIGH` for only the recorded
signal between two increasing temperatures inside the ramp. Both assume linear interpolation
and an isolated, nonnegative excess after baseline subtraction. Each keeps the full result.
In `band.cycles`, `retained_in_band` divides by the reference area within that same interval.
`change_J_g_original` is the signed change against that reference, with the same original mass
and any shared gain used only once. If the area was initially zero, the ratio is null and
the change still has a value. Neither option infers specimen temperature or contact heat.

Add `--offset-k MIN MAX` after `--between-k LOW HIGH` to give the common additive thermometer
correction in K. LOW and HIGH are then on the corrected scale. Subtract one correction from both
limits at every visit. Each resulting interval must remain within the recorded ramp. The
`corrected_band` result reports heat and signed changes with offsets attaining the extremes.
It omits ratios. See the [worked comparison](../../docs/implementation/PCM_RETENTION.md#could-the-thermometer-change-which-visit-gives-more-heat).

## Reading probe-tack traces

Both verbs read recorded pull-offs of PROT-TACK-01 (`fchem_durability::tack_documents`, FW-82). They predict no tack.

**`tack trace TRACE`** gives the peak stress and the work of one pull-off, per original contact area. Each zero crossing
adds a denominator to the exact work. If the fraction gets too long, as with a noisy tail, `work` has `lo` and `hi`,
rounded outwards, in place of `value`, and `exact.work_j_m2` is `null`. If the document
states bounds of the calibration, `with_calibration` gives both values with them. Without bounds it is `null`, and a
limitation says that the error of the instrument is unknown.

The first and the last sample must not be above zero or, with bounds of the calibration, not above the lowest
`baseline_offset_n`. If one is, the refusal gives the numbers of the samples at which the trace can be cut, or says that there
is none. Only force above zero counts as work, so the noise of a probe that hangs free adds to it. If the force was back there
before the last sample, a limitation says behind which sample and how much of the work was added, from 0.1 % on. It also
gives the highest value that this part reaches with the force below zero subtracted, and the sample at which that pull has
ended. Noise cancels that way; a pull does not, and neither does a zero that drifts up. A zero that drifts down hides part of
a pull. If the highest force is less than 5 times the scatter from one sample to the next, and the trace has at least 20
samples, a limitation says that the peak may be noise. The scatter is the median bend between three neighbours, so noise that
lasts for many samples is not recognised. A film that pulls for long with less force than that is called possible noise too,
although its work can be certain.
`tack panel` gives the share at the upper end of the calibration for each trace, if its limit is one for the work, and the
second limitation for any limit.

Both verbs screen for possible unit errors and report the field with `FCHEM-PROT-EXTRACT-UNDEFINED`. They refuse a film
thicker than 1 cm, contact area over 100 cm², travel over 10 cm, peak stress over 10 MPa, speed over 0.5 m/s or a
temperature outside 150 to 800 K. They also refuse a pull of at least one tenth of peak force beyond 1,000 film
thicknesses. When calibration bounds are supplied, the entire range of area, travel, tensile peak stress and loaded
pull must fit these limits. A positive baseline offset reduces the tensile force. A unit error can still pass within
the supported range.

Tension is positive. To screen for reversed signs or baseline drift, the commands compare the largest compression
with one tenth of the contact force, using at least 1,000 Pa for contact pressure. Above that threshold, they refuse
a trace if its initial compression is at most one tenth of the largest compression and peak tension is at most half
that compression. They also refuse a trace starting at peak positive tension if compression reaches at least half
that peak. A trace relaxing from compression without crossing zero carries a limitation that no sample shows tension.

**`tack panel SCHEDULE TRACE...`** counts the named specimens that were above a limit at the named inspections.

- The schedule states the limit, the event, the inspections and every planned visit. A visit without a trace needs a
  `missing` line with the reason. `above.lo` and `above.hi` are the lowest and highest count that the bounds and the
  missing visits allow.
- Above means strictly above. A value equal to the limit is not above it.
- The event is `first` (above at one inspection or more), `terminal` (above at the horizon) or `persistent` (above at
  consecutive inspections that span the dwell). `event_means` says so in words, with what is not seen between inspections.
- An inspection after the horizon has `counts` false. It changes no count, but its trace must still fit the panel.
- `open` lists the visits that can still decide the event of a specimen. `if_clear` and `if_above` give that event if this
  visit alone were known. `next` names a visit that settles the specimen either way, or says that none does.
- The order of the traces on the command line changes neither the answer nor the provenance.
- Add `--shared-force-gain` only when a **single** gain applies to all pulls. A matching instrument label by itself
  cannot establish this. The command checks the original files for a common gain interval and source, zero offset,
  unit separation gain and fixed original area. The nominal result must be exact. The schedule needs two inspections,
  the horizon at the second, and, for a persistent event, a dwell equal to their separation. At most 16 specimens fit.
- Only this option adds `joint`. Each row of `triples` counts specimens over at either inspection, at the second, and
  at both, in that order. `by_gain` partitions the declared interval. Equality stays in the lower interval, even when
  it consists of the first gain alone. A missing visit may be on either side of the limit in every interval.
- In `joint.questions`, `if_clear` and `if_over` bound the three panel counts given the answer at that visit. Resolving a
  recorded pull restricts the gain for **all** pulls. Recovering a missing visit fixes only its own side of the limit.
  `decides` lists counts settled either way. No weight or probability is assigned to any of the possibilities.
- Traces with different probes, contact, speed, temperature, humidity, film or surface are refused, and so are traces
  without calibration bounds. A measured trace must also say where on the specimen it was taken and after which exposure.
- Before it counts, the command checks each line of the schedule, the lines against each other, and each trace against its
  visit. A refusal names the file, the line or the field and its value, and says what to write. A number with a unit is
  refused and not converted; the advice gives it in the unit of its line where that is clear, and shows an example if not.
- If the library cannot read a trace, `tack trace` and `tack panel` look for the line that is wrong and name it. The code of
  the refusal stays the one of the library. A reading at the end of another line, such as `substrate=glass sample=0.002,2`,
  is refused by the command itself: the library would take it as a part of that text and calculate without it. That holds
  for a comment too. `# sample=0.002,2` is a reading that was left out on purpose and is accepted, so a reading that lost
  its line break behind a line with nothing but `#` is not noticed.
- A refusal never repeats a `sample` line, also if a trace stands in the place of the schedule, because a trace can be
  confidential. The check of the units does name what it calculates from the readings: how far the probe moves,
  where the film still pulls, and the peak stress.
- The bounds of a calibration must have 1 between those of a factor and 0 between those of the zero. For a certificate that
  says otherwise, the refusal gives the number to correct the readings with and the bounds that are left; for a factor only
  if both bounds are above 0. The command cannot tell a percentage from a factor, so it says what the factor is.
- `fchem tack trace --help` and `fchem tack panel --help` show every line of a trace and of a schedule in `input_format`.
- A document can declare that it is a measurement. Nothing here checks that, and no line in it can admit a result.
- The counts are no probability and no service life. A file with a failure law is refused, and the refusal names
  `durability crossing`, which reads it. `durability screen` still refuses a question about years.
- `product_verdict` is always `Indeterminate`, and `--product` is refused with `FCHEM-GYM-THRESHOLD-UNSET`, because the
  owner has set no limit for tack (OPEN-OWN-11).
- A document may hold 1 MiB and a panel 16 MiB. Larger input is refused with exit 3.

## The probability that a part has failed by a given time

`durability crossing FILE` reads a failure law (plan §9.7): the inspections of a set of parts, and either the share that had
failed at each of them (`law=marginals`) or the share of every history (`law=weighted-inspections`). It gives the
probability of an event up to a time, as an exact fraction and with six decimals. Where the document leaves it open, `lo` and
`hi` are bounds, and `next` says what would narrow them.

- `event=first` is a failure at any time, `terminal` one at the time asked about, and `persistent` one that lasts for
  `dwell_s`. `event_means` says it in words.
- `rule=discrete` counts the inspections only. A failure that came and went between two of them is not seen. For `first` and
  `persistent` of parts that can recover, the answer says so. `rule=continuous` counts the time between them too. Without
  `absorbing=true` the bounds of `first` and `persistent` are then wide, because a part can fail and recover unseen.
- `absorbing=true` says that no part recovers. Shares that fall and histories that recover are refused then.
- Shares alone do not say whether the same parts had failed twice. For `first` and `terminal` the bounds are the narrowest that
  the shares allow. For `persistent` with parts that can recover they are safe, but can be wider than necessary.
- If no inspection could have shown the event, the library gives 0, or 0 to 1 for `terminal` of parts that can recover. The
  command refuses the question instead: with `rule=discrete` no part was inspected up to then, or the inspections span less
  than `dwell_s`. A `dwell_s` longer than the time asked about is refused with both rules.
- The shares are taken as they are. The answer holds for the named parts, exposure and times. It has no sampling error, and it
  is no service life. The claim class is `NoClaim`.
- A document that does not fit together is refused as `FCHEM-DUR-PATH-LAW-UNDECLARED`, with the line that is wrong and how to
  type it. The refusals cover percentages, times out of order, a question after the end of the exposure, and histories
  whose shares do not add up to 1. At most 256 inspections and 1,024 histories fit. Numbers with too many digits are
  refused as `FCHEM-NUM-OVERFLOW`.
- Not noticed: times in another unit than seconds, if all of them are, and a percentage of 1 or less.

`fchem_durability::crossing` calculates the bounds. Its tests compare them with random populations whose true share is
counted directly.

## Running a journey

`journey run ID` runs one maintained journey of `data/journeys/INDEX.toml` (plan §37.3) through `fchem-vv`, the runner that
`cargo xtask journey run` uses. For inputs that `xtask` accepts the request is the same: phase M0, two attempts per stage,
the claims registry, the sealed packs, the rights records, the registered invalidation events and the last clean receipt.

- It writes nothing. `--out-receipt` saves the result. Only `xtask` writes to `ledger/`, checks the journey schema, and
  checks the claims registry and its journey bindings. This verb runs on a registry that `xtask` would refuse.
- `payload.receipt` is the runner's `fchem.journey-receipt.v1` and `payload.log` its log lines, both unchanged. The receipt
  can name admission receipts. They were issued to the test harness for its own checks, and this binary admits nothing.
- The receipt's `git_rev` is the revision of the build. The log lines take theirs from `FCHEM_GIT_REV` when the program
  runs, so they say `unrecorded` if that is not set.
- `payload.rights_as_of` is the UTC date of the run. The rights records are judged at that date.
- `payload.stages` gives each evaluated stage its own passport. Its `declared` is the colour that the stage recorded, so an
  exact recipe calculation can declare `Verified` there. The result around it stays `NoClaim` and is not admitted.
- A stage passport's `provenance` is the runner's evaluation context. It covers the inputs of the stage and the contract of
  the crate that owns the stage. The runner reads that contract from the checkout in which the program was built. If that
  checkout is gone, it records the contract as `unrecorded`, and the ratchet cannot see that a contract changed.
- `green` means that every stage ended in a way the journey allows at this phase. A stage whose crate is not built yet is
  `Absent`, which is neither green nor red.
- A red journey is a refusal (exit 2) with the whole record as its payload. The code is that of the red stage which
  refused. If no red stage refused, it is `FCHEM-GYM-JOURNEY-RED`.
- A journey with profiles needs `--profile`. The `known-answer` profile of `J-A-01` uses synthetic cards, so its numbers
  describe no real foam.
- `fchem-vv` keeps its public API behind the `gauntlet` feature, which no release build may enable. This staged binary
  enables it. FW-51.02 has to settle that before the crate moves to the root workspace.

## Scoring a sealed forecast

`score FORECAST.json OBSERVATIONS.toml SEAL.toml` scores one forecast of a seal (`fchem.fw78-forecast-seal.v1`, FW-78.02)
against observations that arrived after the seal. The interval score is `fchem-vv`'s. The weighted interval score of plan
§10.2 is built from it.

- It scores every forecast of the entry: the one named and its companions, which must lie beside it. An entry needs both
  `NULL-0` and `NULL-1` (`FCHEM-GYM-NULL-MISSING`). It reads all sealed files of the lead, because the root digest does not
  cover which entry and arm a row names. A changed, exchanged or missing file is an error, and so is a control character
  in a text of the seal, which could make two rows look like one.
- Each forecast gets the score under the rule it registered. Those rules can differ: the FW-78 models register an interval
  score at level 0.90 and their `NULL-0` a weighted interval score. **The two have different scales and must not be
  compared.** `interval_90` therefore gives the interval score at level 0.90 for each forecast that contains this level, and
  `null` for the others. No forecast registered that comparison, so it describes the observations and tests nothing.
- Observations with the same `group` are averaged first, then the groups. Their order in the file means nothing.
  Each observation needs a unique `id`. Keep group and observation names consistent. If two names in either field
  differ only by a space versus a no-break space, `score` refuses the file before averaging. It never merges groups.
- It refuses a file whose digest is not in the seal, a seal whose rows do not give its root digest, a forecast marked
  post-access or excluded, a forecast whose `threat` does not say that it was made without the data, and observations dated
  at or before the seal (`FCHEM-GYM-PRESEAL-INGEST`).
  Access is per lead at the seal time. All rows of a lead must agree, including other entries. Each row
  must give a boolean `excluded_from_sealed_scoring` that is true exactly for `post-access`.
- It refuses another entry, method or unit, and a target other than the next observation of an endpoint, such as a fitted
  parameter (`FCHEM-GYM-SCORING-TARGET`).
- It refuses a rule that is not proper for the prediction, such as CRPS on a few quantiles, and quantiles that cross
  (`FCHEM-GYM-SCORE-REPRESENTATION`). It does not apply the `repair` that a forecast registers for crossing quantiles.
- Every score is labelled `Estimated, sealed-scored (unwitnessed)`. The dates in the two files are taken at their word. The
  root digest does not cover `sealed_at`, `witness_status` or `excluded_from_sealed_scoring`.
- **A consistent seal is not proof of its age.** Anyone can seal other forecasts. Compare `seal.root_blake3` in the result
  with the root that was published before the data arrived. The program cannot do that.
- **Only the arrival of the data is later than the seal.** The files do not say when anything was measured or whether it was
  public. `exposure` repeats what the forecast says about that. `horizon` is printed and not checked, and neither are the
  registered conditions for leaving out observations (`missingness`).
- The files under `examples/inputs/score/` are synthetic. They describe no real material, and `observations.toml` there
  shows the format of an observations file.

## The Claim Passport

Every result carries `passport`, a `fchem.passport.v1` record (plan §29.4). It is `null` for a refusal, which returns no
value, and for a verb's help. `--help` or `-h` as the last argument gives that help, also after `--`. Only `--schema` and
`--help-json` go before it. A table prints a short form.

The help of a verb explains every option that its usage line and its example name: `arguments` holds what the help of the
wrapped command leaves out. As a table it shows all options and the layout of an input file.

- `authority.admitted` is always `null`. Its type has no values in this crate, so code that prints anything else does not
  compile. `grants` is empty, `policy` and `guarantee` are `null`, and `selection` says that no guarantee covers the
  choice of question.
- `authority.declared` is `Estimated` for a model output and `null` for exact bookkeeping, which claims nothing about a
  material.
- `value` points to the answer if the verb has one. If the record holds several values it is `null`, and the passport
  covers them all.
- `domain` is `inside` if the program refuses outside a range recorded in this repository, `inside-declared` if the caller
  declared the range, `not-checked` if the method assumes conditions that the program cannot test, `exploratory` if the
  caller asked for an answer outside the rule, and `not-applicable` for bookkeeping. `meso thermal conductivity` takes no
  range and `migrate ledger` books transfers that the caller declared, so both say `not-checked`.
- `provenance` identifies the inputs. It equals `inputs_blake3` except that options which the verb treats as a set count in
  sorted order. So two orders of the same `--reference` options share a provenance and differ in `inputs_blake3`.
  For the `pack` verbs and `journey run` it also covers every file they read under `--root`. For `journey run` it also
  covers the date, the host class and the crate contracts, because they can change the result.
- `blockers` starts with `NoAdmissionPath{annex:fchem}`. `promote` has at most three steps, each a lab protocol or an
  owner question that the plan defines. The plan gives no number of tests for the protocols, so `cost` is `null` there.
  A model output with no known step says `NoKnownIdentifyingAction`.

Each verb's entries are constants in `src/passport.rs`. They describe the method, not the quality of one answer.

## For programs

- `fchem --schema VERB` prints the JSON Schema of that verb's results. It joins the envelope schema with
  `schemas/<verb>.schema.json`, which gives the payload's fields and the refusal codes. `fchem --schema` still prints the
  envelope schema alone. The codes are those of all the code that the verb calls, so some may never occur.
- A field that a schema lists under `required` is in every answer of that kind. A verb may add fields without notice, so
  a program should ignore the ones it does not know.
- In the records of `formula`, `formulate`, `network`, `meso`, `migrate` and `journey run` that holds only for the top
  level. A field further inside can be missing or `null`, depending on the question.
- `fchem robot-docs` prints `ROBOT_DOCS.md`: usage, limits, fields, refusal codes and a worked example for every verb.
  `fchem robot-docs VERB` prints one section. `src/robot.rs` generates the page.
- The schemas were drafted from 451 recorded results: every example, and the records that the kernels' own tests print.
  Then the `null`s, the shorter forms and the refusal codes were compared with the source by hand. The published
  validator checks each result of `annex:fchem` against them. A code or a form that both steps missed would be reported
  as invalid. In those six groups a field that was `null` in every recorded answer may hold any type.
- Six verbs return very deep records: `network`, `meso foam-thermal`, `meso foam-recharge`, `migrate ledger`,
  `migrate film` and `migrate recipe-history`. Their schemas stop at a depth that keeps them readable, and give only the
  type of what lies deeper.
- An object keyed by names from your files, such as slots or species, has `additionalProperties` instead of a field list.

## Inputs

`inputs_blake3` covers the verb, its arguments, and the contents of the files it names. The same file gives the same
digest from another path or through `-`. `explain` counts a saved result by its contents too. `pack` verbs read the
corpus under `--root` instead, so their digest covers only the arguments. Their payload carries the seals.

A file must be a regular file of at most 16 MiB. A larger one is refused with `FCHEM-WK-BUDGET` and exit 3. Each input is
read once, before the calculation starts (FW-81.01). The
digests and the calculation use those bytes. So a file that changes during a run gives the answer to one version, with
the digest of that version.

- `--args FILE` is an option beyond the v1 contract. The words of the file take its place before anything else reads the
  command line. So `replay_handle.argv` holds them and not the option, and `inputs_blake3` is that of the typed command. The
  file is not an input of its own. White space separates words, and quotes keep it. There are no escapes and no variables.
  `#` at the start of a word begins a comment. A file cannot name another one. All `--args` expansions share a separate
  48 MiB raw-byte limit, counting every expansion including repeated names, and exceeding it is refused with
  `FCHEM-WK-BUDGET` and exit 3. After `--` the option is a word like any other.
  A `?` without quotes is an open place: the file is refused as a usage error that names each line with one. A file that holds a
  refusal of `fchem` instead of a command is refused with the words of that refusal.
- `fchem draft VERB RECIPE [--batch-g GRAMS]` prints such a file for a recipe, beyond the v1 contract. VERB is `migrate recipe`, `migrate
  recipe-history`, `meso foam` or `meso foam-coupled-recharge`. For a parts (`pphp`) recipe, `--batch-g GRAMS` is required
  after `VERB` (canonically after `RECIPE`, e.g. `fchem draft meso foam crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml --batch-g 900`).
  A draft is text like the output of `robot-docs`: it has no envelope, makes no claim and cannot be saved with
  `--out-receipt`. A refusal has the envelope. The recipe is read and bound as the command does it, so most recipes that the
  command cannot take are refused here already. Numbers that the recipe does not give are `?`. The rest that the draft chooses, such as
  298.15 K, 32 layers, a film that does not swell or a foam without CO₂, is in the text with the source `assumed` or a comment.
- `formula parse`, `formula reaction` and `formula balance` refuse an ion with two likely readings, and say how to write
  each: `FCHEM-ID-FORMULA-SYNTAX`, exit 2. The library takes the sign first, so it reads `Ca2+` as two atoms with charge +1
  and `SO42-` with 42 oxygen atoms. The CLI also flags `FeCl2+` and `Cl6Pt2-`. It accepts common spellings such as
  `NO3-`, `I3-`, `H3+` and `C10H22+`. This notation check cannot establish which ions exist. A formula in a ledger
  file goes to the library unchanged.
- A number on the command line that cannot be read is a usage error, exit 1, and the answer names the word. Units, percent
  signs and commas are not read. An exponent is read exactly: `1e-15` is the same number as `1/1000000000000000`. Input
  files, words with a name or a second number such as `mpcm=215,245`, counts such as `--cells`, `decide touch` and
  `meso touch` take no exponent for an exact number. In a weighing record the answer names the value and its field, with
  exit 2.
- A weighing record that names another recipe is refused with both identities. The answer does not offer the identity of
  the recipe file at hand, because the batch was not weighed by it.
- Some commands and the readers of packs and journeys open paths themselves. They get a private copy in the folder for
  temporary files, which only the user can open. It holds the inputs that the verb declares and nothing else, and it goes
  when the run ends. If the program is killed, the copy stays there as `fchem-*`.
- Under `--root`, only a named folder or file that is not there at all counts as absent. A file that cannot be read, a
  symbolic link inside a named folder and a folder deeper than 16 levels are refused. A baseline in the journey ledger
  that cannot be read stops only the journey it belongs to.
- `score` also reads the other sealed files of the lead. They are not in `inputs_blake3`, but the seal is. Each of them is
  read once and refused if it does not have the digest that the seal gives.
- The journey runner opens the contracts of the crates itself, in the checkout where the program was built. Its receipt
  has a digest for each stage. `journey run` refuses if that digest does not follow from the contracts that it read before,
  or if the date changed since.
- `replay` runs a command that reads its own inputs, in the same way.

## Limits

Each run enters `fchem-runtime` with the RULE 1.1 envelope. The time for reading the inputs counts towards the limit. The
wrapped commands do not poll for cancellation. A command that returns after `--budget-wall-s` is refused with `FCHEM-WK-BUDGET`. One that is still running a second after the limit
is stopped: the program prints the same refusal and exits with code 3. Its `inputs_blake3` then covers the arguments and not
the files. The default is 60 s for `structure inspect` and `polymer inspect` and 3600 s for the others. The memory
limit is recorded and is not enforced.

`--seed` is recorded. No staged verb draws random numbers. `--json` is short for `--format json`.

## Recipes inside limits

`formulate limits` asks whether any mixture of the listed ingredients meets every limit in a file (fc-bd-001-s5qlc).

- A limit bounds a share of the mass, an average per gram, or the ratio of two such averages. The numbers in the file count
  as exact.
- A share is a fraction of the whole mass. One above 1 or below 0 is refused, because `25` for 25% would limit nothing.
- Before anything is printed, `fchem-admit` checks each recipe against all the limits, and the certificate of each conflict.
- The ends of a range are the solver's optima, each with a checked recipe. That no allowed recipe goes further is not checked
  a second time.
- `conflicts` lists limits that no recipe meets together. `restored_bound` is the nearest bound with which that one limit
  fits all the others. `enough` is false if the others conflict even without it, and `secondary_conflict` then names them.
- The arithmetic is exact in 128 bits. Five ingredients with four-digit numbers can already need more. Then the search runs in
  floating point, and `fchem-admit` checks its recipes and bounds in exact arithmetic with short numbers. The certificate has
  the kind `rounded_bounds`, no recipe goes beyond a range, and a checked recipe comes within a hundred-thousandth of the
  largest number in the sum. If that does not work out, the answer is `FCHEM-NUM-OVERFLOW`.

## Showing the sealed measurements

`catalog query` prints the values in the sealed packs of `data/chemdb` (FW-76.09). It never reads `data/inferred`,
because computed values are not measurements.

- Before it prints a value it checks the seal, reads the source table with `fchem-packs`, and compares what that compiles
  to with the sealed pack. The command has no way to specify an audience or use, so the rights record must allow
  `Publish` with scope `AnyUse`. If one pack fails, the answer has no values at all.
- A record it cannot show in full is refused: a validity range, a relative spread, an interpolated value, or a value from
  more than one observation. The four packs have none of these.
- `value`, `plus_minus` and `confidence` are printed to 12 significant digits. The packs hold converted numbers, such as
  86.4% as 0.8640000000000001. A missing `plus_minus` is `null`.
- `unit` is the sealed SI unit in its usual form, such as `W/(m K)`. Unit 1 also covers shares, which are fractions.
- When the result includes a value derived under one of the reviewed FW-50 models, each row carries `model`. Each
  property group lists the distinct `models` and counts the derived values in `model_values`. For instance, the
  enthalpy ratio describes the five foam samples but leaves the pure PCM reference unmarked. A null or absent
  label only means that none of the reviewed rules identified the row. The rules bind to the sealed pack digests.
- `claim_class` is `NoClaim`. The numbers come from the articles, and `fchem` vouches only for having copied them.

## Reading one structure

`structure inspect` describes one SMILES (FW-76.10). `fchem-molgraph` reads it, names it and counts the groups.
`fchem-elements` gives the molar mass.

- `molar_mass` is a range, because standard atomic weights are ranges. Both ends are rounded outwards to four decimals. An
  isotope label takes the mass of that nuclide. For an ion it is the mass of the neutral atoms, and a limitation says so.
- Seven groups have a fixed pattern, printed beside the count: isocyanate, hydroxyl, amine, thiol, water, carboxylic acid
  and acid on sulfur or phosphorus. Silanols, oximes, amidines, amino groups beside a C=N in a ring of five such as in
  2-aminothiazole, anhydrides and ionised groups are not counted. The N-H of pyrrole, carbazole and the azoles is no
  amine. `--count` counts any other pattern. In it, small letters match benzene and pyridine rings and not thiophene, furan
  or the azoles.
- `recipe_field` and `recipe_value` are the key and the number of the pure compound for a recipe file, with the masses of
  `PU-CONV-1`: `nco_pct`, `oh_number`, `acid_number` or `eq_weight`. A commercial lot has its own certificate.
- An OH number from hydroxyl alone would leave out amines and thiols and dose too little isocyanate. A compound with two
  kinds gets one `eq_weight` for all of them, as a recipe file has it for diethanolamine, and no OH number. Beside an
  `eq_weight` there is no `acid_number`, because a recipe file refuses the pair. Beside an acid group on sulfur or
  phosphorus there is none either, because KOH titrates both. A hydrate gets no number for the groups that react with
  isocyanate, because its water does too.
- Each water match contributes two equivalents under PU-CONV-1. The displayed water equivalent mass divides
  the mass of the entire structure by twice its water count. A wet isocyanate has no recipe NCO percentage.
  If an input contains isocyanate together with hydroxyl, amine, thiol or carboxylic acid groups, the command
  reports the counts and withholds all recipe fields. A pattern match alone cannot predict conversion.
- An `eq_weight` counts each nitrogen that has hydrogen once. That is right for isocyanate and not for an epoxy resin.
- `count` is the number of different sets of atoms that match. A pattern is refused beforehand (`FCHEM-WK-BUDGET`) if it
  has more than 1000 characters or if its search may visit more than 200000 partial matches.
- `claim_class` is `NoClaim`. The result describes the drawing, not a substance.

## Reading repeat units and end groups

`polymer inspect bigsmiles TEXT` and `polymer inspect psmiles TEXT` take a single quoted argument up to 256 KiB. Both use
the `fchem-polymer` subset (§13.4) and produce `fchem.polymer-graph.v1`. The first takes one stochastic object with both
terminal descriptors. The second reads a repeat unit whose first `*` is typed `[<]` and second `*` is typed `[>]`.
The notation is explicit because the same sites can carry different bonding rules.

- `terminals` gives the two positional BigSMILES terminals. An empty terminal `[]` has no outside bond. PSMILES has
  no terminals and the field is null.
- `fragments` lists the repeat units in input order and then each distinct end group, including explicit outer
  fragments. A missing end group stays unspecified. Repetitions do not specify proportions.
- `graph` is the perceived SMILES with the typed descriptors put back in the writer's traversal order. Plain hydrogen
  can become implicit. Each dot separates components, including counterions. In each graph, count the atoms and
  descriptors from 1. A site at `position` is bonded to `atom` by a single bond. For example, in `[<]CCO[>]`, site 5
  is bonded to oxygen 4. Its `partner` is `[<]`. A `[$]` site accepts `[$]`.
- `typed_key` is the full BLAKE3 key returned by the repeat unit or end group. It includes the site types. Equal keys
  assert nothing about a whole polymer, including its sequence, architecture, mass distribution or properties. The
  header and the original command preserve the supplied notation for replay.

These records never fill in a chain or supply values to a formulation. The independent `polymer mwd` command reads a
GPC trace. A SMILES error inside a unit keeps its graph code. Missing partners, indexed descriptors and unsupported
site counts or bonds give `FCHEM-IO-BIGSMILES-DESC`. The identity limit of 200 heavy atoms applies per graph.

## Calibrated GPC traces

`polymer mwd FILE|- [--below-g-mol MASS] [--against FILE|-]` and `polymer solution` read up to 256 KiB of text
per trace. Use standard input once. The first line is the amount basis (`number` or `weight`), optionally followed by
one slice unit. The second line names the calibration standard. Each subsequent nonblank line gives a mass and a
relative amount separated by whitespace. Use unsigned decimals with up to 12 fractional digits. At least one
amount must be positive. Masses increase strictly, including at zero-amount slices.

A missing unit means `g/mol`. With `kDa` or `kg/mol`, multiply each molar mass by 1000 exactly once on import.
The minimum of 10 g/mol applies after conversion. Amounts, `--below-g-mol` and `--segment-g-mol` never scale with
the header. The input digest still covers the original bytes. A unit cannot be inferred from the distribution.

`polymer mwd` reports exact ratios conditional on these slices, with `claim_class` set to `NoClaim`.
A strict cutoff excludes the slice on the boundary. `--against` requires the same named calibration and compares
the two cumulative number and mass shares at every distinct positive-amount slice mass. It reports the earliest
cutoff attaining the largest lead in each direction. Each input has its own basis and unit. Invalid traces or a
calibration mismatch return `FCHEM-IO-MWD-INVALID`. An arithmetic overflow returns `FCHEM-NUM-OVERFLOW`.
Either failure leaves the entire payload null.

## When chain lengths can redistribute

`polymer solution` reads the same calibrated GPC file as `polymer mwd`. Each positive slice defines a
separate species. The assumption of equal specific volume turns the mass shares into volume shares within
the polymer. `--segment-g-mol` gives the polymer mass in grams per mole of reference sites. Express the
solvent molecule's volume and the interaction in those same sites. Use the actual volume fraction of all
polymer for `--polymer-volume`. State the conditions and origin in `--source`.

- By default `verdict` covers all trial compositions and the entire closed `--chi` range, for this model alone.
  `splits` requires a negative tangent-plane distance. `trial.solvent_volume` and the `chains[].trial_volume`
  sum to one. For `stable`, `trial` is null and there are no trial volumes.
- `fixed_shape` answers the restricted question in which both phases keep the feed's chain proportions.
  If the binary comparison alone runs out of precision or boxes, it reads `undecided`.
- `spinodal_chi` is the local threshold. `fixed_shape_spinodal_chi` gives the threshold under the restriction.
  `mode_share` sums to one and describes a fluctuation. The trial can be far from that direction.
- `--locate-limit WIDTH` requires a positive absolute χ width and two distinct interaction endpoints.
  A `bracketed` answer includes a global proof through `stable_through_chi` and a full negative trial
  at `splits_from_chi`. The difference cannot exceed `requested_width`. The original interval stays
  in `feed.chi`. The search shares its box budget across the entire interval and permits 32 bisections
  and 40 full trial checks. Missing either side or an unresolved probe gives `FCHEM-CLM-BOUND-UNPROVEN`.
  The trial cannot identify coexisting phases or a cloud temperature.
- `--phases` takes no value and needs a point χ without `--locate-limit`. The stable payload is unchanged.
  A resolved split returns `fchem.polymer-solution-phases.v1`, retaining the ordinary witness. The rich
  phase occupies `phases.rich_share` of the total volume. See [where the chains go](../../docs/implementation/CHAIN_FRACTIONATION.md)
  for the concentrations, shares, energy decrease and global common tangent check.
- At most 1024 positive slices and 8192 boxes, with at most 131072 slice and box pairs. The stability
  and equilibrium checks share that budget. An inconclusive check or a range with both stable and
  split feeds in the ordinary stability test gives `FCHEM-CLM-BOUND-UNPROVEN`. No calibration, network
  elasticity or transport is inferred. See [the derivation](../../docs/implementation/POLYMER_SOLUTION.md).

## Checking mass gain after a humidity step

`polymer uptake FILE|- [--fit]` accepts one `water-vapour-step v1` record. Supply 4–64 corrected film
masses in mg at increasing times in seconds, starting at zero. Trailing blank lines are allowed and count
toward the 64 KiB file limit and the input fingerprint. Interior blank lines are errors. Use kelvin for
`temperature_k` and append `K` below 200 K. For 25 °C enter `298.15`. No automatic conversion is made.
A positive observation time must begin
a late window with at least two intervals. Every late pair must meet the rate criterion for its entire
mass uncertainty range. The default answer reports all readings and the test, including a failed test.
It does not assume equilibrium at the last reading.

`--fit` additionally requires that test to pass, a stated constant Fick model and a separate equilibrium
mass range with its source. If the fit fails on a valid record, the refusal retains the mass history and
`fit` stays null. Success gives outer bounds for an apparent polymer-frame mutual diffusivity in m²/s and
two feasible witnesses in inverse seconds and kg. The [format and derivation](../../docs/implementation/FILM_UPTAKE.md)
specify the geometry, supported protocol and error model. Never use this record as a measured material card.

## Replaying a saved answer

`replay` reads a file that `--out-receipt` wrote, or one line of printed JSON. It runs the command line in it again and
compares the two answers field by field (FW-76.11).

- Every field of the result is compared but those of the run: `budget_used`, `fchem_version`, `git_rev` and
  `replay_handle`. If the others are equal, `same` is true and the exit code is 0. A saved refusal that comes out again is
  the same answer. A file that was edited to say `admitted` or to hold a grant differs.
- `ts`, `elapsed_ms` and `git_rev` of a log line inside a payload are not compared. A log line has these three with `crate`
  and `stage`. Numbers are compared as printed: `1.50` and `1.5` differ. The order of fields does not count.
- If something differs, the refusal `FCHEM-GYM-REPLAY-DIFFERS` gives the number of differences and lists the first 20.
- A passport's `authority`, `grants`, `guarantee`, `policy` and `value` are part of the answer. Changing any of them,
  even just the unit on a value, or removing the passport makes replay differ.
- `description_changed` names changes to `five_explicits` or the remaining fields of `passport`, including wording and
  pack provenance. If only these changed, `same` is true.
- An answer is not compared if its inputs changed (`inputs_blake3`), a file is missing, it read standard input, a
  time limit ended it, the wall-limit watch could not start, or it records a journey. The refusal is
  `FCHEM-GYM-REPLAY-INCOMPLETE`. A watch startup failure leaves no record of the input bytes.
- Paths in the command line are used as they stand, so run `replay` in the directory where the answer was made.
- Replay ignores the saved `--out-receipt`. For `formulate weighed`, it recomputes the selected point or counted sample
  without repeating `--save-point` or `--save-sample`. The original destination stays in the input digest and displayed
  command. Replay compares the answer and does not check the saved selection file. Use `--replay-point` or
  `--replay-sample` to read that file.
- `claim_class` of the envelope is `NoClaim`: an equal answer shows that this build gives it too, not that it is right. The
  class of the replayed answer is `payload.claim_class`.

This needs no run ledger. Replay capsules (plan section 29.7) do, and stay with BD-110.

## Codes that are not in the catalogue yet

These print with `"proposed": true`:

| Code | When |
|---|---|
| `FCHEM-DATA-PACK-RULE` | a pack check failed on a rule that has no catalogued code |
| `FCHEM-GYM-JOURNEY-RED` | a journey is red and no red stage gives a refusal of its own |
| `FCHEM-GYM-REPLAY-DIFFERS` | the command of a saved answer now gives another answer |
| `FCHEM-IO-SCHEMA-INVALID` | the command line or an input file is malformed or cannot be read (exit 1) |
| `FCHEM-SUB-INTERNAL` | a wrapped command crashed or printed a malformed record |

## Determinism class

| Output | Class and basis |
|---|---|
| Envelope other than `budget_used` and `payload` | C0 for the same binary, arguments and files: fixed key order, no clock |
| Payload | the class of the wrapped command, stated in its own crate's contract. The `migrate` records also carry the time they were written (`ts`, `elapsed_ms`). A journey records times, its process (`ts`, `elapsed_ms`, `wall_ms`, `charged_ms`, `run`), what each attempt took (`resources`: the elapsed wall and CPU charges, and `interval`, `cpu_ticks`, `overrun_ticks` and `rss_peak_diag` of each attempt) and two digests over all that: `stage_record`, and `inputs.receipt` in the last log line. |

## Verification

- `tests/staged_cli.rs` starts the built binary. It runs every documented example twice and as a table, validates every
  envelope with the published validator, replays the first session in `tests/first_session.jsonl`, and plants the
  defects listed in FW-51.09.
- `tests/parity.rs` compares payloads with the records of the commands' own functions, including 1,000 seeded formulas.
- `tests/score.rs` checks `score` against values computed by hand, the weighted interval score against the mean quantile
  loss, that the true quantile of a skewed and of a discrete law scores best, 26 planted defects, and that no row of a seal
  can hide another.
- `tests/golden.rs` compares each verb's documented example, and its refusal of an unknown option, with the text in
  `tests/golden/`. Those answers were recorded before FW-76.01 moved the commands from example files into libraries.
  Four were recorded again, after corrections that changed them: both `decide touch` verbs, `screen melting` and
  `meso phase-stability`, which used to print a trial composition as if it were a phase. Those of newer verbs, such
  as `score` and `meso coupled-recharge`, were recorded from their first tested builds. The move changed one answer that
  no golden file covers: `meso phase-stability` now refuses a stray word before its first option, which it used to ignore.
  `journey run` is left out because its receipt holds times. A number changed in its last digit, a renamed refusal code
  and a digest of another answer must each fail and name the verb.
- `tests/foam.rs` works out mass, core share and heat of the `meso foam` example from the recipe's amounts and ranges, and
  compares its record with the one inside `meso foam-thermal`.
- `tests/migrate_recipe.rs` compares `migrate recipe` with the closed forms for a three-armed network and for a film that
  is sealed on one side, with and without broken bonds.
- `tests/recipe_history.rs` compares `migrate recipe-history` with the series solution for a film under a foil that fills up
  and then under a cloth that does not, and with the equal shares after a long time, before and after half of the foil is
  replaced.
- `tests/batch.rs` compares the grams of `formulate recipe --batch-g` with amounts worked out from the numbers in both example
  recipes and the molar masses of the plan. `formulate weighed` has to accept a batch with these grams, and to refuse to match
  one with 1 g moved from one polyol to the other.
- `tests/gel_range.rs` compares `network gel-range` with a search through a grid of mixtures, and the README's command,
  figures and extra line with the answers.
- `tests/coupled_recharge.rs` compares both forms of `meso coupled-recharge` with an integration of its own, and the README's
  command and figures with the answer.
- `tests/foam_coupled_recharge.rs` works out the masses of the `meso foam-coupled-recharge` example from the recipe and its
  night with an integration of its own. The answer also has to be that of `meso foam` and `meso coupled-recharge` run one
  after the other.
- `tests/routes.rs` checks that every imported crate has a row in `routes.toml`, and that no annex example file is
  compiled into the command.
- `tests/compare.rs` checks `compare sol` on random pairs against the same Python file, which solves the textbook
  recursion and samples the ranges. That can refute a bound but not prove one.
- `tests/compare.rs` checks `compare` against hand arithmetic and against `docs/delivery/FW-51/compare_oracle.py`, a
  brute-force search that shares no code with fchem. 2,000 seeded recipe pairs go through both. The same pairs must give
  the reverse answer when swapped, a narrower answer when a lot is shared or a range shrinks, and `equal` for a recipe
  against itself. A further 120 pairs cover index and gel with acids and exact or ranged equivalent weights, plus
  two kinds of capsule. Another 72 pairs have the digits of real data sheets, and many of them need rounding. The search
  calculates with whole fractions of any length and allows such an answer one part in 10^9, outwards only. Another 200
  mixtures test when no gel point can be reported. The search rejects separate
  lots counted as one, duplicate readings and witnesses outside the declared ranges, even if their ratio is correct.
- `tests/screen.rs` and `tests/decide.rs` compare both verbs with the original Python programs, on 59 structures and
  227 questions, and plant the defects listed in FW-77.
- `src/sources/tests.rs` changes and removes the files of each verb after they were read. The answer must stay the same.
  Each file must also change the answer if it changes before. `tests/input_binding.rs` does this with a whole run, and
  lists the few places outside `src/sources.rs` that open anything.
- `tests/passport.rs` checks the passport of every documented example, and that `provenance` follows the inputs and
  not the output. The published validator must reject a passport that shows admission, calls a model output
  `Verified` or names a step that the plan does not define.
- `tests/journey.rs` repeats all four M0 runs and compares them with the transcripts that `xtask` recorded. It checks
  that a run changes no file, that each stage passport follows the stage's own record, that a journey edited to go red is
  refused with the right code, and that a baseline of another run is refused. The published validator checks the stage
  passports, and must reject one that shows admission or belongs to a stage that did not run.
- `tests/robot_docs.rs` runs every example again, compares `ROBOT_DOCS.md` with a new page and checks each result against
  its verb's schema. It does the same for five answers that no example shows. It plants a missing section, an old
  example, a renamed field, a field of the wrong type and a refusal code of another verb. `tests/compare.rs` checks the
  schemas on 6,000 comparisons.

The first two show that the wrapper passes inputs and records through faithfully. They say nothing about whether a model
describes a real material.
