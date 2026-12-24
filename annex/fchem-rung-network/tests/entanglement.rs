//! Four-tail trapping controls on synthetic end-linked linear precursors.

use std::collections::BTreeMap;

use fchem_elements::{Rational as R, RationalInterval as I, RefusalCode};
use fchem_formulation::QuantityInput;
use fchem_rung_network::plateau::{MeasuredTg, NetworkDensity, PlateauQuery, PlateauResponse};
use fchem_rung_network::{
    EntangledPlateauResponse, EntanglementModel, EntanglementReference, LangleyLinearPrecursors,
    NetworkInput, NetworkSolution, NetworkSpecies, solve,
};
use fs_ivl::Interval;

fn q(text: &str) -> R {
    text.parse().unwrap()
}

fn range(lo: &str, hi: &str) -> I {
    I::new(q(lo), q(hi)).unwrap()
}

fn declared(lo: &str, hi: &str, source: &str) -> QuantityInput {
    QuantityInput::illustrative(range(lo, hi), source).unwrap()
}

fn fixture(lo: &str, hi: &str) -> NetworkInput {
    NetworkInput::new(
        vec![NetworkSpecies::new("A3", 3, q("2"), q("100")).unwrap()],
        vec![NetworkSpecies::new("B2", 2, q("3"), q("3000")).unwrap()],
        declared(lo, hi, "synthetic conversion"),
    )
    .unwrap()
}

fn reference() -> EntanglementReference {
    EntanglementReference::new(
        "synthetic end-linked network",
        "synthetic unrelaxed shear plateau",
        range("295", "305"),
        range("1", "100"),
    )
    .unwrap()
}

fn topology() -> LangleyLinearPrecursors {
    LangleyLinearPrecursors::new(
        BTreeMap::from([("B2".into(), R::ONE)]),
        "all entangling contour is in linear B2; random independent partners",
    )
    .unwrap()
}

fn model(h_lo: &str, h_hi: &str) -> EntanglementModel {
    EntanglementModel::on_declared_dry_reference(
        declared("10000", "10000", "synthetic plateau on same dry reference"),
        declared(h_lo, h_hi, "synthetic junction constraint"),
        reference(),
        topology(),
    )
    .unwrap()
}

fn chemical(solution: &NetworkSolution) -> PlateauResponse {
    let density = NetworkDensity::from_solution(
        solution,
        declared("1", "1", "synthetic dry reference volume"),
    )
    .unwrap();
    let query = PlateauQuery::new(
        "synthetic end-linked network",
        QuantityInput::command(q("300")),
        range("10", "20"),
        Some(
            MeasuredTg::new(
                "synthetic end-linked network",
                "DSC midpoint",
                QuantityInput::measured(range("200", "210"), "synthetic Tg record").unwrap(),
            )
            .unwrap(),
        ),
        Some(q("40")),
    )
    .unwrap();
    PlateauResponse::from_density(density, query).unwrap()
}

fn response(lo: &str, hi: &str, h_lo: &str, h_hi: &str) -> EntangledPlateauResponse {
    let solution = solve(&fixture(lo, hi)).unwrap();
    EntangledPlateauResponse::from_response(chemical(&solution), &solution, model(h_lo, h_hi))
        .unwrap()
}

fn near(bounds: Interval, expected: f64, tolerance: f64) {
    assert!(bounds.contains(expected), "{expected} outside {bounds:?}");
    assert!(bounds.width() < tolerance, "{bounds:?}");
}

#[test]
fn perfect_network_traps_all_declared_contour_and_can_exceed_the_affine_member() {
    let result = response("1", "1", "1", "1");
    let rt = 8.314_462_618_153_24 * 300.0;
    assert_eq!(result.active_contour_fraction(), Interval::point(1.0));
    assert_eq!(result.trapping_factor(), Interval::point(1.0));
    near(result.chemical_permanent_shear_pa(), rt, 1e-8);
    near(result.trapped_permanent_shear_pa(), 10000.0, 1e-8);
    near(result.permanent_shear_pa(), rt + 10000.0, 1e-8);
    assert!(result.permanent_shear_pa().lo() > result.chemical().affine_permanent_shear_pa().hi());
    assert_eq!(result.temporary_shear_pa(), Interval::point(0.0));
    assert_eq!(
        result.permanent_shear_pa(),
        result.finite_frequency_shear_pa()
    );
    assert!(!result.admitted());
    assert!(
        result
            .model()
            .precursor_plateau_pa()
            .source()
            .contains("dry reference")
    );
    assert_eq!(result.model().topology(), &topology());
}

