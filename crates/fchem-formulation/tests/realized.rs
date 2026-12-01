use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_formulation::realized::{FoamComposition, FoamEnclosure};
use fchem_formulation::recipe::FormulationId;

fn q(s: &str) -> Rational {
    s.parse().unwrap()
}

fn interval(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(q(lo), q(hi)).unwrap()
}

fn support(
    feed: &str,
    capsule: &str,
    loss: RationalInterval,
    core: RationalInterval,
) -> fchem_elements::Result<FoamComposition> {
    FoamComposition::new(
        FormulationId::from_bytes([1; 32])?,
        q(feed),
        q(capsule),
        loss,
        core,
    )
}

#[test]
fn joint_points_close_exactly_and_every_marginal_endpoint_is_attainable() {
    let model = support("100", "20", interval("10", "30"), interval("0.60", "0.80")).unwrap();
    let bounds = model.marginals().unwrap();
    assert_eq!(bounds.final_mass_g, interval("70", "90"));
    assert_eq!(bounds.capsule_fraction, interval("2/9", "2/7"));
    assert_eq!(bounds.core_fraction, interval("2/15", "8/35"));
    assert_eq!(bounds.shell_fraction, interval("2/45", "4/35"));
    assert_eq!(bounds.matrix_fraction, interval("5/7", "7/9"));
    assert_eq!(FoamEnclosure::RESIDUAL_OPTIMIZATION_GAP, Rational::ZERO);

    for i in 0..=100 {
        let loss = Rational::new(50 + i, 5).unwrap();
        for j in 0..=100 {
            let share = Rational::new(300 + j, 500).unwrap();
            let point = model.evaluate(loss, share).unwrap();
            assert_eq!(
                point.final_mass_g.checked_add(loss).unwrap(),
                model.feed_mass_g()
            );
            let capsule = point.core_mass_g.checked_add(point.shell_mass_g).unwrap();
            assert_eq!(capsule, model.capsule_mass_g());
            assert_eq!(
                capsule.checked_add(point.matrix_mass_g).unwrap(),
                point.final_mass_g
            );
            let cap = point
                .core_fraction
                .checked_add(point.shell_fraction)
                .unwrap();
            assert_eq!(cap, point.capsule_fraction);
            assert_eq!(
                cap.checked_add(point.matrix_fraction).unwrap(),
                Rational::ONE
            );
            assert!(bounds.capsule_fraction.contains(cap));
            assert!(bounds.core_fraction.contains(point.core_fraction));
            assert!(bounds.shell_fraction.contains(point.shell_fraction));
            assert!(bounds.matrix_fraction.contains(point.matrix_fraction));
        }
    }
}

#[test]
fn scaling_every_mass_preserves_all_fractions_on_the_joint_support() {
    let share = interval("0.80", "0.90");
    let small = support("164.3284", "15", interval("3.5723", "4.3972"), share).unwrap();
    let large = support("328.6568", "30", interval("7.1446", "8.7944"), share).unwrap();
    let a = small.marginals().unwrap();
    let b = large.marginals().unwrap();
    assert_eq!(a.final_mass_g, interval("159.9312", "160.7561"));
    assert_eq!(a.capsule_fraction, b.capsule_fraction);
    assert_eq!(a.core_fraction, b.core_fraction);
    assert_eq!(a.shell_fraction, b.shell_fraction);
    assert_eq!(a.matrix_fraction, b.matrix_fraction);
    let center = small.evaluate(q("4"), q("0.85")).unwrap();
    let scaled_center = large.evaluate(q("8"), q("0.85")).unwrap();
    assert_eq!(center.core_fraction, scaled_center.core_fraction);
}

