//! Complete recipe -> selected network -> assumed mobile bins -> early-time sink.

use std::collections::BTreeMap;

use fchem_claim::slot::{AxisId, ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame};
use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_formulation::recipe::RecipePuContext;
use fchem_formulation::{QuantityInput, RecipeDecl};
use fchem_rung_meso::migration::accumulation::{SinkExperiment, accumulate};
use fchem_rung_meso::migration::inventory::{Face, MobileOrigin, MobileSpecies};
use fchem_rung_meso::migration::network::{NetworkMobileAssignment, NetworkMobileInventory};
use fchem_rung_meso::migration::{ConstantDiffusion, FixedDomain};
use fchem_rung_network::bound::{
    BoundNetwork, FunctionalityProfile, NetworkBinding, WaterNetworkModel, compile_bound_network,
};
use fchem_rung_network::{
    NetworkSolution, RandomBondScission, ScissionSolution, solve, solve_scission,
};

const COATING: &str =
    include_str!("../../../crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml");

fn r(value: &str) -> Rational {
    value.parse().unwrap()
}

fn bounds(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(r(lo), r(hi)).unwrap()
}

fn fixture(conversion_lo: &str, conversion_hi: &str) -> (BoundNetwork, NetworkSolution) {
    let recipe = RecipeDecl::from_toml(COATING).unwrap();
    let pu = recipe
        .bind_pu(&RecipePuContext {
            batch_mass_g: None,
            residual_water_g: QuantityInput::illustrative(
                bounds("0", "0"),
                "zero additional residual moisture premise",
            )
            .unwrap(),
            inactive: ["solvent", "catalyst"]
                .into_iter()
                .map(|name| (name.into(), "no participating sites in this model".into()))
                .collect(),
        })
        .unwrap();
    let bound = compile_bound_network(
        pu.bound(),
        &NetworkBinding {
            functionality: [("polyester_diol", 2), ("triol", 3), ("hdi_trimer", 3)]
                .into_iter()
                .map(|(name, f)| {
                    (
                        name.into(),
                        FunctionalityProfile::uniform(f, "illustrative supplier population")
                            .unwrap(),
                    )
                })
                .collect(),
            selected_equivalents: [
                ("polyester_diol".into(), r("32/229")),
                ("triol".into(), r("660/11221")),
                ("hdi_trimer".into(), r("2074197/9626015")),
            ]
            .into(),
            residual_water_by_slot_g: BTreeMap::new(),
            water_model: Some(WaterNetworkModel::BifunctionalLinker),
            conversion_a: QuantityInput::illustrative(
                bounds(conversion_lo, conversion_hi),
                "declared conversion support",
            )
            .unwrap(),
        },
    )
    .unwrap();
    let solution = solve(bound.input()).unwrap();
    (bound, solution)
}

fn diffusion(value: &str) -> ConstantDiffusion {
    ConstantDiffusion::new(
        DiffusionSpec::new(
            DiffusionKind::FickMutual,
            FluxFrame::Polymer,
            ConcentrationBasis::MassPerCurrentVolume,
            ["T", "c", "state"]
                .into_iter()
                .map(|axis| AxisId::new(axis).unwrap())
                .collect(),
        )
        .unwrap(),
        QuantityInput::illustrative(bounds(value, value), "synthetic mutual diffusivity").unwrap(),
        bounds("290", "310"),
        bounds("0", "10000"),
        "specified cured state".into(),
        "assumed constant on this concentration and state support".into(),
    )
    .unwrap()
}

fn assignments(solution: &NetworkSolution) -> BTreeMap<String, NetworkMobileAssignment> {
    solution
        .species_sol()
        .keys()
        .enumerate()
        .map(|(index, name)| {
            (
                name.clone(),
                NetworkMobileAssignment::new(
                    format!("assumed-bin-{index}"),
                    diffusion(if index % 2 == 0 {
                        "1/10000000000000"
                    } else {
                        "1/1000000000000000"
                    }),
                    format!("precursor attribution {name}; independent transport pseudobin is assumed, not inferred from soluble fragment chemistry"),
                    "no booked reaction or stoichiometric binding after the selected state",
                )
                .unwrap(),
            )
        })
        .collect()
}

fn film_mass(bound: &BoundNetwork) -> Rational {
    bound.pu().batch_mass_g().checked_div(r("1000")).unwrap()
}

