//! BD-041.06: seeded properties. CG0-04 exact sums, CG0-03 positivity, CG3-07 (formulation part), slot-order
//! invariance of `FormulationId` and the index (1,000 permutations), and INV-DATA-04/INV-DATA-15 on measured
//! intervals. Each property logs its seed and case count; `FCHEM_TEST_SEED` replays a run, and a failing case prints
//! its seed and recipe.
//!
//! What green does NOT prove: anything outside the generators' range (1 to 32 slots, numerators and denominators
//! below 2^31, the [U] default bound); that a generated recipe is chemically meaningful; or that the cases are
//! exhaustive.

mod support;

use fchem_elements::{Rational as R, RationalInterval as I};
use fchem_formulation::basis::FEED;
use fchem_formulation::equivalents::{eq_oh, eq_water, ew_nco, ew_oh, mix_ratio_by_volume};
use fchem_formulation::formulation::SemanticValue;
use fchem_formulation::*;
use fchem_molgraph::read_smiles;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;
use support::{Log, Rng, master_seed, q};

const CASES: usize = 1_000;
const POOL: [&str; 12] = [
    "O", "CCO", "CCCO", "CC(C)O", "OCCO", "CCCCO", "CC(=O)O", "c1ccccc1", "CCN", "OCC(O)CO",
    "CCCCCCCC", "CC(C)=O",
];

fn pool() -> Vec<IngredientRef> {
    POOL.iter()
        .map(|s| IngredientRef::Molecule(read_smiles(s).unwrap().id().unwrap()))
        .collect()
}

/// A positive integer below 2^31.
fn below_2_31(rng: &mut Rng) -> i128 {
    1 + (rng.next_u64() % ((1 << 31) - 1)) as i128
}

/// A positive rational n / d with n, d below 2^31 ([U] default bound). One recipe shares one denominator, which keeps
/// its sums inside `i128` headroom; independent 31-bit denominators would overflow after a few slots.
fn amount(rng: &mut Rng, denominator: i128) -> R {
    R::new(below_2_31(rng), denominator).unwrap()
}

fn sum(values: impl IntoIterator<Item = R>) -> R {
    values
        .into_iter()
        .try_fold(R::ZERO, |acc, v| acc.checked_add(v))
        .unwrap()
}

/// A random recipe: 1..=32 slots on a random entry basis (pphp needs at least one polyol reference slot).
fn recipe(
    rng: &mut Rng,
    pool: &[IngredientRef],
) -> (BTreeMap<String, Slot>, BTreeMap<String, R>, BasisDecl) {
    let n = 1 + rng.below(32);
    let roles = [
        Role::Polyol,
        Role::Catalyst,
        Role::Filler,
        Role::Solvent,
        Role::Plasticizer,
    ];
    let packages = [None, Some("A"), Some("B")];
    let mut slots = BTreeMap::new();
    let mut raw = BTreeMap::new();
    let denominator = below_2_31(rng);
    for index in 0..n {
        let name = format!("s{index:02}");
        let role = if index == 0 {
            Role::Polyol
        } else {
            roles[rng.below(roles.len())]
        };
        let package = packages[rng.below(3)].map(str::to_owned);
        let mut slot = Slot::new(pool[rng.below(pool.len())].clone(), role, package, None).unwrap();
        if index == 0 {
            slot = slot.with_volatile(false);
        }
        slots.insert(name.clone(), slot);
        raw.insert(name, amount(rng, denominator));
    }
    let total = sum(raw.values().copied());
    match rng.below(3) {
        0 => (slots, raw, BasisDecl::MassGrams),
        1 => {
            let fractions = raw
                .into_iter()
                .map(|(k, v)| (k, v.checked_div(total).unwrap()))
                .collect();
            (slots, fractions, BasisDecl::MassFraction)
        }
        _ => {
            let reference: BTreeSet<String> = slots
                .iter()
                .filter(|(_, s)| s.role() == Role::Polyol)
                .map(|(k, _)| k.clone())
                .collect();
            let reference_total = sum(reference.iter().map(|k| raw[k]));
            let scale = R::integer(100).checked_div(reference_total).unwrap();
            let parts = raw
                .into_iter()
                .map(|(k, v)| (k, v.checked_mul(scale).unwrap()))
                .collect();
            (slots, parts, BasisDecl::Pphp { reference })
        }
    }
}

