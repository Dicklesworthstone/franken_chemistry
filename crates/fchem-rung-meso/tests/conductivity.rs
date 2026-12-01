//! Exact model controls and seeded input-box containment for composite conduction.

use fchem_elements::{Rational as R, RationalInterval as I};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::conductivity::{ConductivityBounds, ConductivityInput, evaluate};

fn q(text: &str) -> R {
    text.parse().unwrap()
}

fn support(lo: R, hi: R) -> QuantityInput {
    QuantityInput::illustrative(I::new(lo, hi).unwrap(), "synthetic composite fixture").unwrap()
}

fn input(k1: I, k2: I, phi: I) -> ConductivityInput {
    ConductivityInput::new(
        support(k1.lo(), k1.hi()),
        support(k2.lo(), k2.hi()),
        support(phi.lo(), phi.hi()),
    )
    .unwrap()
}

fn point(k1: R, k2: R, phi: R) -> ConductivityBounds {
    evaluate(&input(I::point(k1), I::point(k2), I::point(phi))).unwrap()
}

fn models(bounds: &ConductivityBounds) -> [I; 6] {
    [
        bounds.wiener_series(),
        bounds.hashin_shtrikman_lower(),
        bounds.maxwell_phase1_continuous(),
        bounds.maxwell_phase2_continuous(),
        bounds.hashin_shtrikman_upper(),
        bounds.wiener_parallel(),
    ]
}

fn assert_ordered(bounds: &ConductivityBounds, context: &str) {
    let [series, lower, phase1, phase2, upper, parallel] = models(bounds);
    assert!(series.lo() <= lower.lo(), "series <= HS lower: {context}");
    assert!(lower.lo() <= phase1.lo(), "HS lower <= ME1: {context}");
    assert!(lower.lo() <= phase2.lo(), "HS lower <= ME2: {context}");
    assert!(phase1.hi() <= upper.hi(), "ME1 <= HS upper: {context}");
    assert!(phase2.hi() <= upper.hi(), "ME2 <= HS upper: {context}");
    assert!(
        upper.hi() <= parallel.hi(),
        "HS upper <= parallel: {context}"
    );
}

#[test]
fn exact_oracle_distinguishes_both_continuous_phase_choices() {
    let bounds = point(q("1"), q("10"), q("1/2"));
    assert_eq!(bounds.wiener_series(), I::point(q("20/11")));
    assert_eq!(bounds.wiener_parallel(), I::point(q("11/2")));
    assert_eq!(bounds.hashin_shtrikman_lower(), I::point(q("14/5")));
    assert_eq!(bounds.hashin_shtrikman_upper(), I::point(q("80/17")));
    assert_eq!(
        bounds.maxwell_phase1_continuous(),
        bounds.hashin_shtrikman_lower()
    );
    assert_eq!(
        bounds.maxwell_phase2_continuous(),
        bounds.hashin_shtrikman_upper()
    );
    assert_eq!(bounds.enclosure(), I::new(q("14/5"), q("80/17")).unwrap());
    assert_ordered(&bounds, "k1=1, k2=10, phi=1/2");

    let swapped = point(q("10"), q("1"), q("1/2"));
    assert_eq!(
        swapped.maxwell_phase1_continuous(),
        bounds.hashin_shtrikman_upper()
    );
    assert_eq!(
        swapped.maxwell_phase2_continuous(),
        bounds.hashin_shtrikman_lower()
    );
}

#[test]
fn pure_phase_and_equal_conductivity_limits_are_exact() {
    for (phi, expected) in [(R::ZERO, q("0.025")), (R::ONE, q("0.2"))] {
        let result = point(q("0.025"), q("0.2"), phi);
        for bound in models(&result) {
            assert_eq!(bound, I::point(expected));
        }
        assert_eq!(result.enclosure(), I::point(expected));
    }
    let equal = input(
        I::point(q("0.2")),
        I::point(q("0.2")),
        I::new(R::ZERO, R::ONE).unwrap(),
    );
    for bound in models(&evaluate(&equal).unwrap()) {
        assert_eq!(bound, I::point(q("0.2")));
    }
    // A pure composition ignores the unused conductivity's uncertainty.
    let pure = input(
        I::new(q("1"), q("2")).unwrap(),
        I::new(q("1/1000000"), q("1000000")).unwrap(),
        I::point(R::ZERO),
    );
    for bound in models(&evaluate(&pure).unwrap()) {
        assert_eq!(bound, I::new(q("1"), q("2")).unwrap());
    }
}

#[test]
fn invalid_conductivity_and_fraction_supports_refuse() {
    for bad in [q("-1"), R::ZERO] {
        assert!(
            ConductivityInput::new(
                support(bad, R::ONE),
                support(R::ONE, R::ONE),
                support(q("1/2"), q("1/2")),
            )
            .is_err()
        );
        assert!(
            ConductivityInput::new(
                support(R::ONE, R::ONE),
                support(bad, R::ONE),
                support(q("1/2"), q("1/2")),
            )
            .is_err()
        );
    }
    for (lo, hi) in [(q("-1/100"), R::ONE), (R::ZERO, q("101/100"))] {
        assert!(
            ConductivityInput::new(
                support(R::ONE, R::ONE),
                support(q("2"), q("2")),
                support(lo, hi),
            )
            .is_err()
        );
    }
}

