//! Invented pure properties. All heat quantities are per actual gram of core.

use fchem_elements::{Rational, RationalInterval};
use fchem_rung_meso::melt_window::recipes::{
    Coverage::{self, CanMiss, Covers, Unresolved},
    Duty, MAX_WINDOWS, Recipes, Scale,
};
use fchem_rung_meso::melt_window::{Component, Window};

fn n(i: i128) -> Rational {
    Rational::integer(i)
}
fn ratio(a: i128, b: i128) -> Rational {
    Rational::new(a, b).unwrap()
}
fn scale(error_g: Rational) -> Scale {
    Scale {
        batch_g: n(100),
        step_g: n(1),
        error_g,
    }
}
fn feeds() -> [Component; 2] {
    let a = Component {
        molar_mass_g_mol: n(100),
        melting_k: n(300),
        fusion_j_g: n(200),
    };
    [
        a,
        Component {
            melting_k: n(320),
            ..a
        },
    ]
}
fn duty(c: i128, t: i128, q: i128) -> Duty {
    Duty {
        cold_k: n(c),
        hot_k: n(t),
        minimum_j_g: n(q),
    }
}
fn pair() -> [Duty; 2] {
    [duty(250, 310, 110), duty(310, 330, 65)]
}

fn bands(ans: &Recipes) -> Vec<(u32, u32, Coverage, Coverage)> {
    ans.bands
        .iter()
        .map(|b| (b.low, b.high, b.pooled, b.separate))
        .collect()
}

#[test]
fn both_windows_must_hold_on_one_recipe_at_every_allowed_weighing() {
    let scale = scale(ratio(1, 2));
    let ans = scale.recipes(feeds(), &pair()).unwrap();
    assert_eq!(ans.batch_steps, 100);
    assert_eq!(
        bands(&ans),
        [
            (1, 12, CanMiss, CanMiss),
            (13, 14, Covers, CanMiss),
            (15, 55, CanMiss, CanMiss),
            (56, 67, CanMiss, Covers),
            (68, 99, CanMiss, CanMiss)
        ]
    );
    let row = &ans.bands[1].example;
    assert_eq!((row.tick, row.first_g, row.second_g), (13, n(13), n(87)));
    assert_eq!(
        row.first_share,
        RationalInterval::new(ratio(1, 8), ratio(27, 200)).unwrap()
    );
    // An active set in moles, 72-digit arithmetic. The first window is
    // worst at 12.5 g, the second at 13.5 g. Do not add these extrema.
    for (m, q, sep) in [
        (&row.minima[0], 116.10401831723094, 25),
        (&row.minima[1], 74.60766021739058, 173),
    ] {
        assert!(m.pooled_j_g.lo() <= q && q <= m.pooled_j_g.hi());
        assert!(m.pooled_j_g.hi() - m.pooled_j_g.lo() < 1e-9);
        assert_eq!(m.separate_j_g, n(sep));
    }
    let wider = Scale {
        error_g: n(2),
        ..scale
    }
    .recipes(feeds(), &pair())
    .unwrap();
    assert_eq!(
        bands(&wider),
        [
            (2, 56, CanMiss, CanMiss),
            (57, 65, CanMiss, Covers),
            (66, 98, CanMiss, CanMiss)
        ]
    );
}

#[test]
fn an_interior_shortfall_splits_the_range_but_a_gap_between_ticks_does_not() {
    let duties = [duty(285, 301, 10)];
    let scale = scale(n(10));
    let ans = scale.recipes(feeds(), &duties).unwrap();
    assert_eq!(
        bands(&ans),
        [
            (10, 14, CanMiss, CanMiss),
            (15, 15, CanMiss, Covers),
            (16, 47, Covers, Covers),
            (48, 77, CanMiss, Covers),
            (78, 90, Covers, Covers)
        ]
    );
    let [first, second] = feeds();
    let window = Window {
        first,
        second,
        cold_k: n(285),
        hot_k: n(301),
        first_share: RationalInterval::new(ratio(48, 100), ratio(68, 100)).unwrap(),
    }
    .compare()
    .unwrap();
    // Tick 58. Both error extremes pass, but some interior mixtures
    // are entirely liquid before warming, leaving zero heat to collect.
    assert!(
        window.witnesses[..2]
            .iter()
            .all(|w| w.pooled_j_g.lo() > 14.)
    );
    assert_eq!(window.pooled_j_g.min.hi(), 0.);
    let sparse = Scale {
        step_g: n(50),
        error_g: n(0),
        ..scale
    }
    .recipes(feeds(), &duties)
    .unwrap();
    assert_eq!(
        bands(&sparse),
        [(0, 0, CanMiss, CanMiss), (1, 2, Covers, Covers)]
    );
}

#[test]
fn exact_inclusive_boundaries_and_one_setting_among_a_billion() {
    let scale = Scale {
        batch_g: n(1),
        step_g: ratio(1, 1_000_000_000),
        error_g: n(0),
    };
    let ans = scale
        .recipes(feeds(), &[duty(250, 310, 120), duty(310, 330, 80)])
        .unwrap();
    let ok = ans
        .bands
        .iter()
        .filter(|b| b.separate == Covers)
        .collect::<Vec<_>>();
    assert_eq!(ok.len(), 1);
    assert_eq!((ok[0].low, ok[0].high), (600_000_000, 600_000_000));
    assert_eq!(ok[0].example.first_g, ratio(3, 5));
    // Both feeds completely melt. The exact heat equals the target
    // throughout, which a subtraction of floating bounds cannot decide.
    let ans = scale.recipes(feeds(), &[duty(250, 340, 200)]).unwrap();
    assert_eq!(bands(&ans), [(0, 1_000_000_000, Covers, Covers)]);
    let none = scale.recipes(feeds(), &[duty(250, 340, 201)]).unwrap();
    assert_eq!(bands(&none), [(0, 1_000_000_000, CanMiss, CanMiss)]);
}