fn damaged(bound: &BoundNetwork, lo: &str, hi: &str) -> ScissionSolution {
    solve_scission(
        bound.input(),
        &RandomBondScission::uniform_independent_ab(
            QuantityInput::illustrative(bounds(lo, hi), "independently declared bond loss")
                .unwrap(),
        )
        .unwrap(),
    )
    .unwrap()
}

fn addon() -> MobileSpecies {
    MobileSpecies::new(
        "declared-additive",
        MobileOrigin::Additive,
        bounds("1/100", "1/100"),
        diffusion("1/1000000000000000"),
        "a separately declared inert additive bin",
        "no booked reactions",
    )
    .unwrap()
}

#[test]
fn participating_mass_scales_sol_shares_while_additive_and_recipe_evidence_stay_separate() {
    let (bound, solution) = fixture("0", "0");
    let assignment = assignments(&solution);
    let bridge = NetworkMobileInventory::from_network(
        &bound,
        &solution,
        film_mass(&bound),
        assignment.clone(),
        vec![addon()],
        "network precursor mass attribution with explicit transport-bin premises",
    )
    .unwrap();
    assert_eq!(bridge.bound(), &bound);
    assert_eq!(bridge.solution(), &solution);
    assert_eq!(bridge.assignments(), &assignment);
    assert_eq!(bridge.declared_non_sol(), &[addon()]);
    assert_eq!(bridge.bound().excluded_mass_g()["solvent"], r("40"));
    assert_eq!(
        bridge.inventory().species().len(),
        solution.species_sol().len() + 1
    );
    let participating_kg = solution.total_mass_g().checked_div(r("1000")).unwrap();
    assert!(
        bridge
            .inventory()
            .chemical_sol_mass_kg()
            .contains(participating_kg)
    );
    assert_eq!(
        bridge.inventory().chemical_sol_mass_kg().hi(),
        participating_kg
    );
    let sol_fraction = bridge.inventory().chemical_sol_fraction().unwrap();
    assert_eq!(
        sol_fraction.hi(),
        participating_kg.checked_div(film_mass(&bound)).unwrap()
    );
    assert!(sol_fraction.hi() < Rational::ONE);
    for precursor in bound.input().a().iter().chain(bound.input().b()) {
        let bin = bridge
            .inventory()
            .species()
            .iter()
            .find(|bin| bin.id() == assignment[precursor.name()].bin_id())
            .unwrap();
        let mass = precursor.mass_g().checked_div(r("1000")).unwrap();
        // Below gel all participating precursor mass is sol in this model.
        assert!(bin.bulk_mass_kg().contains(mass));
        assert_eq!(bin.bulk_mass_kg().hi(), mass);
        assert_eq!(bin.origin(), MobileOrigin::ChemicalSol);
    }
    assert!(bridge.assignments().contains_key("participating-water"));
    assert!(bridge.correlation_status().contains("outer relaxation"));
    assert_eq!(bridge.model_status(), "Estimated");
    assert!(!bridge.admitted());
}

#[test]
fn a_conversion_range_keeps_network_support_and_never_selects_a_midpoint() {
    let (bound, solution) = fixture("0.95", "1");
    let bridge = NetworkMobileInventory::from_network(
        &bound,
        &solution,
        film_mass(&bound),
        assignments(&solution),
        vec![],
        "bounded precursor-attribution model",
    )
    .unwrap();
    assert_eq!(bridge.solution().conversion_a(), bounds("0.95", "1"));
    assert!(bridge.inventory().is_underidentified());
    assert!(
        bridge.inventory().chemical_sol_mass_kg().lo()
            < bridge.inventory().chemical_sol_mass_kg().hi()
    );
    for bin in bridge.inventory().species() {
        assert!(bin.bulk_mass_kg().lo() <= bin.bulk_mass_kg().hi());
        assert!(bin.bin_assumption().contains("pseudobin"));
    }
}

#[test]
fn source_solution_must_match_the_retained_network_binding() {
    let (bound, _) = fixture("0.95", "1");
    let (_, other_solution) = fixture("0", "0");
    let error = NetworkMobileInventory::from_network(
        &bound,
        &other_solution,
        film_mass(&bound),
        assignments(&other_solution),
        vec![],
        "mismatched state",
    )
    .unwrap_err();
    assert_eq!(error.code, RefusalCode::SourceUnresolved);
    assert!(error.reason.contains("does not belong"));
}

