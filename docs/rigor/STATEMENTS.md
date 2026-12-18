# What the calculation establishes

Each statement describes a successful calculation under specified inputs. A refusal, including overflow, leaves the mathematical question undecided. The presence of a statement does not grant an operation or activate a row in the [claim registry](../../fchem-claims.json).

## Numerical conventions

- [CIAAW Standard Atomic Weights 2024](../../crates/fchem-elements/data/ciaaw-2024.tsv) has BLAKE3 `b5852eded9755af6466f137101421d1526134eada14a194f8402db9f45a39100`.
- The CODATA 2022 molar mass constant Mᵤ lies in the assumed interval (1.00000000105 ± 5 × 0.00000000031) g/mol. The factor is a coverage convention.
- [AME2020 atomic mass evaluation (mass_1.mas20)](../../crates/fchem-elements/data/nuclide-masses-ame2020.tsv) has BLAKE3 `b00c950507d3eeeb45923a787e6f4ea03c8d113130368f783628165bef128d28`. The nuclide intervals use k = 6.

## What admission checks

K-VER checks the active policy and a model-free, absolute definitional claim. It recomputes the definition from its inputs and requires an exact or enclosure certificate with both binary64 endpoints identical bit for bit. A rational value must be inside the exact interval. A floating value and the reported quantity must be finite and inside the binary64 interval. The verifier checks bound provenance before issuing a receipt. This gives no empirical validation.

**OPEN owner decision fc-bd-001-nedcq** covers the molar-mass enclosure and joint weighing verdict. No new rows until ruled.

## Standard atomic weight

Registry row sr0-ciaaw-pack · `standard-atomic-weight-interval`

A conventional single weight can lose part of the interval carried by the table.

An element e with a weight and a provenance row in the pinned CIAAW pack. Application to matter assumes the pack’s NormalTerrestrial predicate.

For every such e, lookup preserves the two printed endpoints of [a,b]. For v(u) it returns [v − u, v + u] with u scaled to the last printed digits.

Dimensionless relative weights, parsed as exact decimals. The uncertainty convention here is distinct from the coverage factor for Mᵤ.

No test of whether a sample is normal, pure or isotopically enriched. An isotope label alone supplies no mass.

**The following inference fails**

> An element without a standard weight can be assigned a point weight inferred from its isotope label.

See [`pinned`](../../crates/fchem-elements/src/table.rs), [`standard_atomic_weight`](../../crates/fchem-elements/src/table.rs).

Checks include [`an_element_without_a_standard_atomic_weight_refuses_unknown_element`](../../crates/fchem-elements/tests/table.rs), [`published_intervals_stay_intervals_and_uncertainty_values_become_their_interval`](../../crates/fchem-elements/tests/table.rs), [`planted_unprovenanced_element_refuses_the_pack_naming_the_element`](../../crates/fchem-elements/tests/table.rs).

Evidence class, computed: **independent**, a second implementation that shares no code with the engine is run against it. Compared in [`xcheck_differential.rs`](../../crates/fchem-formula/tests/xcheck_differential.rs) against `fchem-xcheck`, [`xcheck_exhaustive.rs`](../../crates/fchem-formula/tests/xcheck_exhaustive.rs) against `fchem-xcheck`.

## Commanded composition

Registry row sr0-exact-simplex · `composition-closure`

A recipe can close exactly before a single ingredient has been weighed.

One to 64 named slots with nonnegative rational mass fractions xᵢ, or nonnegative masses mᵢ in grams with M = Σmᵢ > 0.

For every valid slot map, direct construction requires Σxᵢ = 1 exactly. From masses, each xᵢ = mᵢ/M, including zero slots, and Σxᵢ = 1.

Dimensionless fractions on one feed basis. Checked rational arithmetic, with binary64 values only for display.

No inference about dispensed quantities, losses or a final article.

**The following inference fails**

> Fractions that nearly sum to one can be repaired silently or accepted by rounding.

See [`new`](../../crates/fchem-formulation/src/simplex.rs), [`from_masses`](../../crates/fchem-formulation/src/simplex.rs).

Checks include [`exact_simplex_rejects_nonclosure_and_negative_amounts`](../../crates/fchem-formulation/tests/formulation.rs), [`mass_basis_is_explicit_and_recovers_pure_and_zero_endpoints`](../../crates/fchem-formulation/tests/formulation.rs).