#[test]
fn cg0_04_every_derived_basis_sums_to_exactly_one() {
    let started = Instant::now();
    let seed = master_seed(0x0410_c604);
    let (mut rng, pool) = (Rng::new(seed), pool());
    let mut log = Log::new("property_cg0_04.jsonl", "BD-041.06");
    let mut accepted = 0;
    for case in 0..CASES {
        let (slots, amounts, basis) = recipe(&mut rng, &pool);
        let spec = match FormulationSpec::from_amounts(slots, amounts.clone(), basis.clone()) {
            Ok(spec) => spec,
            // A random recipe may overflow i128 headroom; that is a typed refusal, never a wrong sum.
            Err(refused) => {
                assert_eq!(
                    refused.code.as_str(),
                    "FCHEM-NUM-OVERFLOW",
                    "seed {seed} case {case}: {refused} {amounts:?} {basis:?}"
                );
                continue;
            }
        };
        accepted += 1;
        for (name, simplex) in spec.derived() {
            assert_eq!(
                sum(simplex.fractions().values().copied()),
                R::ONE,
                "seed {seed} case {case} basis {name}"
            );
            assert!(simplex.fractions().values().all(|v| !v.is_negative()));
            let view: f64 = simplex.f64_view().values().sum();
            assert!(
                (view - 1.0).abs() < 1e-9,
                "the f64 view is derived from the exact simplex"
            );
        }
    }
    assert!(
        accepted >= CASES * 9 / 10,
        "most generated recipes fit i128 headroom: {accepted}"
    );
    log.property("formulation/property/cg0-04", seed, CASES, true, started);
    log.emit();
}

#[test]
fn cg0_03_negative_amounts_are_refused_never_clipped() {
    let started = Instant::now();
    let seed = master_seed(0x0410_c603);
    let (mut rng, pool) = (Rng::new(seed), pool());
    let mut log = Log::new("property_cg0_03.jsonl", "BD-041.06");
    for case in 0..CASES {
        let (slots, mut amounts, _) = recipe(&mut rng, &pool);
        let victim = amounts
            .keys()
            .nth(rng.below(amounts.len()))
            .unwrap()
            .clone();
        let negative = R::ZERO.checked_sub(amounts[&victim]).unwrap();
        amounts.insert(victim.clone(), negative);
        let refused =
            FormulationSpec::from_amounts(slots, amounts, BasisDecl::MassGrams).unwrap_err();
        assert_eq!(
            refused.code.as_str(),
            "FCHEM-ID-COMPOSITION-UNCLOSED",
            "seed {seed} case {case} slot {victim}"
        );
    }
    log.property("formulation/property/cg0-03", seed, CASES, true, started);
    log.emit();
}

#[test]
fn cg3_07_pure_endpoint_zero_component_and_same_identity_split() {
    let started = Instant::now();
    let seed = master_seed(0x0410_c307);
    let (mut rng, pool) = (Rng::new(seed), pool());
    let mut log = Log::new("property_cg3_07.jsonl", "BD-041.06");
    let filler = |ingredient: &IngredientRef| {
        Slot::new(ingredient.clone(), Role::Filler, None, None).unwrap()
    };
    for case in 0..CASES {
        // Pure endpoint: one ingredient at fraction 1, bitwise.
        let ingredient = &pool[rng.below(pool.len())];
        let denominator = below_2_31(&mut rng);
        let pure = FormulationSpec::from_amounts(
            BTreeMap::from([("p".to_owned(), filler(ingredient))]),
            BTreeMap::from([("p".to_owned(), amount(&mut rng, denominator))]),
            BasisDecl::MassGrams,
        )
        .unwrap();
        assert_eq!(pure.basis(FEED).unwrap().fractions()["p"], R::ONE);
        // Base recipe of 2..=8 fillers.
        let n = 2 + rng.below(7);
        let mut slots = BTreeMap::new();
        let mut amounts = BTreeMap::new();
        for index in 0..n {
            slots.insert(format!("s{index}"), filler(&pool[rng.below(pool.len())]));
            amounts.insert(format!("s{index}"), amount(&mut rng, denominator));
        }
        let base =
            FormulationSpec::from_amounts(slots.clone(), amounts.clone(), BasisDecl::MassGrams)
                .unwrap();
        // A zero-fraction component changes nothing but its own slot.
        let mut zero_slots = slots.clone();
        let mut zero_amounts = amounts.clone();
        zero_slots.insert("z".into(), filler(&pool[rng.below(pool.len())]));
        zero_amounts.insert("z".into(), R::ZERO);
        let zero =
            FormulationSpec::from_amounts(zero_slots, zero_amounts, BasisDecl::MassGrams).unwrap();
        for (name, fraction) in base.basis(FEED).unwrap().fractions() {
            assert_eq!(
                &zero.basis(FEED).unwrap().fractions()[name],
                fraction,
                "seed {seed} case {case}"
            );
        }
        assert_eq!(zero.basis_total(FEED), base.basis_total(FEED));
        // Splitting one slot into two same-identity slots equals the merged component, bitwise.
        let victim = format!("s{}", rng.below(n));
        let whole = amounts[&victim];
        let part = whole
            .checked_mul(R::new(1 + rng.below(9) as i128, 10).unwrap())
            .unwrap();
        let mut split_slots = slots.clone();
        let mut split_amounts = amounts.clone();
        split_slots.insert(format!("{victim}_b"), slots[&victim].clone());
        split_amounts.insert(victim.clone(), whole.checked_sub(part).unwrap());
        split_amounts.insert(format!("{victim}_b"), part);
        let split = FormulationSpec::from_amounts(split_slots, split_amounts, BasisDecl::MassGrams)
            .unwrap();
        assert_eq!(
            split.ingredient_fractions(FEED).unwrap(),
            base.ingredient_fractions(FEED).unwrap(),
            "seed {seed} case {case}: split of {victim}"
        );
    }
    log.property("formulation/property/cg3-07", seed, CASES, true, started);
    log.emit();
}