#[test]
fn numerical_ties_are_open_and_cannot_hide_a_definite_miss() {
    let scale = Scale {
        step_g: ratio(25, 2),
        ..scale(n(0))
    };
    let mut ask = duty(250, 310, 0);
    ask.minimum_j_g = "116.1040183172309447856688987".parse().unwrap();
    let ans = scale.recipes(feeds(), &[ask]).unwrap();
    assert!(bands(&ans).contains(&(1, 1, Unresolved, CanMiss)));
    for asks in [[ask, duty(250, 340, 201)], [duty(250, 340, 201), ask]] {
        let ans = scale.recipes(feeds(), &asks).unwrap();
        assert_eq!(bands(&ans), [(0, 8, CanMiss, CanMiss)]);
    }
}

#[test]
fn scaling_swapping_and_independent_mass_corners_agree_with_direct_windows() {
    let feeds = [
        Component {
            molar_mass_g_mol: n(138),
            fusion_j_g: n(164),
            ..feeds()[0]
        },
        feeds()[1],
    ];
    let scale = Scale {
        batch_g: ratio(37, 3),
        step_g: ratio(1, 3),
        error_g: ratio(1, 7),
    };
    let asks = [duty(253, 306, 90), duty(295, 318, 11)];
    let ans = scale.recipes(feeds, &asks).unwrap();
    let larger = Scale {
        batch_g: n(259),
        step_g: n(7),
        error_g: n(3),
    }
    .recipes(feeds, &asks)
    .unwrap();
    assert_eq!(bands(&ans), bands(&larger));
    let swap = scale.recipes([feeds[1], feeds[0]], &asks).unwrap();
    assert_eq!(
        bands(&ans),
        swap.bands
            .iter()
            .rev()
            .map(|b| (37 - b.high, 37 - b.low, b.pooled, b.separate))
            .collect::<Vec<_>>()
    );
    assert!(ans.bands.len() > 1);
    let mut count = 0;
    for band in ans.bands {
        for k in band.low..=band.high {
            count += 1;
            assert_eq!(k, count);
            let x = 7 * i128::from(k);
            let y = 259 - x;
            let lo = ratio(x - 3, x + y);
            let hi = ratio(x + 3, x + y);
            for a in [x - 3, x, x + 3] {
                for b in [y - 3, y, y + 3] {
                    assert!(lo <= ratio(a, a + b) && ratio(a, a + b) <= hi);
                }
            }
            let mut pool = true;
            let mut separate = true;
            for d in asks {
                let w = Window {
                    first: feeds[0],
                    second: feeds[1],
                    cold_k: d.cold_k,
                    hot_k: d.hot_k,
                    first_share: RationalInterval::new(lo, hi).unwrap(),
                }
                .compare()
                .unwrap();
                let q = d.minimum_j_g.numerator() as f64;
                assert!(w.pooled_j_g.min.hi() < q || w.pooled_j_g.min.lo() > q);
                assert!(w.separate_j_g.min.hi() < q || w.separate_j_g.min.lo() > q);
                pool &= w.pooled_j_g.min.lo() > q;
                separate &= w.separate_j_g.min.lo() > q;
            }
            assert_eq!(band.pooled, if pool { Covers } else { CanMiss });
            assert_eq!(band.separate, if separate { Covers } else { CanMiss });
        }
    }
    assert_eq!(count, 36);
}

#[test]
fn pure_only_settings_do_not_encounter_a_eutectic_in_the_gap() {
    let mut d = duty(250, 310, 200);
    d.cold_k = "276.129388919280713".parse().unwrap();
    let identical = [feeds()[0]; 2];
    let coarse = Scale {
        step_g: n(100),
        ..scale(n(0))
    };
    assert_eq!(
        bands(&coarse.recipes(identical, &[d]).unwrap()),
        [(0, 1, Covers, Covers)]
    );
    let err = scale(n(0)).recipes(identical, &[d]).unwrap_err();
    assert!(err.reason.contains("eutectic"));
    assert!(
        coarse
            .recipes(feeds(), &[duty(300, 330, 50)])
            .unwrap_err()
            .reason
            .contains("pure melting")
    );
}

#[test]
fn no_clipping_below_zero_and_no_partial_lists_for_bad_inputs() {
    let one = Scale {
        step_g: n(50),
        ..scale(n(49))
    };
    assert_eq!(
        bands(&one.recipes(feeds(), &[duty(250, 340, 0)]).unwrap()),
        [(1, 1, Covers, Covers)]
    );
    let s = scale(n(0));
    for bad in [
        scale(n(-1)),
        scale(n(50)),
        Scale { step_g: n(0), ..s },
        Scale {
            batch_g: n(-1),
            ..s
        },
        Scale { step_g: n(3), ..s },
        Scale {
            step_g: ratio(1, 100_000_000),
            ..s
        },
        Scale {
            batch_g: n(3),
            error_g: ratio(4, 3),
            ..s
        },
    ] {
        assert!(bad.recipes(feeds(), &pair()).is_err());
    }
    for ask in [
        vec![],
        vec![pair()[0]; MAX_WINDOWS + 1],
        vec![pair()[1], duty(250, 301, -1)],
        vec![duty(300, 301, 1)],
        vec![duty(250, 250, 1)],
    ] {
        let err = s.recipes(feeds(), &ask).unwrap_err();
        assert_eq!(err.code.as_str(), "FCHEM-RUNG-OUT-OF-DOMAIN");
        assert!(!err.next_actions.is_empty());
    }
}