#[test]
fn refuses_invalid_domains_and_extrapolation_without_clipping() {
    for (feed, cap, losses, share) in [
        ("0", "0", ("0", "0"), ("0", "1")),
        ("10", "-1", ("0", "0"), ("0", "1")),
        ("10", "0", ("0", "10"), ("0", "1")),
        ("10", "0", ("0", "11"), ("0", "1")),
        ("10", "6", ("0", "5"), ("0", "1")),
        ("10", "1", ("-1", "1"), ("0", "1")),
        ("10", "1", ("0", "1"), ("-1/10", "1")),
        ("10", "1", ("0", "1"), ("0", "11/10")),
    ] {
        let err = support(
            feed,
            cap,
            interval(losses.0, losses.1),
            interval(share.0, share.1),
        )
        .unwrap_err();
        assert_eq!(err.code, RefusalCode::CompositionEnclosure);
    }
    let limiting = support("10", "8", interval("2", "2"), interval("0", "1")).unwrap();
    let point = limiting.evaluate(q("2"), q("0")).unwrap();
    assert_eq!(point.core_fraction, Rational::ZERO);
    assert_eq!(point.shell_fraction, Rational::ONE);
    assert_eq!(point.matrix_fraction, Rational::ZERO);
    for (g, c) in [("1", "1"), ("2", "1.01")] {
        assert_eq!(
            limiting.evaluate(q(g), q(c)).unwrap_err().code,
            RefusalCode::CompositionEnclosure
        );
    }
}

use fchem_formulation::bound_pu::{PuBinding, compile_bound_pu};
use fchem_formulation::foam::{FoamGasSupport, WaterReaction};
use fchem_formulation::recipe::{
    FormulationSpec, IngredientRef, RecipeBasis, Role, Slot, SourceTier, SpecRevisionRef,
};
use fchem_formulation::{AcidConvention, IsocyanateIndex, NcoContent, OhNumber, QuantityInput};
use std::collections::BTreeMap;

fn grade(name: &str) -> IngredientRef {
    let spec = SpecRevisionRef::new(
        "11".repeat(32),
        "illustrative",
        SourceTier::QuarantinedNoRedistribute,
    )
    .unwrap();
    IngredientRef::opaque_grade("fixture", name, spec).unwrap()
}

// All gas is retained to isolate the capsule binding from the gas extrema.
fn batch(extra: &[(&str, Role, bool)], capsule_oh: Option<&str>, residual: &str) -> FoamGasSupport {
    let pcm = IngredientRef::pcm_subassembly(grade("core"), grade("shell"), interval("0.6", "0.8"))
        .unwrap();
    let mut slots = BTreeMap::new();
    let mut amounts = BTreeMap::new();
    let mut inactive = BTreeMap::new();
    let mut hydroxyl = BTreeMap::new();
    let oh = |value| OhNumber::new(QuantityInput::command(q(value))).unwrap();
    hydroxyl.insert("polyol".to_owned(), oh("100"));
    for (name, role, mass) in [
        ("polyol", Role::Polyol, "10"),
        ("iso", Role::Isocyanate, "3"),
        ("water", Role::Water, "1"),
    ] {
        slots.insert(
            name.into(),
            Slot::new(grade(name), role, "A", "mix").unwrap(),
        );
        amounts.insert(name.into(), q(mass));
    }
    for &(name, role, structured) in extra {
        let ingredient = if structured { pcm.clone() } else { grade(name) };
        slots.insert(
            name.into(),
            Slot::new(ingredient, role, "A", "mix").unwrap(),
        );
        amounts.insert(name.into(), q("2"));
        if let Some(value) = capsule_oh {
            hydroxyl.insert(name.into(), oh(value));
        } else {
            inactive.insert(name.into(), "declared fixed capsule or inert filler".into());
        }
    }
    let total = amounts
        .values()
        .try_fold(Rational::ZERO, |a, b| a.checked_add(*b))
        .unwrap();
    let spec = FormulationSpec::new(slots, amounts, RecipeBasis::MassGrams).unwrap();
    let binding = PuBinding {
        expected_formulation: spec.id().unwrap(),
        isocyanate_slot: "iso".into(),
        nco_content: NcoContent::new(QuantityInput::command(q("31"))).unwrap(),
        target_index: IsocyanateIndex::new(q("90")).unwrap(),
        hydroxyl,
        active_h: BTreeMap::new(),
        acids: BTreeMap::new(),
        acid_convention: AcidConvention::ExcludeDeclared,
        inactive,
        residual_water_g: Some(QuantityInput::command(q(residual))),
    };
    let bound = compile_bound_pu(&spec, total, &binding).unwrap();
    FoamGasSupport::from_bound(
        &bound,
        WaterReaction::ExhaustLimitingReagent,
        QuantityInput::command(Rational::ONE),
    )
    .unwrap()
}