#[test]
fn four_independent_tails_match_the_exact_asymmetric_branching_solution() {
    let result = response("0.8", "0.8", "1", "1");
    // A3+B2 at equal group counts has q_A=9/16 and q_B=29/64.
    // A B2 chain is active only when both its ends reach the network;
    // an entanglement requires two such chains: T_e=(35/64)^4.
    let active = 1225.0 / 4096.0;
    let te = 1_500_625.0 / 16_777_216.0;
    near(result.active_contour_fraction(), active, 1e-9);
    near(result.trapping_factor(), te, 1e-9);
    near(result.trapped_permanent_shear_pa(), 10000.0 * te, 1e-5);
    near(result.temporary_shear_pa(), 10000.0 * (1.0 - te), 1e-5);
    let solution = solve(&fixture("0.8", "0.8")).unwrap();
    let gel_fraction = 1.0 - solution.sol_fraction().midpoint();
    let incorrect = gel_fraction * gel_fraction;
    assert!((incorrect - result.trapping_factor().midpoint()).abs() > 0.1);
}

#[test]
fn below_gel_entanglements_are_temporary_and_never_manufacture_equilibrium_elasticity() {
    for (lo, hi) in [("0", "0.7"), ("0.7", "0.7")] {
        let result = response(lo, hi, "0.2", "0.8");
        assert_eq!(result.active_contour_fraction(), Interval::point(0.0));
        assert_eq!(result.trapping_factor(), Interval::point(0.0));
        assert_eq!(result.chemical_permanent_shear_pa(), Interval::point(0.0));
        assert_eq!(result.trapped_permanent_shear_pa(), Interval::point(0.0));
        assert_eq!(result.permanent_shear_pa(), Interval::point(0.0));
        near(result.temporary_shear_pa(), 10000.0, 1e-8);
        near(result.finite_frequency_shear_pa(), 10000.0, 1e-8);
    }
}

#[test]
fn conversion_and_constraint_supports_enclose_all_interior_realizations() {
    let result = response("0.65", "1", "0.2", "0.8");
    assert_eq!(result.trapping_factor().lo(), 0.0);
    assert_eq!(result.trapping_factor().hi(), 1.0);
    let quantities = |r: &EntangledPlateauResponse| {
        [
            r.active_contour_fraction(),
            r.trapping_factor(),
            r.chemical_permanent_shear_pa(),
            r.trapped_permanent_shear_pa(),
            r.permanent_shear_pa(),
            r.temporary_shear_pa(),
            r.finite_frequency_shear_pa(),
        ]
    };
    for n in 13..=20 {
        let p = R::new(n, 20).unwrap().to_string();
        for h in ["0.2", "0.5", "0.8"] {
            let point = response(&p, &p, h, h);
            for (range, value) in quantities(&result).iter().zip(quantities(&point)) {
                assert!(
                    range.contains(value.midpoint()),
                    "p={p}, h={h}, {range:?}, {value:?}"
                );
            }
        }
    }
}

#[test]
fn junction_factor_endpoints_reuse_the_existing_affine_and_phantom_members() {
    for (h, affine) in [("0", true), ("1", false)] {
        let result = response("0.8", "0.9", h, h);
        let expected = if affine {
            result.chemical().affine_permanent_shear_pa()
        } else {
            result.chemical().phantom_permanent_shear_pa()
        };
        assert_eq!(result.chemical_permanent_shear_pa(), expected);
    }
    // Trapping partitions one common precursor plateau. Its uncertainty must
    // not broaden the total a second time through two marginal amplitudes.
    let uncertain = response("0.8", "0.9", "1", "1");
    let marginal_sum = uncertain.permanent_shear_pa() + uncertain.temporary_shear_pa();
    assert!(marginal_sum.width() > uncertain.finite_frequency_shear_pa().width());
}