#[test]
fn phase_swap_preserves_bounds_and_exchanges_maxwell_topologies() {
    let original = input(
        I::new(q("1/10"), q("3")).unwrap(),
        I::new(q("1/2"), q("2")).unwrap(),
        I::new(q("1/5"), q("7/10")).unwrap(),
    );
    let swapped = input(
        original.phase2_k().bounds(),
        original.phase1_k().bounds(),
        I::new(q("3/10"), q("4/5")).unwrap(),
    );
    let a = evaluate(&original).unwrap();
    let b = evaluate(&swapped).unwrap();
    assert_eq!(a.input(), &original);
    assert_eq!(
        a.input().phase2_volume_fraction().source(),
        "synthetic composite fixture"
    );
    assert_eq!(a.wiener_series(), b.wiener_series());
    assert_eq!(a.wiener_parallel(), b.wiener_parallel());
    assert_eq!(a.hashin_shtrikman_lower(), b.hashin_shtrikman_lower());
    assert_eq!(a.hashin_shtrikman_upper(), b.hashin_shtrikman_upper());
    assert_eq!(a.maxwell_phase1_continuous(), b.maxwell_phase2_continuous());
    assert_eq!(a.maxwell_phase2_continuous(), b.maxwell_phase1_continuous());
    assert_eq!(a.enclosure(), b.enclosure());
}

struct Generator(u64);

impl Generator {
    fn next(&mut self, limit: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 16) % limit
    }
    fn fraction(&mut self) -> R {
        R::new(self.next(1001).into(), 1000).unwrap()
    }
    fn conductivity(&mut self) -> R {
        R::new((self.next(1000) + 1).into(), 100).unwrap()
    }
    fn between(&mut self, bounds: I) -> R {
        bounds
            .lo()
            .checked_add(
                bounds
                    .hi()
                    .checked_sub(bounds.lo())
                    .unwrap()
                    .checked_mul(self.fraction())
                    .unwrap(),
            )
            .unwrap()
    }
}

#[test]
fn seeded_rational_boxes_enclose_interior_points_even_when_conductivities_cross() {
    const SEED: u64 = 0x4853_4d45_2026_0001;
    const CASES: usize = 1000;
    eprintln!("conductivity containment: LCG64 seed={SEED:#x}, cases={CASES}");
    let mut generator = Generator(SEED);
    for case in 0..CASES {
        let mut conductivity_box = || {
            let a = generator.conductivity();
            let b = generator.conductivity();
            I::new(a.min(b), a.max(b)).unwrap()
        };
        let k1 = conductivity_box();
        let k2 = conductivity_box();
        let a = generator.fraction();
        let b = generator.fraction();
        let phi = I::new(a.min(b), a.max(b)).unwrap();
        let bounds = evaluate(&input(k1, k2, phi)).unwrap();
        let selected = point(
            generator.between(k1),
            generator.between(k2),
            generator.between(phi),
        );
        let context = format!("seed={SEED:#x} case={case} k1={k1} k2={k2} phi={phi}");
        for (model, (range, actual)) in models(&bounds).iter().zip(models(&selected)).enumerate() {
            assert!(
                range.contains(actual.lo()),
                "model={model} {context}: {range} excludes {actual}"
            );
            assert!(
                bounds.enclosure().contains(actual.lo()) || model == 0 || model == 5,
                "HS enclosure excludes an HS/ME value: model={model} {context}"
            );
        }
        assert_ordered(&selected, &context);
    }
}

#[test]
fn seeded_bounds_are_monotone_and_recover_both_pure_endpoints() {
    const SEED: u64 = 0x4853_4d45_2026_0002;
    const CASES: usize = 1000;
    eprintln!("conductivity monotonicity: LCG64 seed={SEED:#x}, cases={CASES}");
    let mut generator = Generator(SEED);
    for case in 0..CASES {
        let k1 = generator.conductivity();
        let k2 = k1.checked_add(generator.conductivity()).unwrap();
        let a = generator.fraction();
        let b = generator.fraction();
        let low = point(k1, k2, a.min(b));
        let high = point(k1, k2, a.max(b));
        let context = format!(
            "seed={SEED:#x} case={case} k1={k1} k2={k2} phi=[{},{}]",
            a.min(b),
            a.max(b)
        );
        assert_ordered(&low, &context);
        assert_ordered(&high, &context);
        for (lower, upper) in models(&low).iter().zip(models(&high)) {
            assert!(lower.lo() <= upper.lo(), "monotonicity failed: {context}");
        }
        for (phi, expected) in [(R::ZERO, k1), (R::ONE, k2)] {
            for bound in models(&point(k1, k2, phi)) {
                assert_eq!(bound, I::point(expected), "pure limit: {context}");
            }
        }
    }
}
