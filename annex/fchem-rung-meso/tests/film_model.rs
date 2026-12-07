//! Physical-domain and uncertainty controls for the finite-film model.

use std::collections::BTreeMap;

use fchem_claim::slot::{AxisId, ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame};
use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::film_migration::{
    BulkProfile, ExternalFilmBin, FilmBoundary, FilmGeometry, FilmProblem, FilmReservoir,
    FilmSelection, SelectedCoefficient,
};
use fchem_rung_meso::migration::{
    ConstantDiffusion, Face, FixedDomain, MobileOrigin, MobileSpecies, MobileSpeciesInventory,
};

fn q(value: &str) -> Rational {
    value.parse().unwrap()
}

fn bounds(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(q(lo), q(hi)).unwrap()
}

fn sourced(lo: &str, hi: &str) -> QuantityInput {
    QuantityInput::illustrative(bounds(lo, hi), "synthetic physical support").unwrap()
}

fn diffusion(maximum_concentration: &str) -> ConstantDiffusion {
    let spec = DiffusionSpec::new(
        DiffusionKind::FickMutual,
        FluxFrame::Polymer,
        ConcentrationBasis::MassPerCurrentVolume,
        ["T", "c", "state"]
            .map(|axis| AxisId::new(axis).unwrap())
            .to_vec(),
    )
    .unwrap();
    ConstantDiffusion::new(
        spec,
        sourced("0", "2"),
        bounds("290", "310"),
        bounds("0", maximum_concentration),
        "cured-film".into(),
        "synthetic constant mutual-D model throughout the declared region".into(),
    )
    .unwrap()
}

fn kinematics() -> FixedDomain {
    FixedDomain::new(
        q("1"),
        bounds("0.99", "1.01"),
        q("0.02"),
        "synthetic bounded volume history".into(),
    )
    .unwrap()
}

fn geometry() -> FilmGeometry {
    FilmGeometry::new(
        q("1"),
        q("1"),
        4,
        q("300"),
        "cured-film".into(),
        kinematics(),
        "unit-volume model fixture".into(),
    )
    .unwrap()
}

fn sealed() -> FilmBoundary {
    FilmBoundary::Sealed {
        source: "impermeable-face assumption".into(),
    }
}

fn coefficient(value: &str) -> SelectedCoefficient {
    SelectedCoefficient::new(
        sourced(value, value),
        q(value),
        "explicit synthetic point realization".into(),
    )
    .unwrap()
}

fn reservoir(mass: &str, volume: &str, partition: &str) -> FilmBoundary {
    FilmBoundary::Partition {
        reservoir: FilmReservoir::ExternalMedium,
        volume_m3: q(volume),
        initial_mass_kg: q(mass),
        partition: coefficient(partition),
        transfer_m_s: coefficient("1"),
        source: "finite well-mixed external medium".into(),
    }
}

fn selection(mass: &str) -> FilmSelection {
    FilmSelection {
        profile: BulkProfile::Uniform(q(mass)),
        diffusivity_m2_s: q("1"),
        gamma: sourced("0.5", "2"),
        substrate: sealed(),
        top: sealed(),
        source: "explicit joint realization, not a propagated uncertainty bound".into(),
    }
}

fn inventory() -> MobileSpeciesInventory {
    let bins = ["a", "b"]
        .map(|id| {
            MobileSpecies::new(
                id,
                MobileOrigin::ChemicalSol,
                bounds("1", "3"),
                diffusion("100"),
                "named nonreacting constituent bin",
                "no reactions or binding over this transient",
            )
            .unwrap()
        })
        .to_vec();
    MobileSpeciesInventory::new(q("10"), bounds("4", "4"), bins, "coupled sol inventory").unwrap()
}

fn empty_inventory() -> MobileSpeciesInventory {
    MobileSpeciesInventory::new(
        q("10"),
        bounds("0", "0"),
        vec![],
        "initially migrant-free film",
    )
    .unwrap()
}

fn selections(a: &str, b: &str) -> BTreeMap<String, FilmSelection> {
    [("a".into(), selection(a)), ("b".into(), selection(b))].into()
}

fn external(face: Option<Face>) -> ExternalFilmBin {
    let mut selected = selection("0");
    match face {
        Some(Face::Substrate) => selected.substrate = reservoir("1", "0.5", "2"),
        _ => selected.top = reservoir("1", "0.5", "2"),
    }
    ExternalFilmBin {
        id: "incoming-cleaner".into(),
        diffusion: diffusion("1"),
        selection: selected,
        intake_face: face,
        bin_assumption: "synthetic external nonreacting species".into(),
        nonreacting_source: "no booked reaction over this exposure".into(),
    }
}

