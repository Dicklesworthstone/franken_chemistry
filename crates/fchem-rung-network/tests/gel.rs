use fchem_elements::{Rational as R, RationalInterval as I};
use fchem_formulation::QuantityInput;
use fchem_rung_network::{NetworkInput, NetworkSpecies, gel_point, rational_enclosure};

fn q(s: &str) -> R {
    s.parse().unwrap()
}
fn pure(f: u32, g: u32, r: R, p: R) -> NetworkInput {
    let a =
        NetworkSpecies::new("a", f, r.checked_div(R::integer(f.into())).unwrap(), R::ONE).unwrap();
    let b = NetworkSpecies::new(
        "b",
        g,
        R::ONE.checked_div(R::integer(g.into())).unwrap(),
        R::ONE,
    )
    .unwrap();
    NetworkInput::new(
        vec![a],
        vec![b],
        QuantityInput::illustrative(I::point(p), "synthetic pure functionality control").unwrap(),
    )
    .unwrap()
}

#[test]
fn rational_and_irrational_thresholds_retain_the_exact_radicand() {
    let rational = gel_point(&pure(3, 3, R::ONE, R::ONE)).unwrap();
    assert_eq!(rational.radicand, Some(q("1/4")));
    assert_eq!(rational.exact_root, Some(q("1/2")));
    assert!(rational.root.unwrap().contains(0.5));
    assert!(rational.reachable);
    let irrational = gel_point(&pure(3, 3, q("1/2"), R::ONE)).unwrap();
    assert_eq!(irrational.radicand, Some(q("1/2")));
    assert_eq!(irrational.exact_root, None);
    let root = irrational.root.unwrap();
    assert!(
        root.lo() < std::f64::consts::FRAC_1_SQRT_2 && root.hi() > std::f64::consts::FRAC_1_SQRT_2
    );
    assert!(root.width() < 1e-12);
}

#[test]
fn no_branching_and_unreachable_thresholds_are_explicit() {
    let stopped = gel_point(&pure(1, 3, R::ONE, R::ONE)).unwrap();
    assert!(stopped.radicand.is_none());
    assert!(!stopped.reachable);
    let starved = gel_point(&pure(3, 3, q("1/10"), R::ONE)).unwrap();
    assert_eq!(starved.radicand, Some(q("5/2")));
    assert!(!starved.reachable);
    let excess = gel_point(&pure(3, 3, q("10"), q("1/10"))).unwrap();
    assert_eq!(excess.maximum_conversion_a, q("1/10"));
    assert!(!excess.reachable);
}

#[test]
fn section_31_5_includes_water_in_its_group_weighting() {
    let diol_eq = q("70")
        .checked_mul(q("112"))
        .unwrap()
        .checked_div(q("56105"))
        .unwrap();
    let triol_eq = q("10")
        .checked_mul(q("330"))
        .unwrap()
        .checked_div(q("56105"))
        .unwrap();
    let water_eq = q("0.06").checked_div(q("9.0075")).unwrap();
    let total = diol_eq
        .checked_add(triol_eq)
        .unwrap()
        .checked_add(water_eq)
        .unwrap();
    for (g, expected) in [(3, 0.6387860535468308), (2, 0.9033799003807143)] {
        let a = vec![
            NetworkSpecies::new("diol", 2, diol_eq.checked_div(q("2")).unwrap(), q("70")).unwrap(),
            NetworkSpecies::new("triol", 3, triol_eq.checked_div(q("3")).unwrap(), q("10"))
                .unwrap(),
            NetworkSpecies::new("water", 2, water_eq.checked_div(q("2")).unwrap(), q("0.06"))
                .unwrap(),
        ];
        let nco_eq = total.checked_mul(q("1.05")).unwrap();
        let b = vec![
            NetworkSpecies::new(
                "iso",
                g,
                nco_eq.checked_div(R::integer(g.into())).unwrap(),
                q("30"),
            )
            .unwrap(),
        ];
        let net = NetworkInput::new(
            a,
            b,
            QuantityInput::illustrative(I::point(R::ONE), "31.5 synthetic ideal-network control")
                .unwrap(),
        )
        .unwrap();
        let root = gel_point(&net).unwrap().root.unwrap();
        assert!(root.lo() <= expected && root.hi() >= expected, "{root:?}");
        assert_eq!(net.ratio_a_to_b(), q("20/21"));
    }
}

#[test]
fn large_integer_casts_and_one_thousand_exact_squared_root_checks() {
    let ratio = R::new(i128::MAX - 2, i128::MAX).unwrap();
    let enclosed = rational_enclosure(ratio);
    assert!(enclosed.lo() < 1.0 && enclosed.hi() > 1.0);
    let mut seed = 0x0001_1602_u64;
    for case in 0..1000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let r = R::new((seed % 1000 + 1).into(), 1000).unwrap();
        let f = 2 + (seed % 15) as u32;
        let g = 2 + ((seed >> 20) % 15) as u32;
        let result = gel_point(&pure(f, g, r, R::ONE)).unwrap();
        let root = result.root.unwrap();
        let rad = result.radicand.unwrap();
        let lo = exact_binary64(root.lo());
        let hi = exact_binary64(root.hi());
        assert!(
            lo.checked_mul(lo).unwrap() <= rad && hi.checked_mul(hi).unwrap() >= rad,
            "seed {seed} case {case}"
        );
        assert!(root.width() <= 1e-12 * root.hi(), "seed {seed} case {case}");
    }
}

// All test roots are positive normal binary64 values in a bounded exponent range.
fn exact_binary64(x: f64) -> R {
    let bits = x.to_bits();
    let mantissa = i128::from((bits & ((1_u64 << 52) - 1)) | (1_u64 << 52));
    let shift = ((bits >> 52) & 0x7ff) as i32 - 1023 - 52;
    if shift >= 0 {
        R::integer(mantissa << shift)
    } else {
        R::new(mantissa, 1_i128 << (-shift)).unwrap()
    }
}