Proved in Lean 4 over ℚ, for a transcription of the Rust: [`fractions_sum_one`](../../formal/FChem/Simplex.lean), [`fraction_mem_unit`](../../formal/FChem/Simplex.lean), [`fractions_scale`](../../formal/FChem/Simplex.lean). `formal/check.sh` checks the proofs. A second reviewer left no discrepancy open for the statements in the [original review](formal/REVIEW.md). Later additions fall outside that review.

Evidence class, computed: **consistency**, the engine's own tests refuse the weaker reading; the same code computes and checks.

## Capsule loading

Registry row sr0-exact-simplex · `pcm-capsule-feed-mass-fraction`

The denominator is the commanded total including the capsules. A core fraction answers a different question.

Rational capsule mass c and total feed F in grams with F > 0 and 0 ≤ c ≤ F.

For every admissible pair the loading is the singleton [c/F, c/F], within [0,1].

Exact dimensionless mass fraction on the feed basis. The capsule includes its shell.

No prediction of core content, retained loading after gas loss, latent heat or cooling.

**The following inference fails**

> A capsule mass exceeding the feed total still gives a meaningful feed loading.

See [`pcm_capsule_loading_feed`](../../crates/fchem-formulation/src/equivalents.rs).

Checks include [`pcm_loading_on_the_feed_basis_and_core_loading`](../../crates/fchem-formulation/tests/kinds.rs).

Evidence class, computed: **consistency**, the engine's own tests refuse the weaker reading; the same code computes and checks.

## Active hydrogen budget

Registry row sr0-pu-conv-1 · `active-hydrogen-equivalents`

Water contributes two equivalents per mole. A missing water measurement or declaration cannot silently mean zero.

A bounded recipe with nonnegative masses mᵢ in g, nonnegative OH and acid numbers Oᵢ and Aᵢ in mg KOH/g, other equivalent weights Eᵢ > 0 in g/eq and explicit total water w ≥ 0 in g. Total H must be strictly positive over its range.

For every selection in the declared input intervals, H = Σ mᵢOᵢ/56105 + w/9.0075 + Σ mᵢ/Eᵢ + δ Σ mᵢAᵢ/56105 lies in the returned equivalent interval. Each sum uses its own site list. δ is 1 only when the recipe counts acid hydrogen.

PU-CONV-1 uses 56.105 g/mol for KOH and 18.015 g/mol for water. Interval endpoints are rational. Explicit dry water is an input assumption.

No statement that every site reacts, that assay ranges are independent or that a chosen point represents the batch.

**The following inference fails**

> Omitted water may be interpreted as a dry feed, or one mole of water may be counted as one equivalent.

See [`compile_pu`](../../crates/fchem-formulation/src/pu.rs), [`eq_water`](../../crates/fchem-formulation/src/equivalents.rs), [`eq_oh`](../../crates/fchem-formulation/src/equivalents.rs), [`eq_cooh`](../../crates/fchem-formulation/src/equivalents.rs).

Checks include [`absent_water_is_refused_instead_of_silently_using_dry_recipe`](../../crates/fchem-formulation/tests/formulation.rs), [`foam_nominal_counts_two_water_equivalents_and_deoa_nh`](../../crates/fchem-formulation/tests/formulation.rs), [`acid_counting_is_explicit_and_reported`](../../crates/fchem-formulation/tests/formulation.rs).

Evidence class, computed: **consistency**, the engine's own tests refuse the weaker reading; the same code computes and checks.

## Target index and dose

Registry row sr0-pu-conv-1 · `commanded-isocyanate-index`

The target determines a dose range. To check a particular dose, compute its index over the assay ranges.

Active hydrogen H > 0 in eq, NCO mass percent p in (0,100], nonnegative target index I and stated isocyanate mass d ≥ 0 in g.

For every admissible selection, E = 4201.7/p g/eq, required NCO = IH/100 eq and required mass = IHE/100 g. At a stated d the index interval contains 100d/(EH).

PU-CONV-1 uses 42.017 g/mol for NCO. The index is dimensionless and 100 means equal equivalents. Interval bounds use checked rational arithmetic.

A target does not certify the index realized by any particular weighing, much less conversion or durability.

