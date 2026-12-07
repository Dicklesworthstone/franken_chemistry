//! Bound PU site families remain attached to one physical ingredient and mass.

use std::collections::{BTreeMap, BTreeSet};

use fchem_elements::{Rational as R, RationalInterval as I};
use fchem_formulation::{
    AcidConvention, AcidNumber, BasisDecl, EquivalentWeight, FoamComposition, FoamGasSupport,
    FormulationSpec, IngredientRef, IsocyanateIndex, LicenseTier, MAX_SLOTS, NcoContent, OhNumber,
    OpaqueGrade, PuBinding, QuantityInput, Role, Slot, SpecRevisionRef, Supplier, WaterReaction,
    compile_bound_pu, compile_pu, compile_pu_with_slots,
};
use fs_blake3::hash_bytes;

fn q(text: &str) -> R {
    text.parse().unwrap()
}

fn interval(lo: &str, hi: &str) -> I {
    I::new(q(lo), q(hi)).unwrap()
}

fn grade(name: &str) -> IngredientRef {
    IngredientRef::OpaqueGrade(
        OpaqueGrade::new(
            Supplier::NOT_NAMED_BY_SPEC,
            name,
            SpecRevisionRef::new(
                hash_bytes(name.as_bytes()),
                "synthetic-1",
                LicenseTier::OpenRedistributable,
            )
            .unwrap(),
        )
        .unwrap(),
    )
}

fn oh(lo: &str, hi: &str) -> OhNumber {
    OhNumber::new(
        QuantityInput::illustrative(interval(lo, hi), "synthetic hydroxyl assay").unwrap(),
    )
    .unwrap()
}

fn acid(lo: &str, hi: &str) -> AcidNumber {
    AcidNumber::new(
        QuantityInput::illustrative(interval(lo, hi), "synthetic carboxyl assay").unwrap(),
    )
    .unwrap()
}

fn ew() -> EquivalentWeight {
    EquivalentWeight::new(
        QuantityInput::illustrative(I::point(q("1000")), "synthetic total active-H assay").unwrap(),
    )
    .unwrap()
}

fn binding(spec: &FormulationSpec) -> PuBinding {
    PuBinding {
        expected_formulation: spec.id(),
        isocyanate_slot: "iso".into(),
        nco_content: NcoContent::new(
            QuantityInput::illustrative(I::point(q("42.017")), "synthetic NCO assay").unwrap(),
        )
        .unwrap(),
        target_index: IsocyanateIndex::new(q("105")).unwrap(),
        hydroxyl: BTreeMap::new(),
        active_h: BTreeMap::new(),
        acids: BTreeMap::new(),
        acid_convention: AcidConvention::CountActiveHydrogen,
        inactive: BTreeMap::new(),
        residual_water_g: Some(QuantityInput::command(R::ZERO)),
    }
}

fn fixture() -> (FormulationSpec, PuBinding) {
    let capsule = IngredientRef::pcm_subassembly(
        grade("synthetic core"),
        grade("synthetic shell"),
        interval("0.8", "0.9"),
    )
    .unwrap();
    let water = IngredientRef::Molecule(fchem_molgraph::read_smiles("O").unwrap().id().unwrap());
    let slots = [
        ("ester", grade("synthetic ester"), Role::Polyol),
        ("pcm", capsule, Role::PcmCapsule),
        ("water", water, Role::Water),
        ("iso", grade("synthetic isocyanate"), Role::Isocyanate),
    ]
    .into_iter()
    .map(|(name, ingredient, role)| {
        (
            name.to_owned(),
            Slot::new(ingredient, role, None, None).unwrap(),
        )
    })
    .collect();
    let amounts = [
        ("ester", "60"),
        ("pcm", "20"),
        ("water", "1"),
        ("iso", "19"),
    ]
    .into_iter()
    .map(|(name, amount)| (name.to_owned(), q(amount)))
    .collect();
    let spec = FormulationSpec::from_amounts(slots, amounts, BasisDecl::MassGrams).unwrap();
    let mut input = binding(&spec);
    input
        .hydroxyl
        .insert("ester".into(), oh("56.105", "112.21"));
    input.acids.insert("ester".into(), acid("5.6105", "11.221"));
    input
        .inactive
        .insert("pcm".into(), "declared inert capsule".into());
    (spec, input)
}