#[test]
fn every_population_needs_an_assignment_and_extra_keys_refuse() {
    let (bound, solution) = fixture("0.95", "1");
    let complete = assignments(&solution);
    let mut missing = complete.clone();
    missing.remove("participating-water");
    let mut extra = complete.clone();
    extra.insert(
        "invented species".into(),
        complete.values().next().unwrap().clone(),
    );
    for assignment in [missing, extra] {
        let error = NetworkMobileInventory::from_network(
            &bound,
            &solution,
            film_mass(&bound),
            assignment,
            vec![],
            "incomplete assignments",
        )
        .unwrap_err();
        assert_eq!(error.code, RefusalCode::SourceUnresolved);
        assert!(error.reason.contains("exactly one explicit"));
    }
}

#[test]
fn duplicate_bin_names_or_chemical_sol_supplements_cannot_hide_mass_identity() {
    let (bound, solution) = fixture("0.95", "1");
    let mut duplicate = assignments(&solution);
    let first = duplicate.values().next().unwrap().clone();
    for assignment in duplicate.values_mut() {
        *assignment = first.clone();
    }
    assert!(
        NetworkMobileInventory::from_network(
            &bound,
            &solution,
            film_mass(&bound),
            duplicate,
            vec![],
            "duplicate bins",
        )
        .is_err()
    );
    let chemical = MobileSpecies::new(
        "unaccounted-chemical-sol",
        MobileOrigin::ChemicalSol,
        bounds("1/100", "1/100"),
        diffusion("1/10000000000000"),
        "unaccounted separate chemical bin",
        "no reactions",
    )
    .unwrap();
    let error = NetworkMobileInventory::from_network(
        &bound,
        &solution,
        film_mass(&bound),
        assignments(&solution),
        vec![chemical],
        "extra chemical mass",
    )
    .unwrap_err();
    assert_eq!(error.code, RefusalCode::SourceUnresolved);
    assert!(error.reason.contains("separate from the network"));
}

#[test]
fn a_smaller_film_cannot_discard_conserved_precursor_mass_to_scale_an_aliquot() {
    let (bound, solution) = fixture("0.95", "1");
    let smaller = solution.total_mass_g().checked_div(r("2000")).unwrap();
    let error = NetworkMobileInventory::from_network(
        &bound,
        &solution,
        smaller,
        assignments(&solution),
        vec![],
        "unscaled batch as aliquot",
    )
    .unwrap_err();
    assert_eq!(error.code, RefusalCode::SourceUnresolved);
    assert!(error.reason.contains("scale the original recipe"));
}

#[test]
fn conserved_gel_mass_is_not_spare_film_capacity_for_declared_additives() {
    let (bound, solution) = fixture("0.95", "1");
    let participating_kg = solution.total_mass_g().checked_div(r("1000")).unwrap();
    // The mobile-only inventory would fit, but network gel is still present.
    assert!(
        solution.sol_fraction().hi() * as_f64(participating_kg) + 0.05 < as_f64(film_mass(&bound))
    );
    let too_much = MobileSpecies::new(
        "too-much-additive",
        MobileOrigin::Additive,
        bounds("1/20", "1/20"),
        diffusion("1/1000000000000000"),
        "declared inert additive",
        "no reactions",
    )
    .unwrap();
    let error = NetworkMobileInventory::from_network(
        &bound,
        &solution,
        film_mass(&bound),
        assignments(&solution),
        vec![too_much],
        "gel plus excessive additive",
    )
    .unwrap_err();
    assert_eq!(error.code, RefusalCode::SourceUnresolved);
    assert!(error.reason.contains("gel mass"));
}

fn as_f64(value: Rational) -> f64 {
    value.numerator() as f64 / value.denominator() as f64
}

