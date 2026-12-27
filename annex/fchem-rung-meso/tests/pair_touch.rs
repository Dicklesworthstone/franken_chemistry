//! fc-bd-001-a30r7. Synthetic ideal mixtures and a matched bare foam.
#![forbid(unsafe_code)]

use fchem_elements::{Rational, RationalInterval};
use fchem_rung_meso::melt_window::{Component, Window};
use fchem_rung_meso::touch::{Contact, Layer, PairContact};

const FOAM: Layer = Layer {
    thickness_m: 0.001,
    conductivity_w_m_k: 0.04,
    density_kg_m3: 100.0,
    heat_capacity_j_kg_k: 1500.0,
    melting: None,
};

fn component(mass: i128, melt: i128, heat: i128) -> Component {
    Component {
        molar_mass_g_mol: Rational::integer(mass),
        melting_k: Rational::integer(melt),
        fusion_j_g: Rational::integer(heat),
    }
}

fn fraction(n: i128) -> Rational {
    Rational::new(n, 100).unwrap()
}

fn recipe(first: Component, second: Component, percent: i128, cold: i128, hot: i128) -> Window {
    Window {
        first,
        second,
        first_share: RationalInterval::point(fraction(percent)),
        cold_k: Rational::integer(cold),
        hot_k: Rational::integer(hot),
    }
}

fn partial() -> Window {
    recipe(
        component(150, 320, 200),
        component(150, 295, 200),
        80,
        294,
        310,
    )
}

fn symmetric() -> Window {
    let feed = component(100, 310, 200);
    recipe(feed, feed, 50, 280, 316)
}

fn contact(w: Window) -> PairContact {
    PairContact::new(FOAM, w, fraction(30), 0.03).unwrap()
}

fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} vs {expected} within {tolerance}"
    );
}

#[test]
fn constant_temperature_while_a_cell_absorbs_part_of_a_jump() {
    let pair = PairContact::new(FOAM, symmetric(), fraction(30), 0.0).unwrap();
    let te = 1.0 / (1.0 / 310.0 + 8.314_462_618_153_24 * 2.0_f64.ln() / 20_000.0);
    let rise = (te - 280.0) * 1500.0;
    for (arm, t) in [(&pair.pooled, te), (&pair.separate, 310.0)] {
        near(arm.most_j_m2(), 11400.0, 1e-8);
        near(arm.capacity_j_m2(), 6000.0, 1e-8);
        let h = (t - 280.0) * 1500.0;
        for q in [0.0, 1.0, 10_000.0, 42_000.0, 60_000.0] {
            near(arm.temperature_c(h + q).unwrap(), t - 273.15, 1e-10);
        }
        near(arm.temperature_c(h - 1500.0).unwrap(), t - 274.15, 1e-10);
        near(arm.temperature_c(h + 61_500.0).unwrap(), t - 272.15, 1e-10);
        assert!(arm.temperature_c(-1.0).is_none());
        assert!(arm.temperature_c(115_000.0).is_none());
        assert!(arm.temperature_c(f64::NAN).is_none());
    }
    // One explicit step. Heat crosses half a cell of foam, no rear loss.
    let face = (316.0 - 280.0) * 0.25 * 2.0 * 0.04 / 0.001;
    let one = pair.pooled.touched(0.25, 1).unwrap();
    near(one.heat_j_m2, face, 1e-10);
    near(pair.pooled.fusion_j_m2(&one), face - 0.1 * rise, 1e-9);
    near(one.melted * 6000.0, face - 0.1 * rise, 1e-9);
    let cold = pair.separate.touched(0.25, 1).unwrap();
    near(cold.heat_j_m2, face, 1e-10);
    assert_eq!(cold.melted, 0.0);
}

#[test]
fn partial_start_and_single_solid_branch_invert_the_mole_balance() {
    let pair = contact(partial());
    let dissolved =
        |t: f64| 0.2 + 0.2 / (30_000.0 / 8.314_462_618_153_24 * (1.0 / t - 1.0 / 320.0)).exp_m1();
    near(pair.pooled.initial_share(), dissolved(294.0), 1e-12);
    near(pair.pooled.final_share(), dissolved(310.0), 1e-12);
    near(pair.separate.initial_share(), 0.0, 1e-12);
    near(pair.separate.final_share(), 0.2, 1e-12);
    near(pair.pooled.most_j_m2(), 4433.947692535, 1e-7);
    near(pair.separate.most_j_m2(), 3600.0, 1e-7);
    for i in 0..1600 {
        let t = 294.0 + f64::from(i) / 100.0;
        let h = 1500.0 * (t - 294.0) + 60_000.0 * (dissolved(t) - dissolved(294.0));
        near(pair.pooled.temperature_c(h).unwrap(), t - 273.15, 1.01e-6);
    }
    // Just one fifth melts in the separate core. No broadening into a ramp.
    for q in [1.0, 1000.0, 11_999.0] {
        near(
            pair.separate.temperature_c(1500.0 + q).unwrap(),
            21.85,
            1e-10,
        );
    }
}

