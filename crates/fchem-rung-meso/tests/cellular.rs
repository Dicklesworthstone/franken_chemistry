//! Exact Gibson–Ashby fixtures, density limits and shared-fraction extrema.

use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::cellular::{
    CORRESPONDENCE_ASSUMPTION, CellularKind, CellularModel, YoungModuli,
};

fn q(value: &str) -> Rational {
    value.parse().unwrap()
}

fn range(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(q(lo), q(hi)).unwrap()
}

fn input(lo: &str, hi: &str, source: &str) -> QuantityInput {
    QuantityInput::illustrative(range(lo, hi), source).unwrap()
}

fn point(value: &str) -> QuantityInput {
    input(value, value, "synthetic cellular fixture")
}

fn closed(phi: QuantityInput, maximum: &str) -> fchem_elements::Result<CellularModel> {
    CellularModel::closed_cell(point("1"), point("1"), phi, q(maximum))
}

#[test]
fn pd66_interior_oracle_uses_edges_for_bending_and_faces_for_stretching() {
    let model = closed(point("0.8"), "0.3").unwrap();
    let result = model.evaluate(point("0.05")).unwrap();
    assert_eq!(result.factor(), range("0.0116", "0.0116"));
    let swapped = closed(point("0.2"), "0.3")
        .unwrap()
        .evaluate(point("0.05"))
        .unwrap();
    assert_eq!(swapped.factor(), range("0.0401", "0.0401"));
    assert_ne!(result.factor(), swapped.factor());
    assert_eq!(model.kind(), CellularKind::ClosedCell);
    assert_eq!(model.kind().as_str(), "closed-cell");
    assert_eq!(
        model.edge_solid_fraction().unwrap().bounds(),
        range("0.8", "0.8")
    );
    assert_eq!(model.max_relative_density(), q("0.3"));
}

#[test]
fn dense_domain_requires_the_solid_endpoint_for_every_supported_parameter_value() {
    for phi in [
        point("0.5"),
        point("0.8"),
        input("0", "1", "uncertain edge fraction"),
    ] {
        assert_eq!(
            closed(phi, "1").unwrap_err().code,
            RefusalCode::CellularEndpoint
        );
    }
    // Phi=0 and phi=1 both give one. The phi=1/2 interior gives 3/4,
    // so checking only endpoint values of phi would falsely certify this card.
    assert_eq!(
        CellularModel::open_cell(input("0.99", "1.01", "uncertain C1"), q("1"))
            .unwrap_err()
            .code,
        RefusalCode::CellularEndpoint
    );
    let restricted = closed(point("0.5"), "0.4").unwrap();
    assert!(restricted.evaluate(point("0.4")).is_ok());
    for density in [
        point("1"),
        input("0.3", "0.41", "query crosses density limit"),
    ] {
        assert_eq!(
            restricted.evaluate(density).unwrap_err().code,
            RefusalCode::CellularEndpoint
        );
    }
    // An explicitly calibrated pair can recover the solid without silently
    // renormalizing the empirical formula: 2*(1/2)^2 + (1-1/2) = 1.
    let normalized =
        CellularModel::closed_cell(point("2"), point("1"), point("0.5"), q("1")).unwrap();
    assert_eq!(
        normalized.evaluate(point("1")).unwrap().factor(),
        range("1", "1")
    );
    assert_eq!(
        normalized.evaluate(point("0.1")).unwrap().factor(),
        range("0.055", "0.055")
    );
}

#[test]
fn gas_and_pure_edge_or_face_limits_are_exact_even_with_inactive_uncertainty() {
    let open = CellularModel::open_cell(point("1"), q("1")).unwrap();
    assert_eq!(open.kind(), CellularKind::OpenCell);
    assert!(open.c_face().is_none());
    assert!(open.edge_solid_fraction().is_none());
    let edges = CellularModel::closed_cell(
        point("1"),
        input("0", "10", "inactive face coefficient"),
        point("1"),
        q("1"),
    )
    .unwrap();
    let faces = CellularModel::closed_cell(
        input("0", "10", "inactive edge coefficient"),
        point("1"),
        point("0"),
        q("1"),
    )
    .unwrap();
    for model in [&open, &edges, &faces] {
        assert_eq!(
            model.evaluate(point("0")).unwrap().factor(),
            range("0", "0")
        );
        assert_eq!(
            model.evaluate(point("1")).unwrap().factor(),
            range("1", "1")
        );
    }
    let density = input("0.05", "0.1", "density support");
    assert_eq!(
        open.evaluate(density.clone()).unwrap().factor(),
        range("0.0025", "0.01")
    );
    assert_eq!(
        edges.evaluate(density.clone()).unwrap().factor(),
        range("0.0025", "0.01")
    );
    assert_eq!(
        faces.evaluate(density).unwrap().factor(),
        range("0.05", "0.1")
    );
}