#[test]
fn recipe_network_bins_reach_the_sink_with_the_per_bin_diffusivities() {
    let (bound, solution) = fixture("0", "0");
    let assignment = assignments(&solution);
    let bridge = NetworkMobileInventory::from_network(
        &bound,
        &solution,
        film_mass(&bound),
        assignment.clone(),
        vec![addon()],
        "illustrative recipe to migration workflow",
    )
    .unwrap();
    let experiment = SinkExperiment::new(
        r("1"),
        r("1/1000"),
        r("300"),
        "specified cured state".into(),
        Face::Top,
        r("1/100"),
        FixedDomain::new(
            r("1"),
            bounds("1", "1"),
            r("0"),
            "fixed-domain premise".into(),
        )
        .unwrap(),
        "one perfect top-surface sink, early-time premise".into(),
    )
    .unwrap();
    let result = accumulate(bridge.inventory(), &experiment, r("100")).unwrap();
    let factor = |d: Rational| 2.0 * (as_f64(d) * 100.0 / std::f64::consts::PI).sqrt() / 0.001;
    let mut expected = 0.01 * factor(r("1/1000000000000000"));
    for precursor in bound.input().a().iter().chain(bound.input().b()) {
        let d = assignment[precursor.name()]
            .diffusion()
            .d_m2_s()
            .bounds()
            .lo();
        expected += as_f64(precursor.mass_g()) / 1000.0 * factor(d);
    }
    assert!(
        result.transferred_mass_kg().contains(expected),
        "{:?} / {expected}",
        result.transferred_mass_kg()
    );
    assert_eq!(result.inventory(), bridge.inventory());
    assert_eq!(result.species().len(), bridge.inventory().species().len());
    assert!(!result.admitted());
}

#[test]
fn zero_scission_preserves_inventory_while_retaining_the_original_and_damage_sources() {
    let (bound, solution) = fixture("0.95", "1");
    let original = NetworkMobileInventory::from_network(
        &bound,
        &solution,
        film_mass(&bound),
        assignments(&solution),
        vec![addon()],
        "same physical inventory source",
    )
    .unwrap();
    let scission = damaged(&bound, "0", "0");
    let unchanged = NetworkMobileInventory::from_scission(
        &bound,
        &scission,
        film_mass(&bound),
        assignments(&solution),
        vec![addon()],
        "same physical inventory source",
    )
    .unwrap();
    assert!(original.scission().is_none());
    assert_eq!(unchanged.scission(), Some(&scission));
    assert_eq!(unchanged.bound(), original.bound());
    assert_eq!(unchanged.inventory(), original.inventory());
    assert_eq!(unchanged.assignments(), original.assignments());
    assert_eq!(unchanged.declared_non_sol(), original.declared_non_sol());
    assert_eq!(unchanged.solution(), scission.surviving_network());
    assert_eq!(scission.initial(), bound.input());
    assert_eq!(
        scission.initial().conversion_a().source(),
        "declared conversion support"
    );
    assert_eq!(
        scission.scission().fraction().source(),
        "independently declared bond loss"
    );
}

#[test]
fn complete_scission_releases_all_original_precursor_mass_without_diluting_the_basis() {
    let (bound, solution) = fixture("0.95", "1");
    let scission = damaged(&bound, "1", "1");
    let assignment = assignments(&solution);
    let released = NetworkMobileInventory::from_scission(
        &bound,
        &scission,
        film_mass(&bound),
        assignment.clone(),
        vec![addon()],
        "all bonds deleted; every original precursor retained",
    )
    .unwrap();
    let participating = bound.input().total_mass_g().checked_div(r("1000")).unwrap();
    assert!(
        released
            .inventory()
            .chemical_sol_mass_kg()
            .contains(participating)
    );
    assert_eq!(
        released.inventory().chemical_sol_mass_kg().hi(),
        participating
    );
    assert_eq!(released.inventory().film_mass_kg(), film_mass(&bound));
    assert_eq!(released.bound().pu(), bound.pu());
    assert_eq!(released.bound().excluded_mass_g(), bound.excluded_mass_g());
    assert_eq!(released.declared_non_sol(), &[addon()]);
    let mut original_mass = Rational::ZERO;
    for precursor in bound.input().a().iter().chain(bound.input().b()) {
        let mass = precursor.mass_g().checked_div(r("1000")).unwrap();
        original_mass = original_mass.checked_add(mass).unwrap();
        let bin = released
            .inventory()
            .species()
            .iter()
            .find(|bin| bin.id() == assignment[precursor.name()].bin_id())
            .unwrap();
        assert_eq!(bin.origin(), MobileOrigin::ChemicalSol);
        assert!(bin.bulk_mass_kg().contains(mass));
        assert_eq!(bin.bulk_mass_kg().hi(), mass);
    }
    assert_eq!(original_mass, participating);
    assert!(participating < film_mass(&bound));
    assert_eq!(released.bound().water_mass_g(), r("0.06"));
    assert_eq!(scission.occupied_bond_probability_a(), bounds("0", "0"));
    assert_eq!(
        scission.initial().conversion_a().bounds(),
        bounds("0.95", "1")
    );
    assert_eq!(released.model_status(), "Estimated");
    assert!(!released.admitted());
}