#[test]
fn feasible_joint_realization_keeps_original_mass_and_coefficient_supports() {
    let input = inventory();
    let mut selected = selections("1", "3");
    selected.get_mut("a").unwrap().top = FilmBoundary::Partition {
        reservoir: FilmReservoir::Surface,
        volume_m3: q("1"),
        initial_mass_kg: q("0"),
        partition: SelectedCoefficient::new(
            sourced("1", "3"),
            q("2"),
            "explicit partition realization".into(),
        )
        .unwrap(),
        transfer_m_s: coefficient("1"),
        source: "empty surface reservoir".into(),
    };
    let problem =
        FilmProblem::from_inventory(&input, geometry(), selected.clone(), vec![]).unwrap();
    assert_eq!(problem.inventory(), &input);
    assert_eq!(problem.selections(), &selected);
    assert!(!problem.admitted());
    assert_eq!(problem.species()[0].profile_masses_kg(), &[q("0.25"); 4]);
    assert_eq!(problem.species()[1].profile_masses_kg(), &[q("0.75"); 4]);
    assert_eq!(
        problem.species()[0].diffusion().d_m2_s().bounds(),
        bounds("0", "2")
    );
    assert_eq!(
        problem.species()[0].selection().gamma.bounds(),
        bounds("0.5", "2")
    );
    assert_eq!(problem.geometry().volume_m3(), q("1"));
    assert_eq!(problem.geometry().cell_width_m(), q("0.25"));
    assert_eq!(problem.geometry().cell_volume_m3(), q("0.25"));
    assert_eq!(problem.geometry().kinematics(), &kinematics());
    assert!(!problem.species()[0].is_external_source_only());
}

#[test]
fn individually_feasible_marginal_masses_cannot_violate_the_coupled_sol_total() {
    // Every 3 kg endpoint belongs to its marginal support, but the simultaneous
    // 6 kg realization does not belong to the original 4 kg chemical inventory.
    for selected in [
        selections("3", "3"),
        selections("1", "1"),
        selections("0", "4"),
    ] {
        assert_eq!(
            FilmProblem::from_inventory(&inventory(), geometry(), selected, vec![])
                .unwrap_err()
                .code,
            RefusalCode::SourceUnresolved
        );
    }
}

#[test]
fn every_inventory_bin_requires_an_explicit_selection_without_extra_names() {
    for selected in [
        BTreeMap::new(),
        [("a".into(), selection("2"))].into(),
        [
            ("a".into(), selection("2")),
            ("b".into(), selection("2")),
            ("unknown".into(), selection("0")),
        ]
        .into(),
    ] {
        assert_eq!(
            FilmProblem::from_inventory(&inventory(), geometry(), selected, vec![])
                .unwrap_err()
                .code,
            RefusalCode::SourceUnresolved
        );
    }
}

#[test]
fn explicit_zero_diffusivity_is_retained_without_inventing_a_midpoint() {
    let mut selected = selections("2", "2");
    selected.get_mut("a").unwrap().diffusivity_m2_s = q("0");
    let problem = FilmProblem::from_inventory(&inventory(), geometry(), selected, vec![]).unwrap();
    assert_eq!(problem.species()[0].selection().diffusivity_m2_s, q("0"));
    for invalid in ["-0.1", "2.1"] {
        let mut selected = selections("2", "2");
        selected.get_mut("a").unwrap().diffusivity_m2_s = q(invalid);
        assert_eq!(
            FilmProblem::from_inventory(&inventory(), geometry(), selected, vec![])
                .unwrap_err()
                .code,
            RefusalCode::SourceUnresolved
        );
    }
}

#[test]
fn gamma_support_must_establish_stability_without_hiding_an_unstable_endpoint() {
    for gamma in [sourced("-1", "1"), sourced("0", "1"), sourced("0", "0")] {
        let mut selected = selections("2", "2");
        selected.get_mut("a").unwrap().gamma = gamma;
        assert_eq!(
            FilmProblem::from_inventory(&inventory(), geometry(), selected, vec![])
                .unwrap_err()
                .code,
            RefusalCode::SpinodalUnregularized
        );
    }
    let mut selected = selections("2", "2");
    selected.get_mut("a").unwrap().gamma = QuantityInput::command(q("1"));
    assert_eq!(
        FilmProblem::from_inventory(&inventory(), geometry(), selected, vec![])
            .unwrap_err()
            .code,
        RefusalCode::SourceUnresolved
    );
}