#[test]
fn disjoint_sites_sum_under_one_physical_slot_and_keep_their_sources() {
    let (spec, input) = fixture();
    let result = compile_bound_pu(&spec, q("100"), &input).unwrap();
    let balance = result.balance();
    let water = I::point(R::new(400, 3603).unwrap());
    let expected_total = interval("0.066", "0.132").checked_add(water).unwrap();
    assert_eq!(balance.hydroxyl_equivalents, interval("0.06", "0.12"));
    assert_eq!(balance.acid_equivalents, interval("0.006", "0.012"));
    assert_eq!(balance.water_equivalents, water);
    assert_eq!(balance.total_active_h_equivalents, expected_total);
    assert_eq!(balance.nco_equivalent_weight, I::point(q("100")));
    assert_eq!(
        balance.required_isocyanate_mass_g,
        expected_total.checked_mul(I::point(q("105"))).unwrap(),
    );
    assert_eq!(
        result.active_h_by_slot(),
        &BTreeMap::from([("ester".into(), interval("0.066", "0.132"))]),
    );
    assert_eq!(result.slot_masses_g()["ester"], q("60"));
    assert_eq!(result.binding(), &input);
    assert_eq!(result.formulation(), &spec);
    assert_eq!(result.formulation_id(), spec.id());
    assert!(!result.admitted());

    for property in [
        input.hydroxyl["ester"].input(),
        input.acids["ester"].input(),
    ] {
        assert!(
            balance
                .receipts
                .iter()
                .any(|receipt| { receipt.inputs.iter().any(|named| &named.value == property) })
        );
    }
    assert_eq!(compile_pu(result.kernel_recipe()).unwrap(), *balance);
    let gas = FoamGasSupport::from_bound(
        &result,
        WaterReaction::ExhaustLimitingReagent,
        QuantityInput::illustrative(interval("0", "1"), "synthetic gas retention").unwrap(),
    )
    .unwrap();
    let (_, article) = FoamComposition::from_batch(&gas).unwrap();
    assert_eq!(article.capsule_mass_g(), q("20"));
    assert_eq!(article.feed_mass_g(), q("100"));
}

#[test]
fn excluded_acid_is_reported_without_erasing_the_same_slots_hydroxyl_demand() {
    let (spec, mut input) = fixture();
    input.acid_convention = AcidConvention::ExcludeDeclared;
    let result = compile_bound_pu(&spec, q("100"), &input).unwrap();
    assert_eq!(
        result.balance().acid_equivalents,
        interval("0.006", "0.012")
    );
    assert_eq!(result.active_h_by_slot()["ester"], interval("0.06", "0.12"));
    assert_eq!(
        result.balance().total_active_h_equivalents,
        interval("0.06", "0.12")
            .checked_add(result.balance().water_equivalents)
            .unwrap(),
    );
}

#[test]
fn existing_single_channel_labels_balances_and_receipts_are_unchanged() {
    let (spec, mut input) = fixture();
    input.acids.clear();
    let result = compile_bound_pu(&spec, q("100"), &input).unwrap();
    assert_eq!(result.kernel_recipe().polyols[0].name, "ester");
    let (direct, slots) = compile_pu_with_slots(result.kernel_recipe()).unwrap();
    assert_eq!(result.balance(), &direct);
    assert_eq!(result.active_h_by_slot(), &slots);
    assert!(direct.receipts.iter().any(|receipt| {
        receipt
            .inputs
            .iter()
            .any(|named| named.name == "ester.oh_number")
    }));
}

#[test]
fn total_active_h_and_inactive_overlaps_refuse_for_every_site_family() {
    let (spec, original) = fixture();
    for keep_oh in [true, false] {
        let mut input = original.clone();
        if keep_oh {
            input.acids.clear();
        } else {
            input.hydroxyl.clear();
        }
        input.active_h.insert("ester".into(), ew());
        let refusal = compile_bound_pu(&spec, q("100"), &input).unwrap_err();
        assert!(refusal.reason.contains("total active-H equivalent weight"));
    }
    for channel in ["OH", "COOH", "active-H"] {
        let mut input = original.clone();
        input.hydroxyl.clear();
        input.acids.clear();
        match channel {
            "OH" => {
                input
                    .hydroxyl
                    .insert("ester".into(), oh("56.105", "112.21"));
            }
            "COOH" => {
                input.acids.insert("ester".into(), acid("5.6105", "11.221"));
            }
            _ => {
                input.active_h.insert("ester".into(), ew());
            }
        }
        input
            .inactive
            .insert("ester".into(), "claimed inert".into());
        let refusal = compile_bound_pu(&spec, q("100"), &input).unwrap_err();
        assert!(
            refusal.reason.contains("both inactive and reactive"),
            "{channel}"
        );
    }
}

