//! Synthetic binary phase diagrams. No measured material properties.

use fchem_elements::{Rational, RationalInterval, enclosure::Interval};
use fchem_rung_meso::melt_window::{Comparison, Component, Site, Window};

fn n(x: i128) -> Rational {
    Rational::integer(x)
}

fn support(lo: i128, hi: i128) -> RationalInterval {
    RationalInterval::new(
        Rational::new(lo, 100).unwrap(),
        Rational::new(hi, 100).unwrap(),
    )
    .unwrap()
}

fn pair(cold: i128, hot: i128) -> Window {
    let first = Component {
        molar_mass_g_mol: n(100),
        melting_k: n(300),
        fusion_j_g: n(200),
    };
    Window {
        first,
        second: Component {
            melting_k: n(320),
            ..first
        },
        first_share: support(10, 90),
        cold_k: n(cold),
        hot_k: n(hot),
    }
}

fn check(x: Interval, target: f64) {
    assert!(
        x.lo() <= target && x.hi() >= target,
        "{x:?} excludes {target}"
    );
    assert!(x.hi() - x.lo() < 2e-9, "{x:?}");
}

#[test]
fn the_maximum_advantage_is_inside_the_recipe_range() {
    // At the last crystal of B, equal molar masses give w_A = 1 - s_B.
    // The separate capsules melt only A. The pool then melts both.
    let answer = pair(250, 310).compare().unwrap();
    assert_eq!(answer.comparison, Comparison::PooledHigher);
    check(answer.gain_j_g.min, 20.);
    check(answer.gain_j_g.max, 156.93516837342784);
    check(answer.separate_j_g.min, 20.);
    check(answer.separate_j_g.max, 180.);
    check(answer.pooled_j_g.max, 200.);
    assert_eq!(answer.witnesses.len(), 3);
    let row = answer
        .witnesses
        .iter()
        .find(|r| r.site == Site::HotSecond)
        .unwrap();
    check(row.first_share, 0.21532415813286077);
    check(row.cold.liquid, 0.);
    check(row.hot.liquid, 1.);
    check(row.hot.separate_liquid, 0.21532415813286077);
    check(row.hot.second_liquid, 0.7846758418671392);
    check(row.gain_j_g, 156.93516837342784);
    // A marginal range subtraction would falsely leave a possible loss.
    assert!(answer.pooled_j_g.min.hi() < answer.separate_j_g.max.lo());
}

#[test]
fn already_liquid_material_can_reverse_the_sign() {
    let mut question = pair(295, 310);
    let a = question.compare().unwrap();
    assert_eq!(a.comparison, Comparison::BothSigns);
    assert!(a.gain_j_g.min.hi() < -170. && a.gain_j_g.max.lo() > 60.);
    question.first_share = support(50, 75);
    let a = question.compare().unwrap();
    assert_eq!(a.comparison, Comparison::SeparateHigher);
    check(a.gain_j_g.min, -150.);
    check(a.gain_j_g.max, -100.);
    for row in &a.witnesses {
        check(row.pooled_j_g, 0.);
        check(row.cold.liquid, 1.);
        check(row.hot.liquid, 1.);
        check(row.cold.separate_liquid, 0.);
    }
    question.first_share = support(50, 50);
    let a = question.compare().unwrap();
    assert_eq!(a.witnesses.len(), 1);
    check(a.pooled_j_g.max, 0.);
    check(a.separate_j_g.min, 100.);
}

#[test]
fn both_ends_favor_mixing_but_the_middle_can_tie() {
    let a = pair(290, 295).compare().unwrap();
    assert_eq!(a.witnesses.len(), 6);
    assert_eq!(a.comparison, Comparison::PooledOrEqual);
    for w in &a.witnesses[..2] {
        assert!(w.gain_j_g.lo() > 0.);
    }
    check(a.gain_j_g.min, 0.);
    for row in &a.witnesses[2..4] {
        check(row.cold.liquid, 1.);
        check(row.hot.liquid, 1.);
        check(row.gain_j_g, 0.);
    }
}

#[test]
fn ties_survive_a_whole_composition_range_and_unequal_latent_heats() {
    for (cold, hot) in [(250, 270), (250, 340), (340, 350)] {
        let mut w = pair(cold, hot);
        w.second.fusion_j_g = n(260);
        let answer = w.compare().unwrap();
        assert_eq!(answer.comparison, Comparison::Equal);
        assert_eq!(answer.gain_j_g.max, Interval::point(0.));
        assert_eq!(answer.gain_j_g.min, Interval::point(0.));
        if cold == 250 && hot == 340 {
            check(answer.pooled_j_g.min, 206.);
            check(answer.separate_j_g.max, 254.);
        }
    }
}