#[test]
fn source_only_ingress_preserves_a_genuinely_empty_film_at_either_face() {
    for face in [Face::Top, Face::Substrate] {
        let incoming = external(Some(face));
        let problem = FilmProblem::from_inventory(
            &empty_inventory(),
            geometry(),
            BTreeMap::new(),
            vec![incoming.clone()],
        )
        .unwrap();
        assert!(problem.inventory().species().is_empty());
        assert_eq!(problem.external(), &[incoming]);
        assert_eq!(problem.species()[0].profile_masses_kg(), &[q("0"); 4]);
        assert_eq!(
            problem.species()[0].origin(),
            MobileOrigin::External { face }
        );
        assert!(problem.species()[0].is_external_source_only());
        // c_res/K = (1 kg / 0.5 m³) / 2 = 1 kg/m³. This is exactly
        // the declared diffusion-domain endpoint, not an inward-rounded test.
        assert_eq!(problem.species()[0].maximum_concentration_kg_m3(), q("1"));
    }
}

#[test]
fn external_source_face_and_initial_locations_must_be_resolved() {
    let mut wrong_face = external(Some(Face::Top));
    wrong_face.intake_face = Some(Face::Substrate);
    let mut nonempty_bulk = external(Some(Face::Top));
    nonempty_bulk.selection.profile = BulkProfile::Uniform(q("0.1"));
    let mut both_sources = external(Some(Face::Top));
    both_sources.selection.substrate = reservoir("1", "0.5", "2");
    let mut absent_source = external(Some(Face::Top));
    absent_source.selection.top = sealed();
    for incoming in [
        external(None),
        wrong_face,
        nonempty_bulk,
        both_sources,
        absent_source,
    ] {
        assert_eq!(
            FilmProblem::from_inventory(
                &empty_inventory(),
                geometry(),
                BTreeMap::new(),
                vec![incoming],
            )
            .unwrap_err()
            .code,
            RefusalCode::SourceUnresolved
        );
    }
}

#[test]
fn incoming_reservoir_domain_is_checked_even_when_initial_bulk_concentration_is_zero() {
    let mut incoming = external(Some(Face::Top));
    incoming.selection.top = reservoir("1", "0.5", "0.5");
    assert_eq!(
        FilmProblem::from_inventory(
            &empty_inventory(),
            geometry(),
            BTreeMap::new(),
            vec![incoming],
        )
        .unwrap_err()
        .code,
        RefusalCode::NetworkDomain
    );
}

#[test]
fn nonuniform_profile_uses_cell_average_concentrations_and_exact_total_mass() {
    let mut selected = selections("2", "2");
    selected.get_mut("a").unwrap().profile =
        BulkProfile::Cells(["0.2", "0.4", "0.6", "0.8"].map(q).to_vec());
    let problem = FilmProblem::from_inventory(&inventory(), geometry(), selected, vec![]).unwrap();
    assert_eq!(problem.species()[0].maximum_concentration_kg_m3(), q("3.2"));

    let bin = MobileSpecies::new(
        "peak",
        MobileOrigin::Additive,
        bounds("1", "1"),
        diffusion("2"),
        "localized initial additive",
        "nonreacting",
    )
    .unwrap();
    let input =
        MobileSpeciesInventory::new(q("10"), bounds("0", "0"), vec![bin], "localized").unwrap();
    let mut peak = selection("1");
    peak.profile = BulkProfile::Cells(["1", "0", "0", "0"].map(q).to_vec());
    // Mean concentration is 1 kg/m³, but the first cell has 4 kg/m³.
    assert_eq!(
        FilmProblem::from_inventory(&input, geometry(), [("peak".into(), peak)].into(), vec![])
            .unwrap_err()
            .code,
        RefusalCode::NetworkDomain
    );
}

#[test]
fn initial_profiles_reject_negative_amounts_and_shape_mismatches_without_clipping() {
    for profile in [
        BulkProfile::Uniform(q("-1")),
        BulkProfile::Cells(vec![q("1"); 3]),
        BulkProfile::Cells(["1", "1", "1", "-1"].map(q).to_vec()),
    ] {
        assert_eq!(
            profile.resolve(4).unwrap_err().code,
            RefusalCode::NetworkDomain
        );
    }
    let overflowing = BulkProfile::Cells(vec![Rational::integer(i128::MAX); 2]);
    assert_eq!(
        overflowing.resolve(2).unwrap_err().code,
        RefusalCode::Overflow
    );
}

