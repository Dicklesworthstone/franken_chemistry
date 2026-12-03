//! Integration tests for bound PU compilation, water-CO2 foam gas support,
//! final-after-CO2 composition, and core DSC PCM latent budgets (harmonized from `origin/main`).

use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_formulation::formulation::{LicenseTier, OpaqueGrade, Supplier};
use fchem_formulation::{
    AcidConvention, BasisDecl, CoreDscCard, CoupledMassFraction, DscBranch, DscMassBasis, DscScan,
    FoamComposition, FoamGasSupport, FormulationSpec, IngredientRef, IsocyanateIndex, MassState,
    NcoContent, OhNumber, PcmLatentBudget, PuBinding, QuantityInput, Role, Slot, SpecRevisionRef,
    WaterReaction, compile_bound_pu,
};
use fs_blake3::hash_bytes;
use std::collections::BTreeMap;

fn r(n: i128, d: i128) -> Rational {
    Rational::new(n, d).unwrap()
}

fn grade(name: &str) -> IngredientRef {
    let spec = SpecRevisionRef::new(
        hash_bytes(name.as_bytes()),
        "rev-1",
        LicenseTier::OpenRedistributable,
    )
    .unwrap();
    IngredientRef::OpaqueGrade(OpaqueGrade::new(Supplier::NOT_NAMED_BY_SPEC, name, spec).unwrap())
}

#[test]
fn bound_pu_foam_realized_composition_and_dsc_latent_budget_work_end_to_end() {
    let core = grade("paraffin-core");
    let shell = grade("mf-shell");
    let capsule = IngredientRef::pcm_subassembly(
        core.clone(),
        shell,
        RationalInterval::new(r(7, 10), r(8, 10)).unwrap(),
    )
    .unwrap();

    let slots = BTreeMap::from([
        (
            "polyol".into(),
            Slot::new(grade("ester-diol"), Role::Polyol, Some("A".into()), None).unwrap(),
        ),
        (
            "pcm".into(),
            Slot::new(capsule, Role::PcmCapsule, Some("A".into()), None).unwrap(),
        ),
        (
            "water".into(),
            Slot::new(grade("process-water"), Role::Water, Some("A".into()), None).unwrap(),
        ),
        (
            "iso".into(),
            Slot::new(grade("pmdi"), Role::Isocyanate, Some("B".into()), None).unwrap(),
        ),
    ]);
    let amounts = BTreeMap::from([
        ("polyol".into(), r(60, 1)),
        ("pcm".into(), r(30, 1)),
        ("water".into(), r(1, 1)),
        ("iso".into(), r(9, 1)),
    ]);

    let spec = FormulationSpec::from_amounts(slots, amounts, BasisDecl::MassGrams).unwrap();
    let form_id = spec.id();

    let binding = PuBinding {
        expected_formulation: form_id,
        isocyanate_slot: "iso".into(),
        nco_content: NcoContent::new(
            QuantityInput::illustrative(RationalInterval::point(r(31, 1)), "pmdi-datasheet")
                .unwrap(),
        )
        .unwrap(),
        target_index: IsocyanateIndex::new(r(105, 1)).unwrap(),
        hydroxyl: BTreeMap::from([(
            "polyol".into(),
            OhNumber::new(
                QuantityInput::illustrative(RationalInterval::point(r(112, 1)), "polyol-datasheet")
                    .unwrap(),
            )
            .unwrap(),
        )]),
        active_h: BTreeMap::new(),
        acids: BTreeMap::new(),
        acid_convention: AcidConvention::CountActiveHydrogen,
        inactive: BTreeMap::from([("pcm".into(), "encapsulated inert PCM capsule".into())]),
        residual_water_g: Some(QuantityInput::command(Rational::ZERO)),
    };

    let bound = compile_bound_pu(&spec, r(100, 1), &binding).unwrap();
    assert!(!bound.admitted());
    let gas = FoamGasSupport::from_bound(
        &bound,
        WaterReaction::ExhaustLimitingReagent,
        QuantityInput::illustrative(
            RationalInterval::new(r(1, 5), r(2, 5)).unwrap(),
            "retention-box",
        )
        .unwrap(),
    )
    .unwrap();
    assert!(!gas.admitted());

    let (cap_name, comp) = FoamComposition::from_batch(&gas).unwrap();
    assert_eq!(cap_name, Some("pcm"));
    let marginals = comp.marginals().unwrap();
    assert!(marginals.capsule_fraction.lo() >= r(3, 10));

    let dsc = CoreDscCard::new(
        core,
        SpecRevisionRef::new(
            hash_bytes(b"dsc-scan-1"),
            "dsc-rev-1",
            LicenseTier::OpenRedistributable,
        )
        .unwrap(),
        QuantityInput::measured(
            RationalInterval::new(r(180, 1), r(190, 1)).unwrap(),
            "dsc-lab-1",
        )
        .unwrap(),
        DscMassBasis::Core,
        DscScan {
            branch: DscBranch::Melting,
            scan_rate_k_per_min: r(10, 1),
            cycle_index: 1,
            thermal_history: "second heating scan".into(),
        },
    )
    .unwrap();
    let budget = PcmLatentBudget::from_foam(&gas, "pcm", dsc).unwrap();
    let encl = budget.enclosure().unwrap();
    // 30g * [0.7, 0.8] * [180, 190] = [3780, 4560] J
    assert_eq!(encl.total_batch_j.lo(), r(3780, 1));
    assert_eq!(encl.total_batch_j.hi(), r(4560, 1));

    // Coupled fraction segment sanity
    let seg = CoupledMassFraction::new(
        MassState {
            carrier_mass: r(30, 1),
            payload_share: r(7, 10),
            basis_mass: r(100, 1),
        },
        MassState {
            carrier_mass: r(30, 1),
            payload_share: r(8, 10),
            basis_mass: r(98, 1),
        },
    )
    .unwrap();
    assert!(seg.enclose(8).unwrap().bounds.lo() == r(21, 100));

    // Negative test: DSC card not on Core mass basis refuses
    assert!(
        CoreDscCard::new(
            grade("paraffin-core"),
            SpecRevisionRef::new(
                hash_bytes(b"dsc-scan-2"),
                "dsc-rev-1",
                LicenseTier::OpenRedistributable,
            )
            .unwrap(),
            QuantityInput::measured(RationalInterval::point(r(100, 1)), "dsc-lab-1").unwrap(),
            DscMassBasis::FinalArticle,
            DscScan {
                branch: DscBranch::Melting,
                scan_rate_k_per_min: r(10, 1),
                cycle_index: 1,
                thermal_history: "first heating".into(),
            },
        )
        .unwrap_err()
        .code
            == RefusalCode::CompositionUnclosed
    );
}