#[test]
fn shared_phi_has_an_interior_minimum_and_parameter_boxes_keep_exact_extrema() {
    let model = CellularModel::closed_cell(
        point("2"),
        point("1"),
        input("0.2", "0.8", "edge fraction crossing the quadratic vertex"),
        q("0.75"),
    )
    .unwrap();
    // At r=1/2, F(phi)=phi²/2+(1-phi)/2. The minimum is 3/8
    // at phi=1/2, while either end of this support gives 21/50.
    assert_eq!(
        model.evaluate(point("0.5")).unwrap().factor(),
        range("3/8", "21/50")
    );

    let box_model = CellularModel::closed_cell(
        input("1", "3", "bending coefficient support"),
        input("0.5", "1.5", "face coefficient support"),
        input("0", "1", "full edge-fraction support"),
        q("0.75"),
    )
    .unwrap();
    assert_eq!(
        box_model
            .evaluate(input("0.25", "0.5", "density support"))
            .unwrap()
            .factor(),
        range("1/16", "3/4")
    );
    let no_bending = CellularModel::closed_cell(
        point("0"),
        point("1"),
        input("0.2", "0.8", "edge-fraction support"),
        q("0.75"),
    )
    .unwrap();
    assert_eq!(
        no_bending.evaluate(point("0.5")).unwrap().factor(),
        range("0.1", "0.4")
    );
}

#[test]
fn source_bound_young_storage_and_loss_scale_together_under_the_declared_assumption() {
    let model = CellularModel::closed_cell(
        point("2"),
        point("1"),
        input("0.2", "0.8", "declared edge support"),
        q("0.75"),
    )
    .unwrap();
    let density = input("0.5", "0.5", "declared loaded relative density");
    let scaling = model.evaluate(density.clone()).unwrap();
    let storage = input(
        "1000",
        "2000",
        "matrix Young storage support at declared conditions",
    );
    let loss = input(
        "0",
        "100",
        "matrix Young loss support at those same conditions",
    );
    let matrix = YoungModuli::new(storage.clone(), loss.clone()).unwrap();
    let response = scaling.scale_young(matrix.clone()).unwrap();
    assert_eq!(response.storage_pa(), range("375", "840"));
    assert_eq!(response.loss_pa(), range("0", "42"));
    assert_eq!(response.scaling().relative_density(), &density);
    assert_eq!(response.scaling().model(), &model);
    assert_eq!(response.matrix(), &matrix);
    assert_eq!(response.matrix().storage_pa(), &storage);
    assert_eq!(response.matrix().loss_pa(), &loss);
    assert_eq!(
        response.correspondence_assumption(),
        CORRESPONDENCE_ASSUMPTION
    );
    assert_eq!(response.permitted_use(), "PriorUse");
    assert_eq!(scaling.permitted_use(), "PriorUse");
    assert!(!response.admitted());
    assert!(!scaling.admitted());

    let gas_limit = model
        .evaluate(point("0"))
        .unwrap()
        .scale_young(matrix)
        .unwrap();
    assert_eq!(gas_limit.storage_pa(), range("0", "0"));
    assert_eq!(gas_limit.loss_pa(), range("0", "0"));
    // Zero loss is an allowed elastic matrix declaration, not a negative-loss
    // value clipped to zero and not an inferred pneumatic response.
    assert!(YoungModuli::new(point("1000"), point("0")).is_ok());
    assert!(YoungModuli::new(point("0"), point("0")).is_ok());
}

#[test]
fn phase_source_sign_and_density_domain_failures_are_typed_refusals() {
    for maximum in ["0", "-1", "1.01"] {
        assert!(CellularModel::open_cell(point("1"), q(maximum)).is_err());
    }
    for phi in ["-0.1", "1.01"] {
        assert!(closed(point(phi), "0.3").is_err());
    }
    assert!(CellularModel::open_cell(point("-1"), q("0.3")).is_err());
    assert!(CellularModel::closed_cell(point("1"), point("-1"), point("0.5"), q("0.3")).is_err());
    let command = || QuantityInput::command(q("1"));
    assert!(CellularModel::open_cell(command(), q("0.3")).is_err());
    assert!(CellularModel::closed_cell(point("1"), command(), point("0.5"), q("0.3")).is_err());
    assert!(CellularModel::closed_cell(point("1"), point("1"), command(), q("0.3")).is_err());
    let model = CellularModel::open_cell(point("1"), q("0.3")).unwrap();
    assert!(model.evaluate(QuantityInput::command(q("0.1"))).is_err());
    assert!(
        model
            .evaluate(input("-0.1", "0.1", "negative density support"))
            .is_err()
    );
    assert_eq!(
        model.evaluate(point("1.01")).unwrap_err().code,
        RefusalCode::CellularEndpoint
    );
    assert!(YoungModuli::new(command(), point("0")).is_err());
    assert!(YoungModuli::new(point("1"), command()).is_err());
    assert!(YoungModuli::new(point("-1"), point("0")).is_err());
    assert!(YoungModuli::new(point("1"), input("-0.1", "1", "negative loss support")).is_err());
}
