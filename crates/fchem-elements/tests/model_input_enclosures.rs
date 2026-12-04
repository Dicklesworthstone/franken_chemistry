use fchem_elements::enclosure::{interval_enclosure, rational_enclosure};
use fchem_elements::{Rational, RationalInterval};

#[test]
fn model_input_bounds_contain_exact_signed_rationals() {
    // Compare endpoints back in exact arithmetic, independently of the
    // floating-point casts and division used by the model-input adapter.
    for numerator in [
        -1_000_000_007,
        -999_999,
        -3,
        -1,
        0,
        1,
        3,
        999_999,
        1_000_000_007,
    ] {
        for denominator in [1, 3, 7, 10, 97, 1_000_000_009] {
            let value = Rational::new(numerator, denominator).unwrap();
            let enclosure = rational_enclosure(value);
            assert!(Rational::from_f64_exact(enclosure.lo()).unwrap() <= value);
            assert!(Rational::from_f64_exact(enclosure.hi()).unwrap() >= value);
        }
    }
}

#[test]
fn interval_endpoints_survive_without_midpoint_selection() {
    let exact = RationalInterval::new(
        Rational::new(-17, 3).unwrap(),
        Rational::new(23, 7).unwrap(),
    )
    .unwrap();
    let enclosure = interval_enclosure(exact);
    assert!(Rational::from_f64_exact(enclosure.lo()).unwrap() <= exact.lo());
    assert!(Rational::from_f64_exact(enclosure.hi()).unwrap() >= exact.hi());
    assert!(enclosure.lo() < 0.0 && enclosure.hi() > 0.0);
}

#[test]
fn full_i128_range_remains_finite_and_zero_remains_exact() {
    for value in [
        Rational::integer(i128::MIN),
        Rational::integer(i128::MAX),
        Rational::new(1, i128::MAX).unwrap(),
        Rational::new(-1, i128::MAX).unwrap(),
        Rational::new(i128::MAX - 1, i128::MAX).unwrap(),
    ] {
        let enclosure = rational_enclosure(value);
        assert!(enclosure.lo().is_finite() && enclosure.hi().is_finite());
        assert!(enclosure.lo() <= enclosure.hi());
    }
    let maximum = rational_enclosure(Rational::integer(i128::MAX));
    let two_to_127 = f64::from_bits((127_u64 + 1023) << 52);
    assert!(maximum.lo() <= two_to_127.next_down());
    assert!(maximum.hi() >= two_to_127);
    let zero = rational_enclosure(Rational::ZERO);
    assert_eq!(zero.lo(), 0.0);
    assert_eq!(zero.hi(), 0.0);
}