**The following inference fails**

> The index is defined even if the active hydrogen denominator can vanish.

See [`compile_pu`](../../crates/fchem-formulation/src/pu.rs), [`isocyanate_index`](../../crates/fchem-formulation/src/equivalents.rs), [`achieved_index`](../../crates/fchem-formulation/src/equivalents.rs).

Checks include [`index_and_achieved_index_reproduce_the_committed_coating_dose`](../../crates/fchem-formulation/tests/kinds.rs), [`coating_datasheet_endpoints_are_exact_and_enclose_nominal`](../../crates/fchem-formulation/tests/formulation.rs), [`a_kver_index_receipt_keeps_its_oh_nco_input_claims_and_an_unstated_input_gives_no_claim`](../../crates/fchem-admit/tests/kver_receipt.rs).

Evidence class, computed: **consistency**, the engine's own tests refuse the weaker reading; the same code computes and checks.

## Molar mass from element counts

Verdict without a registry row · `molar-mass-enclosure`

The enclosure is conditional on the atomic weights and the molar mass constant. A single midpoint can miss allowed values.

A nonzero count vector with integers 0 ≤ nₑ ≤ 2⁵³, a standard weight interval Wₑ for every present element, and μ in the pinned Mᵤ interval. Only unlabelled counts enter this operation. The exact endpoints are 128-bit rationals, each a signed 128-bit numerator over a positive denominator. A computation whose exact result would not fit is refused and returns no result.

For every wₑ in Wₑ and every allowed μ, μ Σ nₑwₑ lies in the exact rational result in g/mol. The binary64 result contains that entire interval. In kg/mol the exact result scales by 1/1000, and the binary64 result contains the scaled interval.

The engine adds products of exact counts and outward binary64 weight intervals and then multiplies by the outward interval for μ. The constant’s uncertainty is retained. For kg/mol the engine divides the g/mol interval by 1000 with outward rounding.

The pack does not identify a specimen, its isotopic composition or its purity. The calculator alone cannot issue an admission.

**The following inference fails**

> A point at the midpoint of each interval, or treating Mᵤ as exactly 1 g/mol, suffices for all allowed weights.

See [`relative_molecular_mass`](../../crates/fchem-elements/src/molar_mass.rs), [`molar_mass`](../../crates/fchem-elements/src/molar_mass.rs).

Checks include [`planted_midpoint_molar_mass_is_caught_by_the_enclosure_property`](../../crates/fchem-elements/tests/molar_mass.rs), [`molar_mass_is_relative_mass_times_the_pinned_molar_mass_constant`](../../crates/fchem-elements/tests/molar_mass.rs), [`refusals_are_typed`](../../crates/fchem-elements/tests/molar_mass.rs).

Proved in Lean 4 over ℚ, for a transcription of the Rust: [`mem_molarMass`](../../formal/FChem/Interval.lean), [`molar_mass_enclosure`](../../formal/FChem/Interval.lean), [`no_single_point_suffices`](../../formal/FChem/Interval.lean), [`toKgPerMol_eq`](../../formal/FChem/Interval.lean), [`outward_encloses`](../../formal/FChem/Binary64.lean), [`outward_tight`](../../formal/FChem/Binary64.lean), [`mem_outward`](../../formal/FChem/Binary64.lean), [`molarMass_binary64`](../../formal/FChem/Binary64.lean), [`water_rounding`](../../formal/FChem/Binary64.lean). `formal/check.sh` checks the proofs. A second reviewer left no discrepancy open for the statements in the [original review](formal/REVIEW.md). Later additions fall outside that review.

Evidence class, computed: **independent**, a second implementation that shares no code with the engine is run against it. Compared in [`xcheck_differential.rs`](../../crates/fchem-formula/tests/xcheck_differential.rs) against `fchem-xcheck`, [`xcheck_exhaustive.rs`](../../crates/fchem-formula/tests/xcheck_exhaustive.rs) against `fchem-xcheck`.

## One calibration for the whole batch

Verdict without a registry row · `weighing-command-match`

Changing the water indication from 0.060 g to 0.061 g in the coating example leaves six individually possible masses but no common calibration.

One bound record with the same recipe identity and all its slots. Programmed masses mᵢ, indicated ranges [lᵢ,hᵢ] and offset range O use grams. The whole batch shares a dimensionless scale s in the closed interval S, whose lower end is positive, and a single offset o in the closed interval O.