#[test]
fn bound_capsule_or_plain_foam_uses_its_own_recipe_scale_and_share() {
    let one = [("capsule", Role::PcmCapsule, true)];
    for declared_oh in [None, Some("0")] {
        let gas = batch(&one, declared_oh, "0");
        let (slot, loaded) = FoamComposition::from_batch(&gas).unwrap();
        assert_eq!(slot, Some("capsule"));
        assert_eq!(loaded, FoamComposition::from_foam(&gas, "capsule").unwrap());
        assert!(FoamComposition::from_foam(&gas, "unrelated").is_err());
        assert_eq!(loaded.formulation_id(), gas.bound().formulation_id());
        assert_eq!(loaded.escaped_co2_mass_g(), gas.escaped_co2_mass_g());
        assert_eq!(loaded.feed_mass_g(), q("16"));
        assert_eq!(loaded.capsule_mass_g(), q("2"));
        assert_eq!(loaded.capsule_core_share(), interval("0.6", "0.8"));
        assert_eq!(
            loaded.marginals().unwrap().core_fraction,
            interval("3/40", "1/10")
        );
    }
    let plain_gas = batch(&[("filler", Role::Filler, false)], None, "0");
    let (slot, plain) = FoamComposition::from_batch(&plain_gas).unwrap();
    assert_eq!(slot, None);
    assert_eq!(plain.capsule_core_share(), interval("0", "0"));
    assert_eq!(
        plain.evaluate(q("0"), q("0")).unwrap().matrix_fraction,
        Rational::ONE
    );
    assert!(FoamComposition::from_foam(&plain_gas, "filler").is_err());
}

#[test]
fn inconsistent_capsule_bindings_refuse_before_a_fraction_is_issued() {
    let one = [("cap", Role::PcmCapsule, true)];
    let ambiguous = [
        ("cap", Role::PcmCapsule, true),
        ("other", Role::PcmCapsule, false),
    ];
    for gas in [
        batch(&ambiguous, None, "0"),
        batch(&[("opaque", Role::PcmCapsule, false)], None, "0"),
        batch(&[("filler", Role::Filler, true)], None, "0"),
        batch(&one, Some("4"), "0"),
        // Binding contains 1 g explicit and 14 g residual water, while the
        // 16 g batch contains 2 g of mass reserved for conserved capsules.
        batch(&one, None, "14"),
    ] {
        assert_eq!(
            FoamComposition::from_batch(&gas).unwrap_err().code,
            RefusalCode::CompositionEnclosure
        );
    }
}

#[test]
fn conserved_capsule_mass_is_unavailable_to_water_and_nco_groups() {
    let slots = [("cap", Role::PcmCapsule, true)];
    // 16 g feed, 2 g capsule, 1 g explicit water, 3 g grade at 31% NCO.
    // Water plus NCO exactly fill the available 14 g at 12.07 g residual.
    for residual in ["0", "0.01", "12.07"] {
        assert!(FoamComposition::from_batch(&batch(&slots, None, residual)).is_ok());
    }
    let gas = batch(&slots, None, "12.071");
    assert!(gas.bound().water_receipt().output.hi() < q("14"));
    let err = FoamComposition::from_batch(&gas).unwrap_err();
    assert_eq!(err.code, RefusalCode::CompositionEnclosure);
    assert!(err.reason.contains("available 14 g"));
}