#[test]
fn the_lever_rule_converts_moles_back_to_grams() {
    let mut w = pair(250, 310);
    w.second.molar_mass_g_mol = n(200);
    let a = w.compare().unwrap();
    let kink = a
        .witnesses
        .iter()
        .find(|r| r.site == Site::HotSecond)
        .unwrap();
    check(kink.first_share, 0.23784116833491917);
    check(a.gain_j_g.max, 152.43176633301617);
    w.first_share = support(10, 60);
    let left = w.compare().unwrap();
    std::mem::swap(&mut w.first, &mut w.second);
    w.first_share = support(40, 90);
    let right = w.compare().unwrap();
    for (p, q) in [
        (left.pooled_j_g, right.pooled_j_g),
        (left.separate_j_g, right.separate_j_g),
        (left.gain_j_g, right.gain_j_g),
    ] {
        assert!(p.min.intersect(q.min).is_some());
        assert!(p.max.intersect(q.max).is_some());
    }
    assert_eq!(left.comparison, right.comparison);
    check(right.gain_j_g.max, 152.43176633301617);
}

#[test]
fn an_absent_feed_cannot_melt_or_impose_a_coexistence_refusal() {
    for (share, hot) in [(0, 300), (100, 320)] {
        let mut w = pair(250, hot);
        w.first_share = support(share, share);
        let a = w.compare().unwrap();
        assert_eq!(a.comparison, Comparison::Equal);
        check(a.pooled_j_g.max, if share == 0 { 0. } else { 200. });
    }
    let mut w = pair(250, 310);
    w.first_share = support(0, 100);
    let a = w.compare().unwrap();
    assert_eq!(a.comparison, Comparison::PooledOrEqual);
    check(a.gain_j_g.min, 0.);
    check(a.gain_j_g.max, 156.93516837342784);
    w.cold_k = n(295);
    w.hot_k = n(340);
    let a = w.compare().unwrap();
    assert_eq!(a.comparison, Comparison::SeparateOrEqual);
    check(a.gain_j_g.min, -200.);
    check(a.gain_j_g.max, 0.);
}

#[test]
fn refuse_pure_and_eutectic_coexistence_instead_of_assigning_a_fraction() {
    for w in [pair(300, 310), pair(295, 320)] {
        let err = w.compare().unwrap_err();
        assert!(err.reason.contains("pure melting"));
        assert!(err.next_actions[0].contains("phase fractions"));
    }
    // Symmetric solids, s_A = s_B = 1/2 at 1/T = 1/300 + R ln(2)/20000.
    let mut w = pair(250, 310);
    w.second = w.first;
    w.cold_k = "276.129388919280713".parse().unwrap();
    let err = w.compare().unwrap_err();
    assert!(err.reason.contains("eutectic"));
    w.cold_k = n(276);
    w.hot_k = n(277);
    w.first_share = support(50, 50);
    check(w.compare().unwrap().pooled_j_g.min, 200.);
    // The exact input is strictly below a pure point but the floating
    // conversion cannot support a finite saturation ratio.
    w.hot_k = "299.9999999999999999".parse().unwrap();
    assert!(w.compare().unwrap_err().reason.contains("liquidus"));
}

#[test]
fn reject_invalid_units_and_support_before_arithmetic() {
    let good = pair(250, 310);
    let bad_mass = Component {
        molar_mass_g_mol: n(0),
        ..good.first
    };
    let bad_melt = Component {
        melting_k: n(-1),
        ..good.first
    };
    let bad_heat = Component {
        fusion_j_g: n(0),
        ..good.first
    };
    for w in [
        pair(0, 310),
        pair(310, 310),
        pair(320, 310),
        Window {
            first_share: support(-1, 90),
            ..good
        },
        Window {
            first_share: support(10, 101),
            ..good
        },
        Window {
            first: bad_mass,
            ..good
        },
        Window {
            second: bad_melt,
            ..good
        },
        Window {
            second: bad_heat,
            ..good
        },
    ] {
        let err = w.compare().unwrap_err();
        assert_eq!(err.code.as_str(), "FCHEM-RUNG-OUT-OF-DOMAIN");
        assert!(!err.next_actions.is_empty());
    }
}

#[test]
fn a_trace_component_is_never_rounded_away_for_the_separate_heat() {
    let mut w = pair(250, 310);
    let huge = i128::MAX;
    w.first_share = RationalInterval::point(Rational::new(huge - 1, huge).unwrap());
    let a = w.compare().unwrap();
    check(a.separate_j_g.max, 200.);
    assert!(a.gain_j_g.min.lo() > 0.);
    check(a.gain_j_g.min, 200.0 / (huge as f64));
    w.second.fusion_j_g = n(huge);
    let a = w.compare().unwrap();
    // Exponential underflow is not a proof of a strict ordering.
    assert_eq!(a.comparison, Comparison::Unresolved);
    assert!(a.gain_j_g.min.contains_zero());
    assert!(a.gain_j_g.max.hi() > 0.);
}