#[test]
fn mixed_linear_populations_use_declared_contour_not_number_or_mass_fractions() {
    let input = NetworkInput::new(
        vec![
            NetworkSpecies::new("A2", 2, q("1"), q("1000")).unwrap(),
            NetworkSpecies::new("A3", 3, q("2"), q("100")).unwrap(),
        ],
        vec![NetworkSpecies::new("B2", 2, q("5"), q("5000")).unwrap()],
        declared("0.95", "0.95", "synthetic conversion"),
    )
    .unwrap();
    let solution = solve(&input).unwrap();
    let topology = LangleyLinearPrecursors::new(
        BTreeMap::from([("A2".into(), q("1/3")), ("B2".into(), q("2/3"))]),
        "synthetic contour distribution and random mixing",
    )
    .unwrap();
    let model = EntanglementModel::on_declared_dry_reference(
        declared("10000", "10000", "synthetic mixed precursor plateau"),
        declared("1", "1", "phantom constraint"),
        reference(),
        topology,
    )
    .unwrap();
    let result =
        EntangledPlateauResponse::from_response(chemical(&solution), &solution, model).unwrap();
    let sa = 1.0 - solution.finite_a().midpoint();
    let sb = 1.0 - solution.finite_b().midpoint();
    let active = sa * sa / 3.0 + 2.0 * sb * sb / 3.0;
    let expected = active * active;
    near(result.trapping_factor(), expected, 1e-9);
    assert_eq!(
        result.model().topology().contour_fractions()["A2"],
        q("1/3")
    );
}

#[test]
fn invalid_sources_weights_parameters_and_architectures_refuse_typed() {
    for (g0, h) in [
        (QuantityInput::command(q("10000")), declared("1", "1", "h")),
        (
            declared("10000", "10000", "g0"),
            QuantityInput::command(q("1")),
        ),
        (declared("-1", "1", "g0"), declared("1", "1", "h")),
        (declared("1", "1", "g0"), declared("-0.1", "0", "h")),
        (declared("1", "1", "g0"), declared("0", "1.1", "h")),
    ] {
        let error = EntanglementModel::on_declared_dry_reference(g0, h, reference(), topology())
            .unwrap_err();
        assert_eq!(error.code, RefusalCode::RungSlotSemantics);
    }
    for fractions in [
        BTreeMap::new(),
        BTreeMap::from([("B2".into(), q("0.9"))]),
        BTreeMap::from([("B2".into(), R::ONE), ("A3".into(), R::ZERO)]),
    ] {
        assert!(LangleyLinearPrecursors::new(fractions, "declared topology").is_err());
    }
    let measured_at = |low| {
        let kelvin = range(low, "305");
        EntanglementReference::new("family", "method", kelvin, range("1", "100"))
    };
    let celsius = measured_at("20").unwrap_err();
    assert_eq!(celsius.code, RefusalCode::RungSlotSemantics);
    assert!(celsius.next_actions[0].contains("20 °C is 293.15 K"));
    assert!(measured_at("100").is_ok());
    let kelvin = range("295", "305");
    assert!(EntanglementReference::new("family", "method", kelvin, range("0", "100")).is_err());
    let solution = solve(&fixture("1", "1")).unwrap();
    for name in ["missing", "A3"] {
        let topology = LangleyLinearPrecursors::new(
            BTreeMap::from([(name.into(), R::ONE)]),
            "unsupported topology",
        )
        .unwrap();
        let model = EntanglementModel::on_declared_dry_reference(
            declared("10000", "10000", "g0"),
            declared("1", "1", "h"),
            reference(),
            topology,
        )
        .unwrap();
        let error = EntangledPlateauResponse::from_response(chemical(&solution), &solution, model)
            .unwrap_err();
        assert_eq!(error.code, RefusalCode::RungSlotSemantics);
    }
}

#[test]
fn a_plateau_record_cannot_be_reused_outside_its_reference_or_on_another_solution() {
    let solution = solve(&fixture("0.8", "0.8")).unwrap();
    for (scope, temperature, frequency) in [
        ("other family", range("295", "305"), range("1", "100")),
        (
            "synthetic end-linked network",
            range("301", "310"),
            range("1", "100"),
        ),
        (
            "synthetic end-linked network",
            range("295", "305"),
            range("11", "100"),
        ),
    ] {
        let model = EntanglementModel::on_declared_dry_reference(
            declared("10000", "10000", "g0"),
            declared("1", "1", "h"),
            EntanglementReference::new(scope, "method", temperature, frequency).unwrap(),
            topology(),
        )
        .unwrap();
        let error = EntangledPlateauResponse::from_response(chemical(&solution), &solution, model)
            .unwrap_err();
        assert_eq!(error.code, RefusalCode::RungSlotSemantics);
    }
    let other = solve(&fixture("0.9", "0.9")).unwrap();
    assert!(
        EntangledPlateauResponse::from_response(chemical(&solution), &other, model("1", "1"))
            .is_err()
    );
}