/// A 32-slot PU recipe text with an isocyanate `from_index`: 20 polyols, water, 10 fillers, one isocyanate.
fn pu_recipe_lines(rng: &mut Rng) -> (Vec<String>, String) {
    let mut lines = Vec::new();
    for index in 0..20 {
        let lo = 50 + rng.below(200);
        lines.push(format!(
            "  {{ name = \"polyol_{index:02}\", role = \"polyol\", smiles = \"{}\", oh_number = [{lo}, {}], nominal = {}, amount = \"{}\" }},",
            ["OCCO", "OCCCO", "OCC(O)CO", "OCCCCO"][index % 4],
            lo + 10,
            lo + 5,
            1 + rng.below(90)
        ));
    }
    lines.push("  { name = \"water\", role = \"water\", amount = \"0.5\" },".to_owned());
    for index in 0..10 {
        lines.push(format!(
            "  {{ name = \"filler_{index:02}\", role = \"filler\", smiles = \"{}\", amount = \"{}\" }},",
            ["CCCCCCCC", "c1ccccc1", "CC(C)=O"][index % 3],
            1 + rng.below(20)
        ));
    }
    lines.push(
        "  { name = \"iso\", role = \"isocyanate\", smiles = \"O=C=NCCCCCCN=C=O\", nco_pct = [49.5, 50.5], nominal = 49.9, amount = \"from_index\" },"
            .to_owned(),
    );
    let head = "schema = \"fchem.recipe.v1\"\nvalues = \"illustrative\"\nentry_basis = \"mass_g\"\nconversions = \"PU-CONV-1\"\ntarget_index = { value = \"105\", count_water = true }\n".to_owned();
    (lines, head)
}

#[test]
fn formulation_id_and_index_are_invariant_under_slot_order() {
    let started = Instant::now();
    let seed = master_seed(0x0410_c301);
    let mut rng = Rng::new(seed);
    let mut log = Log::new("property_slot_order.jsonl", "BD-041.06");
    let (lines, head) = pu_recipe_lines(&mut rng);
    let text = format!("{head}slot = [\n{}\n]\n", lines.join("\n"));
    let decl = RecipeDecl::from_toml(&text).unwrap();
    let base = decl.compile().unwrap();
    let (base_id, base_index, base_dose) = (
        base.spec.id(),
        base.achieved_index_range.clone().unwrap().value,
        base.spec.amounts()["iso"],
    );
    assert_eq!(base.spec.slots().len(), 32);
    for case in 0..CASES {
        let order = rng.permutation(decl.slots.len());
        let mut permuted = decl.clone();
        permuted.slots = order.iter().map(|i| decl.slots[*i].clone()).collect();
        let compiled = permuted.compile().unwrap();
        assert_eq!(
            compiled.spec.id(),
            base_id,
            "seed {seed} case {case} order {order:?}"
        );
        assert_eq!(
            compiled.achieved_index_range.unwrap().value,
            base_index,
            "seed {seed} case {case}"
        );
        assert_eq!(
            compiled.spec.amounts()["iso"],
            base_dose,
            "seed {seed} case {case}"
        );
    }
    log.property(
        "formulation/property/slot-order",
        seed,
        CASES,
        true,
        started,
    );
    log.emit();
}

/// A measured interval [lo, hi] with a labelled nominal strictly inside, all with denominators ≤ 1000.
fn measured(rng: &mut Rng, base: i128, spread: i128) -> (QuantityInput, R, R, R) {
    let lo = R::new(base * 1000 + (rng.below(1000) as i128), 1000).unwrap();
    let hi = lo
        .checked_add(R::new(1 + rng.below(spread as usize) as i128, 100).unwrap())
        .unwrap();
    let nominal = lo
        .checked_add(hi)
        .unwrap()
        .checked_div(R::integer(2))
        .unwrap();
    let nominal = nominal
        .checked_add(R::new(rng.below(3) as i128 - 1, 100_000).unwrap())
        .unwrap();
    let input = QuantityInput::measured(I::new(lo, hi).unwrap(), "seeded measurement record")
        .unwrap()
        .with_nominal(nominal)
        .unwrap();
    (input, lo, hi, nominal)
}