#[test]
fn increasing_scission_releases_more_sol_and_its_support_retains_all_declared_endpoints() {
    let (bound, solution) = fixture("1", "1");
    let make = |lo, hi| {
        NetworkMobileInventory::from_scission(
            &bound,
            &damaged(&bound, lo, hi),
            film_mass(&bound),
            assignments(&solution),
            vec![],
            "common conserved batch with varied damage",
        )
        .unwrap()
    };
    let lower = make("0.1", "0.1");
    let higher = make("0.2", "0.2");
    let supported = make("0.1", "0.2");
    assert!(
        lower.inventory().chemical_sol_mass_kg().hi()
            < higher.inventory().chemical_sol_mass_kg().lo()
    );
    let outer = supported.inventory().chemical_sol_mass_kg();
    for endpoint in [&lower, &higher] {
        let mass = endpoint.inventory().chemical_sol_mass_kg();
        assert!(outer.contains(mass.lo()) && outer.contains(mass.hi()));
        assert_eq!(endpoint.bound().input(), bound.input());
        for bin in endpoint.inventory().species() {
            let ranged = supported
                .inventory()
                .species()
                .iter()
                .find(|candidate| candidate.id() == bin.id())
                .unwrap();
            assert!(ranged.bulk_mass_kg().contains(bin.bulk_mass_kg().lo()));
            assert!(ranged.bulk_mass_kg().contains(bin.bulk_mass_kg().hi()));
        }
    }
    assert!(supported.inventory().is_underidentified());
    assert_eq!(supported.solution().conversion_a(), bounds("0.8", "0.9"));
    assert_eq!(
        supported.bound().input().conversion_a().bounds(),
        bounds("1", "1")
    );
}

#[test]
fn damaged_inventory_requires_the_original_binding_even_when_surviving_states_match() {
    let (bound, solution) = fixture("0.95", "1");
    let (other, _) = fixture("0.8", "1");
    let correct = damaged(&bound, "1", "1");
    let wrong = damaged(&other, "1", "1");
    // Complete deletion erases connectivity differences, but not provenance.
    assert_eq!(correct.surviving_network(), wrong.surviving_network());
    let error = NetworkMobileInventory::from_scission(
        &bound,
        &wrong,
        film_mass(&bound),
        assignments(&solution),
        vec![],
        "wrong original state",
    )
    .unwrap_err();
    assert_eq!(error.code, RefusalCode::SourceUnresolved);
    assert!(
        error
            .reason
            .contains("retained original PU/network binding")
    );
    // The old constructor must not silently accept a damaged state as a new
    // chemical-conversion realization of the original recipe.
    assert!(
        NetworkMobileInventory::from_network(
            &bound,
            correct.surviving_network(),
            film_mass(&bound),
            assignments(&solution),
            vec![],
            "erased damage source",
        )
        .is_err()
    );
}

#[test]
fn scission_cannot_bypass_complete_mappings_or_retained_precursor_capacity() {
    let (bound, solution) = fixture("0.95", "1");
    let scission = damaged(&bound, "0.1", "0.2");
    let mut missing = assignments(&solution);
    missing.remove("participating-water");
    let error = NetworkMobileInventory::from_scission(
        &bound,
        &scission,
        film_mass(&bound),
        missing,
        vec![],
        "missing water mapping",
    )
    .unwrap_err();
    assert_eq!(error.code, RefusalCode::SourceUnresolved);
    assert!(error.reason.contains("exactly one explicit"));
    let error = NetworkMobileInventory::from_scission(
        &bound,
        &scission,
        bound.input().total_mass_g().checked_div(r("2000")).unwrap(),
        assignments(&solution),
        vec![],
        "unbooked precursor loss",
    )
    .unwrap_err();
    assert_eq!(error.code, RefusalCode::SourceUnresolved);
    assert!(
        error
            .reason
            .contains("conserved participating precursor mass")
    );
}