#[test]
fn separate_leads_early_but_pooled_leads_late() {
    // Independent graded-grid LSODA, face heat is a separately integrated state.
    // See docs/implementation/PAIR_TOUCH.md for the reference and convergence check.
    let pair = contact(partial());
    let swapped = contact(Window {
        first: partial().second,
        second: partial().first,
        first_share: RationalInterval::point(fraction(20)),
        ..partial()
    });
    for (time, expected) in [(1.0, [414.73725, 456.63498]), (180.0, [4433.76539, 3600.0])] {
        let mut heat = [0.0; 2];
        for (i, (arm, reverse)) in [
            (&pair.pooled, &swapped.pooled),
            (&pair.separate, &swapped.separate),
        ]
        .into_iter()
        .enumerate()
        {
            let found = arm.after(time).unwrap();
            let now = found.moment;
            heat[i] = now.heat_j_m2;
            near(heat[i], expected[i], expected[i] * 0.01);
            near(now.surface_c, 36.85 - 0.03 * now.flow_w_m2, 1e-9);
            assert!(arm.fusion_j_m2(&now) <= heat[i] && heat[i] <= arm.most_j_m2());
            assert_eq!(reverse.touched(time, 16), arm.touched(time, 16));
            if time > 1.0 {
                near(heat[i], arm.most_j_m2(), arm.most_j_m2() * 0.01);
            }
        }
        assert_eq!(heat[0] > heat[1], time > 1.0);
    }
    let target = 414.73725;
    let errors = [4, 8, 16, 32, 64]
        .map(|cells| (pair.pooled.touched(1.0, cells).unwrap().heat_j_m2 - target).abs());
    assert!(errors[4] < errors[0] / 10.0, "{errors:?}");
}

#[test]
fn unequal_feeds_melt_in_two_steps_only_while_separated() {
    let w = recipe(
        component(143, 299, 155),
        component(212, 314, 241),
        42,
        282,
        307,
    );
    let pair = PairContact::new(FOAM, w, fraction(38), 0.014).unwrap();
    let first = 0.42 * 155.0;
    let both = first + 0.58 * 241.0;
    near(pair.pooled.initial_share(), 0.0, 1e-12);
    near(pair.pooled.final_share(), 1.0, 1e-12);
    near(pair.separate.final_share(), first / both, 1e-12);
    for (arm, heat) in [(&pair.pooled, both), (&pair.separate, first)] {
        near(arm.most_j_m2(), 0.1 * (1500.0 * 25.0 + 380.0 * heat), 1e-8);
    }
    let hotter = contact(Window {
        hot_k: Rational::integer(320),
        ..w
    });
    for (h, t) in [
        (1500.0 * 17.0 + 100.0, 299.0),
        (1500.0 * 32.0 + 300.0 * first + 100.0, 314.0),
    ] {
        near(hotter.separate.temperature_c(h).unwrap(), t - 273.15, 1e-9);
    }
    let same_melt = contact(symmetric());
    let pooled = same_melt.pooled.touched(1.0, 64).unwrap();
    let separate = same_melt.separate.touched(1.0, 64).unwrap();
    near(pooled.heat_j_m2, 1018.01429, 10.18);
    near(separate.heat_j_m2, 899.16596, 8.99);
    assert!(pooled.heat_j_m2 > separate.heat_j_m2);
}

#[test]
fn absent_inactive_and_spent_material_do_not_generate_contact_heat() {
    for share in [0, 100] {
        let pair = contact(Window {
            first_share: RationalInterval::point(fraction(share)),
            ..symmetric()
        });
        assert_eq!(pair.pooled.touched(1.0, 32), pair.separate.touched(1.0, 32));
    }
    let first = component(110, 315, 203);
    let second = component(142, 315, 161);
    for (cold, hot, initial) in [(272, 278, 0.0), (320, 326, 1.0)] {
        let pair = contact(recipe(first, second, 35, cold, hot));
        let plain = FOAM
            .touched(
                &Contact {
                    start_c: cold as f64 - 273.15,
                    skin_c: hot as f64 - 273.15,
                    resistance_m2_k_w: 0.03,
                },
                1.0,
                32,
            )
            .unwrap();
        for arm in [&pair.pooled, &pair.separate] {
            let found = arm.touched(1.0, 32).unwrap();
            near(found.heat_j_m2, plain.heat_j_m2, 1e-7);
            near(found.melted, initial, 1e-12);
            near(arm.fusion_j_m2(&found), 0.0, 1e-10);
        }
    }
}

#[test]
fn refuse_a_double_loading_ambiguous_endpoints_and_invalid_contacts() {
    use fchem_rung_meso::touch::Melting;
    let already = Layer {
        melting: Some(Melting {
            onset_c: 10.0,
            end_c: 11.0,
            heat_j_kg: 10.0,
        }),
        ..FOAM
    };
    let w = partial();
    for (layer, loading, r) in [
        (FOAM, 0, 0.0),
        (FOAM, 101, 0.0),
        (FOAM, 15, -0.5),
        (FOAM, 40, f64::NAN),
        (already, 20, 0.1),
    ] {
        assert!(PairContact::new(layer, w, fraction(loading), r).is_err());
    }
    for bad in [
        Window {
            cold_k: Rational::integer(295),
            ..w
        },
        Window {
            hot_k: Rational::integer(320),
            ..w
        },
        Window {
            cold_k: Rational::new(2_845_789_160_358_717, 10_000_000_000_000).unwrap(),
            ..symmetric()
        },
        Window {
            first_share: RationalInterval::new(fraction(20), fraction(50)).unwrap(),
            ..w
        },
    ] {
        assert!(PairContact::new(FOAM, bad, fraction(30), 0.03).is_err());
    }
    let pair = contact(w);
    assert!(pair.pooled.after(-1.0).is_none());
    assert!(pair.separate.touched(1.0, 0).is_none());
    assert!(pair.pooled.touched(1.0, usize::MAX).is_none());
}
