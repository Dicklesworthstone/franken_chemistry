//! Section 31.8 nonlinear normalization controls and soundness under subdivision.

use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_formulation::coupled::{
    CoupledMassFraction, EnclosureMethod, EnclosureStatus, MAX_SUBDIVISIONS, MassState,
};

fn q(n: i128, d: i128) -> Rational {
    Rational::new(n, d).unwrap()
}

fn state(carrier: Rational, share: Rational, basis: Rational) -> MassState {
    MassState {
        carrier_mass: carrier,
        payload_share: share,
        basis_mass: basis,
    }
}

#[test]
fn coupled_capsule_mass_and_share_expose_the_interior_maximum() {
    let map = CoupledMassFraction::new(
        state(q(0, 1), q(1, 1), q(1, 1)),
        state(q(1, 1), q(0, 1), q(1, 1)),
    )
    .unwrap();
    assert_eq!(map.evaluate(q(0, 1)).unwrap(), q(0, 1));
    assert_eq!(map.evaluate(q(1, 1)).unwrap(), q(0, 1));
    assert_eq!(map.evaluate(q(1, 2)).unwrap(), q(1, 4));
    for (n, upper) in [
        (2, q(1, 2)),
        (4, q(3, 8)),
        (16, q(9, 32)),
        (256, q(129, 512)),
    ] {
        let receipt = map.enclose(n).unwrap();
        assert_eq!(
            receipt.bounds,
            RationalInterval::new(q(0, 1), upper).unwrap()
        );
        assert_eq!(
            receipt.attained,
            RationalInterval::new(q(0, 1), q(1, 4)).unwrap()
        );
        assert_eq!(receipt.residual_gap, upper.checked_sub(q(1, 4)).unwrap());
        assert_eq!(receipt.method, EnclosureMethod::RationalIntervalSubdivision);
        assert_eq!(receipt.status, EnclosureStatus::Conservative);
        assert_eq!(receipt.subdivisions, n);
    }
}

#[test]
fn coupled_generation_and_retention_cover_a_second_interior_extremum() {
    let map = CoupledMassFraction::new(
        state(q(1, 2), q(1, 1), q(1, 1)),
        state(q(1, 1), q(1, 2), q(1, 1)),
    )
    .unwrap();
    let receipt = map.enclose(256).unwrap();
    assert_eq!(map.evaluate(q(0, 1)).unwrap(), q(1, 2));
    assert_eq!(map.evaluate(q(1, 1)).unwrap(), q(1, 2));
    assert_eq!(
        receipt.attained,
        RationalInterval::new(q(1, 2), q(9, 16)).unwrap()
    );
    assert!(receipt.bounds.contains(q(9, 16)));
    assert!(receipt.residual_gap <= q(1, 256));
}

#[test]
fn affine_map_uses_positive_divisor_and_exact_endpoints() {
    let map = CoupledMassFraction::new(
        state(q(15, 1), q(4, 5), q(160, 1)),
        state(q(15, 1), q(9, 10), q(159, 1)),
    )
    .unwrap();
    let receipt = map.enclose(16).unwrap();
    assert_eq!(
        receipt.bounds,
        RationalInterval::new(q(3, 40), q(9, 106)).unwrap()
    );
    assert_eq!(receipt.method, EnclosureMethod::LinearFractionalEndpoints);
    assert_eq!(receipt.status, EnclosureStatus::Exact);
    assert_eq!(receipt.denominator_lower_bound, q(159, 1));
    assert_eq!(receipt.attained, receipt.bounds);
    assert_eq!(receipt.residual_gap, q(0, 1));
}

#[test]
fn unsafe_basis_invalid_shares_and_queries_are_refused() {
    let valid = state(q(1, 1), q(1, 1), q(2, 1));
    for bad in [
        state(q(0, 1), q(1, 1), q(0, 1)),
        state(q(0, 1), q(1, 1), q(-1, 1)),
        state(q(3, 1), q(1, 1), q(2, 1)),
        state(q(-1, 1), q(1, 1), q(2, 1)),
        state(q(1, 1), q(3, 2), q(2, 1)),
        state(q(1, 1), q(-1, 2), q(2, 1)),
    ] {
        assert_eq!(
            CoupledMassFraction::new(valid, bad).unwrap_err().code,
            RefusalCode::CompositionEnclosure
        );
    }
    let map = CoupledMassFraction::new(valid, valid).unwrap();
    for t in [q(-1, 3), q(4, 3)] {
        assert_eq!(
            map.evaluate(t).unwrap_err().code,
            RefusalCode::CompositionEnclosure
        );
    }
    for n in [0, MAX_SUBDIVISIONS + 1] {
        assert_eq!(
            map.enclose(n).unwrap_err().code,
            RefusalCode::CompositionEnclosure
        );
    }
}

#[test]
fn one_thousand_joint_supports_keep_their_rational_realizations_through_splitting() {
    let seed = 0x7080_a31c_5540_0005u64;
    let mut rng = seed;
    let mut draw = |limit: i128| {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        i128::from(rng >> 32) % limit
    };
    for case in 0..1000 {
        let mut draw_state = || {
            let total = 1 + draw(50);
            state(q(draw(total + 1), 1), q(draw(101), 100), q(total, 1))
        };
        let map = CoupledMassFraction::new(draw_state(), draw_state()).unwrap();
        let coarse = map.enclose(3).unwrap();
        let split = map.enclose(12).unwrap();
        assert!(
            coarse.bounds.contains(split.bounds.lo()) && coarse.bounds.contains(split.bounds.hi()),
            "seed {seed:x}, case {case}"
        );
        for _ in 0..12 {
            let t = q(draw(1001), 1000);
            let f = map.evaluate(t).unwrap();
            assert!(
                split.bounds.contains(f),
                "seed {seed:x}, case {case}, t {t}, f {f}, map {map:?}"
            );
        }
    }
}