Compatibility means there exist s in S and o in O such that, for every slot i, mᵢ − s hᵢ ≤ o ≤ mᵢ − s lᵢ. Equivalently all readings rᵢ = (mᵢ − o)/s lie inside their own ranges simultaneously.

Exact rational intersection. A match gives the feasible scale interval and one witness at its lower endpoint. An incompatibility gives contradictory bounds. Arithmetic failure leaves the question undecided.

A witness establishes possibility only. It neither identifies the actual calibration or readings nor assigns probability to them.

**The following inference fails**

> If every mass separately lies in its corrected interval, the command must be jointly possible.

See [`bind`](../../crates/fchem-formulation/src/basis/weighed.rs), [`match_command`](../../crates/fchem-formulation/src/basis/weighed/command.rs), [`check_command`](../../crates/fchem-formulation/src/basis/weighed/check.rs).

Checks include [`one_milligram_shift_is_jointly_impossible_despite_six_individually_possible_masses`](../../crates/fchem-formulation/tests/recipe_cli/point.rs), [`matching_total_and_each_projection_can_hide_parallel_contradictions`](../../crates/fchem-formulation/tests/weighed_feed/command.rs), [`every_verdict_carries_evidence_that_a_separate_checker_confirms`](../../crates/fchem-formulation/tests/weighed_feed/command.rs).

Proved in Lean 4 over ℚ, for a transcription of the Rust: [`matchCommand_exact`](../../formal/FChem/WeighingElim.lean), [`checkConflict_sound`](../../formal/FChem/WeighingElim.lean), [`certificate_exists`](../../formal/FChem/WeighingElim.lean), [`coating_water_headline`](../../formal/FChem/WeighingSite.lean), [`each_possible_does_not_imply_jointly_possible`](../../formal/FChem/WeighingSite.lean). `formal/check.sh` checks the proofs. A second reviewer left no discrepancy open for the statements in the [original review](formal/REVIEW.md). Later additions fall outside that review.

Evidence class, computed: **consistency**, the engine's own tests refuse the weaker reading; the same code computes and checks.

## Admission of a molar mass

K-VER family MolarMass · `kver-molar-mass`

Even one floating-point step of extra width changes the interval being claimed.

A neutral parsed formula with a supported unit and a consistent isotope declaration. A modified element needs explicit labels on all its sites. Labelled atoms require a supported nuclide mass.

For every permitted composition, use standard weight intervals for unlabelled sites and the pinned nuclide intervals for labelled sites in the molar mass sum. Admission requires the two submitted endpoints to match that calculation bit for bit.

AME2020 nuclide masses in micro-u are scaled by 10⁻⁶ with the table’s uncertainty expansion. Both paths retain Mᵤ. Binary64 operations round outward. The numerical semantics are a certified enclosure.

The formula cannot certify the enrichment, lot identity or empirical molar mass of a batch.

**The following inference fails**

> A wider interval is equally admissible because it contains the right answer, or a narrower interval is preferable because it looks more precise.

See [`molar_mass_claim`](../../crates/fchem-elements/src/isotope.rs), [`recompute`](../../crates/fchem-admit/src/enclosure.rs), [`admit_kver`](../../crates/fchem-admit/src/verifier/mod.rs).

Checks include [`only_the_recomputed_interval_admits`](../../crates/fchem-admit/tests/kver.rs), [`caller_intervals_models_and_measurements_are_refused`](../../crates/fchem-admit/tests/kver.rs), [`g_id_92_isotope_convention_honest_enriched_lot_is_refused`](../../crates/fchem-admit/tests/g_id_92.rs).

Evidence class, computed: **certified**, exact rational endpoints, reported with a binary64 enclosure rounded outward; the outward rounding has its own tests.

## Admission of a ratio or stoichiometric quantity

K-VER family ExactRatio · `kver-exact-ratio`

Exact arithmetic can produce an interval. The uncertainty of the inputs survives admission.

An existing slot of a valid mass simplex, or a PU-CONV-1 recipe and a requested active hydrogen total, required NCO, isocyanate dose or index at a stated dose.