#[test]
fn generated_looking_and_maximum_length_slot_names_stay_distinct() {
    let long = "x".repeat(512);
    let names = ["a", "slot:00:OH:a", long.as_str()];
    let mut slots = BTreeMap::from([(
        "iso".into(),
        Slot::new(grade("iso"), Role::Isocyanate, None, None).unwrap(),
    )]);
    let mut amounts = BTreeMap::from([("iso".into(), R::ONE)]);
    for name in names {
        slots.insert(
            name.into(),
            Slot::new(grade("ester"), Role::Polyol, None, None).unwrap(),
        );
        amounts.insert(name.into(), R::ONE);
    }
    let spec = FormulationSpec::from_amounts(slots, amounts, BasisDecl::MassGrams).unwrap();
    let mut input = binding(&spec);
    for name in names {
        input.hydroxyl.insert(name.into(), oh("56.105", "56.105"));
        input.acids.insert(name.into(), acid("5.6105", "5.6105"));
    }
    let result = compile_bound_pu(&spec, q("4"), &input).unwrap();
    let labels: Vec<_> = result
        .kernel_recipe()
        .polyols
        .iter()
        .map(|row| &row.name)
        .chain(result.kernel_recipe().acids.iter().map(|row| &row.name))
        .collect();
    assert_eq!(labels.iter().copied().collect::<BTreeSet<_>>().len(), 6);
    assert!(labels.iter().all(|name| name.len() <= 512));
    assert_eq!(result.active_h_by_slot().len(), names.len());
    for name in names {
        assert_eq!(result.active_h_by_slot()[name], I::point(q("0.0011")));
    }
    assert_eq!(compile_bound_pu(&spec, q("4"), &input).unwrap(), result);
}

#[test]
fn maximum_physical_recipe_accepts_two_sites_per_slot_but_raw_kernel_keeps_its_cap() {
    let mut slots = BTreeMap::from([
        (
            "iso".into(),
            Slot::new(grade("iso"), Role::Isocyanate, None, None).unwrap(),
        ),
        (
            "water".into(),
            Slot::new(grade("water"), Role::Water, None, None).unwrap(),
        ),
    ]);
    let mut amounts = BTreeMap::from([("iso".into(), q("38")), ("water".into(), R::ZERO)]);
    let active_slots = MAX_SLOTS - 2;
    for index in 0..active_slots {
        let name = format!("ester-{index:02}");
        slots.insert(
            name.clone(),
            Slot::new(grade("ester"), Role::Polyol, None, None).unwrap(),
        );
        amounts.insert(name, R::ONE);
    }
    let spec = FormulationSpec::from_amounts(slots, amounts, BasisDecl::MassGrams).unwrap();
    let mut input = binding(&spec);
    for index in 0..active_slots {
        let name = format!("ester-{index:02}");
        input.hydroxyl.insert(name.clone(), oh("56.105", "56.105"));
        input.acids.insert(name, acid("5.6105", "5.6105"));
    }
    let result = compile_bound_pu(&spec, q("100"), &input).unwrap();
    assert_eq!(result.formulation().slots().len(), MAX_SLOTS);
    assert_eq!(result.active_h_by_slot().len(), active_slots);
    assert!(
        result
            .active_h_by_slot()
            .values()
            .all(|value| *value == I::point(q("0.0011")))
    );
    assert_eq!(result.balance().hydroxyl_equivalents, I::point(q("0.062")));
    assert_eq!(result.balance().acid_equivalents, I::point(q("0.0062")));
    assert_eq!(
        result.balance().total_active_h_equivalents,
        I::point(q("0.0682"))
    );
    assert_eq!(
        result.balance().required_isocyanate_mass_g,
        I::point(q("7.161"))
    );
    assert_eq!(
        result.kernel_recipe().polyols.len() + result.kernel_recipe().acids.len(),
        124
    );
    assert!(compile_pu(result.kernel_recipe()).is_err());

    let mut raw = result.kernel_recipe().clone();
    raw.polyols.truncate(32);
    raw.acids.truncate(32);
    assert!(
        compile_pu(&raw).is_ok(),
        "64 raw contributions remain supported"
    );
    raw.acids.push(result.kernel_recipe().acids[32].clone());
    let refusal = compile_pu(&raw).unwrap_err();
    assert!(refusal.reason.contains("too many"));
}

#[test]
fn reactive_capsule_sites_cannot_hide_behind_qualified_kernel_labels() {
    let (spec, mut input) = fixture();
    input.inactive.remove("pcm");
    input.hydroxyl.insert("pcm".into(), oh("56.105", "56.105"));
    input.acids.insert("pcm".into(), acid("5.6105", "5.6105"));
    let result = compile_bound_pu(&spec, q("100"), &input).unwrap();
    assert_eq!(result.active_h_by_slot()["pcm"], I::point(q("0.022")));
    let gas = FoamGasSupport::from_bound(
        &result,
        WaterReaction::ExhaustLimitingReagent,
        QuantityInput::illustrative(interval("0", "1"), "synthetic gas retention").unwrap(),
    )
    .unwrap();
    let refusal = FoamComposition::from_batch(&gas).unwrap_err();
    assert!(refusal.reason.contains("reactive sites"));
}