#[test]
fn inv_data_04_and_15_intervals_contain_endpoints_and_nominal_with_receipts() {
    let started = Instant::now();
    let seed = master_seed(0x0410_d415);
    let mut rng = Rng::new(seed);
    let mut log = Log::new("property_inv_data_04_15.jsonl", "BD-041.06");
    let point = |v: R| QuantityInput::command(v);
    for case in 0..CASES {
        let base = 30 + rng.below(300) as i128;
        let (oh_input, lo, hi, nominal) = measured(&mut rng, base, 900);
        let oh = OhNumber::new(oh_input.clone()).unwrap();
        let mass = R::new(below_2_31(&mut rng), 1000).unwrap();
        let at_ew: fn(R, R) -> I = |v, _| {
            ew_oh(&OhNumber::new(QuantityInput::command(v)).unwrap())
                .unwrap()
                .value
        };
        let at_eq: fn(R, R) -> I = |v, m| {
            eq_oh(m, &OhNumber::new(QuantityInput::command(v)).unwrap())
                .unwrap()
                .value
        };
        for (conversion, at) in [
            (ew_oh(&oh).unwrap(), at_ew),
            (eq_oh(mass, &oh).unwrap(), at_eq),
        ] {
            assert_eq!(conversion.receipt.convention.id, "PU-CONV-1");
            assert!(
                conversion
                    .receipt
                    .inputs
                    .iter()
                    .any(|i| i.value == oh_input),
                "the interval input is kept, not its nominal"
            );
            for v in [lo, hi, nominal] {
                let single = at(v, mass);
                assert!(
                    conversion.value.contains(single.lo())
                        && conversion.value.contains(single.hi()),
                    "seed {seed} case {case}: {v} outside {}",
                    conversion.value
                );
            }
        }
        let base = 10 + rng.below(30) as i128;
        let (nco_input, nlo, nhi, nnom) = measured(&mut rng, base, 200);
        let nco = NcoContent::new(nco_input).unwrap();
        let ew = ew_nco(&nco).unwrap();
        for v in [nlo, nhi, nnom] {
            assert!(
                ew.value.contains(
                    ew_nco(&NcoContent::new(point(v)).unwrap())
                        .unwrap()
                        .value
                        .lo()
                )
            );
        }
        let base = rng.below(5) as i128;
        let (moisture, wlo, whi, wnom) = measured(&mut rng, base, 100);
        let water = eq_water(&moisture).unwrap();
        for v in [wlo, whi, wnom] {
            assert!(
                water
                    .value
                    .contains(eq_water(&point(v)).unwrap().value.lo())
            );
        }
        let (rho_a, alo, ahi, anom) = measured(&mut rng, 1, 20);
        let (rho_b, blo, bhi, bnom) = measured(&mut rng, 1, 20);
        let t = q("298.15");
        let (ma, mb) = (
            R::new(below_2_31(&mut rng), 1000).unwrap(),
            R::new(below_2_31(&mut rng), 1000).unwrap(),
        );
        let da = fchem_formulation::Density::new(rho_a, t).unwrap();
        let db = fchem_formulation::Density::new(rho_b, t).unwrap();
        let ratio = mix_ratio_by_volume(ma, mb, Some(&da), Some(&db)).unwrap();
        assert_eq!(ratio.receipt.convention.id, "PU-CONV-1");
        for (va, vb) in [(alo, blo), (ahi, bhi), (anom, bnom), (alo, bhi), (ahi, blo)] {
            let pa = fchem_formulation::Density::new(point(va), t).unwrap();
            let pb = fchem_formulation::Density::new(point(vb), t).unwrap();
            let single = mix_ratio_by_volume(ma, mb, Some(&pa), Some(&pb))
                .unwrap()
                .value
                .lo();
            assert!(ratio.value.contains(single), "seed {seed} case {case}");
        }
        // A card built from the measured input keeps its range too.
        let card = IngredientCard::new(
            IngredientRef::Molecule(read_smiles("OCCO").unwrap().id().unwrap()),
            BTreeSet::from([Role::Polyol]),
            vec![SemanticValue::OhNumber(oh)],
            LicenseTier::OpenRedistributable,
        )
        .unwrap();
        assert_eq!(
            card.oh_number().unwrap().input().bounds(),
            I::new(lo, hi).unwrap()
        );
    }
    log.property(
        "formulation/property/inv-data-04-15",
        seed,
        CASES,
        true,
        started,
    );
    log.emit();
}