#[test]
fn physical_coefficient_support_and_realization_are_both_retained_and_validated() {
    let input = sourced("1", "3").with_nominal(q("1")).unwrap();
    let chosen =
        SelectedCoefficient::new(input.clone(), q("2"), "separate scenario".into()).unwrap();
    assert_eq!(chosen.support(), &input);
    assert_eq!(chosen.support().nominal(), Some(q("1")));
    assert_eq!(chosen.selected(), q("2"));
    for (support, value) in [
        (QuantityInput::command(q("1")), "1"),
        (sourced("0", "2"), "1"),
        (sourced("-1", "2"), "1"),
        (sourced("1", "2"), "0"),
        (sourced("1", "2"), "3"),
    ] {
        assert_eq!(
            SelectedCoefficient::new(support, q(value), "explicit selection".into())
                .unwrap_err()
                .code,
            RefusalCode::NetworkDomain
        );
    }
}

#[test]
fn public_boundary_variants_are_validated_at_problem_construction() {
    let invalid = [
        (reservoir("0", "0", "1"), RefusalCode::NetworkDomain),
        (reservoir("-1", "1", "1"), RefusalCode::NetworkDomain),
        (
            FilmBoundary::PerfectSink {
                reservoir: FilmReservoir::Vapour,
                source: "".into(),
            },
            RefusalCode::SourceUnresolved,
        ),
    ];
    for (boundary, expected) in invalid {
        let mut selected = selections("2", "2");
        selected.get_mut("a").unwrap().top = boundary;
        assert_eq!(
            FilmProblem::from_inventory(&inventory(), geometry(), selected, vec![])
                .unwrap_err()
                .code,
            expected
        );
    }
}

#[test]
fn exact_zero_after_sol_total_projection_is_kept_and_requires_a_selection() {
    let bin = MobileSpecies::new(
        "absent-sol",
        MobileOrigin::ChemicalSol,
        bounds("0", "1"),
        diffusion("0"),
        "potential chemical sol bin",
        "nonreacting",
    )
    .unwrap();
    let input =
        MobileSpeciesInventory::new(q("10"), bounds("0", "0"), vec![bin], "zero sol").unwrap();
    let problem = FilmProblem::from_inventory(
        &input,
        geometry(),
        [("absent-sol".into(), selection("0"))].into(),
        vec![],
    )
    .unwrap();
    assert_eq!(problem.species()[0].profile_masses_kg(), &[q("0"); 4]);
    assert_eq!(problem.species()[0].maximum_concentration_kg_m3(), q("0"));
    assert!(FilmProblem::from_inventory(&input, geometry(), BTreeMap::new(), vec![]).is_err());
}

#[test]
fn geometry_caps_and_checked_exact_volume_refuse_invalid_model_sizes() {
    for cells in [0, 1, 257, usize::MAX] {
        assert_eq!(
            FilmGeometry::new(
                q("1"),
                q("1"),
                cells,
                q("300"),
                "cured-film".into(),
                kinematics(),
                "fixture".into()
            )
            .unwrap_err()
            .code,
            RefusalCode::NetworkDomain
        );
    }
    assert_eq!(
        FilmGeometry::new(
            Rational::integer(i128::MAX),
            q("2"),
            4,
            q("300"),
            "cured-film".into(),
            kinematics(),
            "unrepresentable exact volume".into(),
        )
        .unwrap_err()
        .code,
        RefusalCode::Overflow
    );
}

#[test]
fn source_only_bins_share_the_same_unique_species_and_work_budget() {
    let mut duplicate = external(Some(Face::Top));
    duplicate.id = "a".into();
    assert_eq!(
        FilmProblem::from_inventory(
            &inventory(),
            geometry(),
            selections("2", "2"),
            vec![duplicate]
        )
        .unwrap_err()
        .code,
        RefusalCode::SourceUnresolved
    );
    let too_many = (0..65)
        .map(|index| {
            let mut incoming = external(Some(Face::Top));
            incoming.id = format!("incoming-{index}");
            incoming
        })
        .collect();
    assert_eq!(
        FilmProblem::from_inventory(&empty_inventory(), geometry(), BTreeMap::new(), too_many)
            .unwrap_err()
            .code,
        RefusalCode::NetworkDomain
    );
}