Every accepted slot value equals its mass divided by the commanded total. For every selected recipe input the corresponding H, IH/100, IHE/100 or 100d/(EH) lies in the recomputed interval, using the symbols defined above.

A singleton in rational arithmetic carries ExactValue, a nondegenerate PU range carries CertifiedEnclosure. The submitted binary64 bounds must equal the tight outward pair. Units are fractions, equivalents, grams or index points as applicable.

A command does not establish what was dispensed. A datasheet range supplies no particular realized value.

**The following inference fails**

> Rational endpoints make the whole assay range an exact point, or an unstated water input may silently become zero.

See [`recompute`](../../crates/fchem-admit/src/enclosure.rs), [`admit_kver`](../../crates/fchem-admit/src/verifier/mod.rs), [`compile_pu`](../../crates/fchem-formulation/src/pu.rs).

Checks include [`pu_semantics_are_exact_at_points_and_an_enclosure_over_ranges`](../../crates/fchem-admit/tests/kver.rs), [`a_kver_index_receipt_keeps_its_oh_nco_input_claims_and_an_unstated_input_gives_no_claim`](../../crates/fchem-admit/tests/kver_receipt.rs).

Evidence class, computed: **certified**, exact rational endpoints, reported with a binary64 enclosure rounded outward; the outward rounding has its own tests.

## Admission of a balanced reaction

K-VER family Balance · `kver-balance`

A reaction can preserve every element and still fail charge balance.

A bounded list of unlabelled formulas and signed rational coefficients. After combining equal compositions and cancelling zero terms there must be a reactant and a product. A is the element matrix and z is the charge vector.

For every admitted primitive stoichiometric column ν, Aν = 0 and zᵀν = 0. The claim reports the exact zero residual.

Reactants have negative signs. Clear denominators and divide by the common integer factor. Counts and charges are exact and the binary64 enclosure is [0,0]. The label-aware verifier is a separate entry point.

No inference about rates, yield, spontaneity, isomer identity or uniqueness of a balancing solution.

**The following inference fails**

> Conservation of elements alone suffices even if the net charge changes.

See [`verify_reaction`](../../crates/fchem-formula/src/conservation.rs), [`recompute`](../../crates/fchem-admit/src/enclosure.rs), [`admit_kver`](../../crates/fchem-admit/src/verifier/mod.rs).

Checks include [`charge_balance_is_checked_alongside_element_balance`](../../crates/fchem-formula/tests/balance.rs), [`balanced_steps_certify_and_an_unbalanced_one_names_its_element`](../../crates/fchem-formula/tests/balance.rs).

Evidence class, computed: **certified**, exact rational endpoints, reported with a binary64 enclosure rounded outward; the outward rounding has its own tests.

## Admission of a unit conversion

K-VER family UnitConversion · `kver-unit-conversion`

The factor between grams and kilograms is exact. The original interval still matters.

A representable rational interval [a,b] and two molar mass units u and v chosen from g/mol and kg/mol. Let g(g/mol) = 1 and g(kg/mol) = 1000.

For every x in [a,b], x g(u)/g(v) lies in [a g(u)/g(v), b g(u)/g(v)]. Only a singleton input yields an exact value in rational arithmetic.

Start with the tight outward binary64 enclosure. Preserve it for identical units, otherwise multiply or divide by exact 1000 with outward rounding.

Changing units cannot verify the input value, improve the measurement or repair a mistaken unit label.

**The following inference fails**

> Identical numerical endpoints with gram and kilogram labels represent the same nonzero molar mass.

See [`convert`](../../crates/fchem-elements/src/molar_mass.rs), [`recompute`](../../crates/fchem-admit/src/enclosure.rs), [`admit_kver`](../../crates/fchem-admit/src/verifier/mod.rs).

Checks include [`cg3_04_planted_gram_kilogram_mislabel_is_detected`](../../crates/fchem-elements/tests/cg3_04.rs).

Evidence class, computed: **certified**, exact rational endpoints, reported with a binary64 enclosure rounded outward; the outward rounding has its own tests.

The [statement source](../../registries/claim_statements.toml) names the Rust definitions and tests. Run `python3 -I planning/tools/check_statements.py` to check the references and this rendering. Source checks do not execute Rust tests. The evidence classes are computed from the tree into [classes.json](classes.json); a class indexes evidence and is not itself evidence.
