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
