//! fc-bd-001-aibjf: the heat that one layer takes up from skin, against three closed formulas and another solver.

use fchem_rung_meso::touch::{Answer, Contact, Layer, Melting};

/// The foam of `docs/delivery/FW-73/scenario.toml` without its phase-change material.
const PLAIN: Layer = Layer {
    thickness_m: 0.025,
    conductivity_w_m_k: 0.039,
    density_kg_m3: 118.2,
    heat_capacity_j_kg_k: 1620.0,
    melting: None,
};
const TOUCH: Contact = Contact {
    start_c: 22.0,
    skin_c: 34.0,
    resistance_m2_k_w: 0.03,
};

/// That foam with a tenth of its mass as a material that melts around `middle_c`, as in the scenario.
fn with_pcm(middle_c: f64, fusion_j_g: f64) -> Layer {
    Layer {
        melting: Some(Melting {
            onset_c: middle_c - 1.315,
            end_c: middle_c + 1.315,
            heat_j_kg: 0.1 * fusion_j_g * 1000.0,
        }),
        ..PLAIN
    }
}

/// The answer, after a look at whether it lies within its own error of `right` and within `most` J/m².
fn close(
    name: &str,
    layer: &Layer,
    contact: &Contact,
    seconds: f64,
    right: f64,
    most: f64,
) -> Answer {
    let answer = layer.after(contact, seconds).unwrap();
    let off = (answer.moment.heat_j_m2 - right).abs();
    println!("{name}, {seconds} s: {answer:?}, off by {off}");
    assert!(off <= answer.error_j_m2, "{name}: off by {off}: {answer:?}");
    assert!(off <= most, "{name}: off by {off}: {answer:?}");
    answer
}

/// Carslaw and Jaeger: a half-space whose surface exchanges heat through a resistance. Heat reaches 100 mm of foam only
/// after more than a minute, so its back does not matter.
#[test]
fn a_thick_layer_behind_a_resistance_follows_the_formula() {
    let layer = Layer {
        thickness_m: 0.1,
        ..PLAIN
    };
    // ΔT k² R / α · (exp(u²) erfc(u) − 1 + 2u/√π) with u = √(α t) / (R k), evaluated with Python's math.erfc.
    let answer = close("half-space", &layer, &TOUCH, 60.0, 6_858.386_498, 10.0);
    assert_eq!(answer.moment.melted, 0.0);
    // The same formula gives the heat at 54 s, and the flow is the difference over 6 s.
    let off = (answer.moment.flow_w_m2 - 73.581_916).abs();
    assert!(off <= answer.flow_error_w_m2.min(0.05), "{answer:?}");
    // 34 °C - 0.03 m² K/W · 73.581916 W/m²
    let off = (answer.moment.surface_c - 31.792_543).abs();
    assert!(off < 0.0015, "{answer:?}");
}

/// Without a resistance the heat is 2 ΔT √(k ρ c t / π), however thick the layer is. After one second only the front
/// 0.5 mm are warm, so cells that divide a whole metre would be far too coarse.
#[test]
fn a_short_touch_of_a_very_thick_layer_is_resolved() {
    let contact = Contact {
        resistance_m2_k_w: 0.0,
        ..TOUCH
    };
    for thickness_m in [0.1, 1.0, 10.0] {
        let layer = Layer {
            thickness_m,
            ..PLAIN
        };
        let answer = close("thick layer", &layer, &contact, 1.0, 1_170.131_995, 1.0);
        assert_eq!(answer.moment.surface_c, contact.skin_c);
        // The heat grows with √t, so the last tenth of the second brings 1 - √0.9 of it.
        let off = (answer.moment.flow_w_m2 - 600.473_148).abs();
        assert!(off <= answer.flow_error_w_m2, "{answer:?}");
    }
}

/// Neumann's solution for a front that melts into a colder solid. The first calculations have cells much thicker than the
/// melted layer. They all miss it, so they agree with each other and not with the formula.
#[test]
fn a_melted_layer_thinner_than_a_cell_is_in_the_stated_error() {
    let contact = Contact {
        resistance_m2_k_w: 0.0,
        ..TOUCH
    };
    // k (T_s - T_m) exp(-λ²) / erf(λ) - k (T_m - T_0) exp(-λ²) / erfc(λ) = √π ρ α L λ, heat 2 k (T_s - T_m) / erf(λ) · √(t / (π α))
    for (melting_c, heat_j_kg, right, flow, most) in [
        (32.0, 15_000.0, 7_390.962, 126.427, 5.0),
        (33.0, 24_000.0, 7_260.884, 124.202, 10.0),
        (33.8, 60_000.0, 6_883.865, 117.752, 60.0),
    ] {
        let layer = Layer {
            thickness_m: 0.05,
            melting: Some(Melting {
                onset_c: melting_c,
                end_c: melting_c,
                heat_j_kg,
            }),
            ..PLAIN
        };
        let answer = close("thin melted layer", &layer, &contact, 30.0, right, most);
        let off = (answer.moment.flow_w_m2 - flow).abs();
        assert!(off <= answer.flow_error_w_m2, "off by {off}: {answer:?}");
        assert!(answer.moment.melted > 0.0, "{answer:?}");
    }
}

/// Neumann's solution for a front that melts into a solid at its melting point, half of whose mass melts with 200 J/g.
#[test]
fn a_sharp_melting_front_follows_the_formula() {
    let layer = Layer {
        thickness_m: 0.05,
        melting: Some(Melting {
            onset_c: 28.0,
            end_c: 28.0,
            heat_j_kg: 100_000.0,
        }),
        ..PLAIN
    };
    let contact = Contact {
        start_c: 28.0,
        resistance_m2_k_w: 0.0,
        ..TOUCH
    };
    // 2 k ΔT / erf(λ) · √(t / (π α)) with √π λ exp(λ²) erf(λ) = c ΔT / L.
    let answer = close("melting front", &layer, &contact, 1800.0, 102_963.067, 50.0);
    // The heat above 28 °C is small beside the heat of fusion, so the melted depth is close to heat / (ρ L).
    let front = answer.moment.heat_j_m2 / (PLAIN.density_kg_m3 * 100_000.0) / layer.thickness_m;
    let melted = answer.moment.melted;
    assert!(
        melted < front && front < 1.06 * melted,
        "{melted} against {front}"
    );
}

/// A material with a huge heat of fusion and hardly any heat capacity melts in a thin layer of a few cells, so the heat is
/// known less well. The stated error says so.
#[test]
fn a_front_of_a_few_cells_has_a_large_stated_error() {
    let layer = Layer {
        thickness_m: 0.05,
        heat_capacity_j_kg_k: 200.0,
        melting: Some(Melting {
            onset_c: 33.0,
            end_c: 33.0,
            heat_j_kg: 1e6,
        }),
        ..PLAIN
    };
    let contact = Contact {
        start_c: 33.0,
        resistance_m2_k_w: 0.0,
        ..TOUCH
    };
    // Neumann's solution again.
    let answer = close("thin front", &layer, &contact, 60.0, 23_521.3, 500.0);
    assert!(
        answer.error_j_m2 > 0.05 * answer.moment.heat_j_m2,
        "{answer:?}"
    );
}

/// `docs/delivery/BD-554/slab.py` solves the same equations with implicit steps. The values are its heats for three foams
/// of the FW-77 study with 100, 200 and 400 cells, extrapolated to steps and cells of size zero.
#[test]
fn another_solver_gives_the_same_heat() {
    for (middle_c, fusion_j_g, right) in [
        (23.8, 87.5, [8584.70, 60_084.47]),
        (28.8, 150.0, [8013.53, 59_409.65]),
        (34.1, 237.5, [6858.39, 45_815.46]),
    ] {
        let layer = with_pcm(middle_c, fusion_j_g);
        for (seconds, right) in [60.0, 1800.0].into_iter().zip(right) {
            close("study foam", &layer, &TOUCH, seconds, right, 10.0);
        }
    }
}

/// The stated error covers what cells of half the size change, for layers and contacts of many kinds.
#[test]
fn the_error_covers_what_finer_cells_change() {
    let gel = Layer {
        thickness_m: 0.003,
        conductivity_w_m_k: 0.6,
        density_kg_m3: 1050.0,
        heat_capacity_j_kg_k: 3500.0,
        melting: None,
    };
    let aerogel = Layer {
        thickness_m: 0.01,
        conductivity_w_m_k: 0.015,
        density_kg_m3: 100.0,
        heat_capacity_j_kg_k: 1000.0,
        melting: None,
    };
    let wax = Layer {
        thickness_m: 0.005,
        conductivity_w_m_k: 0.2,
        density_kg_m3: 850.0,
        heat_capacity_j_kg_k: 2000.0,
        melting: Some(Melting {
            onset_c: 27.0,
            end_c: 27.5,
            heat_j_kg: 200_000.0,
        }),
    };
    let cold = Contact {
        start_c: -80.0,
        ..TOUCH
    };
    let direct = Contact {
        resistance_m2_k_w: 0.0,
        ..TOUCH
    };
    let mut asked = 0;
    for layer in [
        PLAIN,
        with_pcm(24.0, 100.0),
        with_pcm(33.0, 250.0),
        gel,
        aerogel,
        wax,
    ] {
        for contact in [TOUCH, cold, direct] {
            for seconds in [5.0, 600.0] {
                let answer = layer.after(&contact, seconds).unwrap();
                let Some(finer) = layer.touched(&contact, seconds, 2 * answer.cells) else {
                    continue;
                };
                let change = (finer.heat_j_m2 - answer.moment.heat_j_m2).abs();
                assert!(
                    change <= answer.error_j_m2,
                    "{layer:?} {contact:?} {seconds} s: {change} against {answer:?}"
                );
                asked += 1;
            }
        }
    }
    // Seven answers have the finest cells that the limit on steps allows.
    assert_eq!(asked, 29);
}

/// The heat flow is a mean over the last tenth of the time. When a layer warms through within it, the heat at the end is
/// known well with any cells, but the heat before is not.
#[test]
fn the_flow_of_a_layer_that_has_just_warmed_through_is_known() {
    let wax = Layer {
        thickness_m: 0.002,
        conductivity_w_m_k: 0.2,
        density_kg_m3: 850.0,
        heat_capacity_j_kg_k: 2000.0,
        melting: Some(Melting {
            onset_c: 33.0,
            end_c: 33.0,
            heat_j_kg: 200_000.0,
        }),
    };
    let contact = Contact {
        start_c: 33.0,
        skin_c: 34.0,
        resistance_m2_k_w: 0.0,
    };
    // 850 kg/m³ · 2 mm · (2 J/(g K) · 1 K + 200 J/g). Neumann's front reaches the back after 1706 s, and has let
    // 336870.615 J/m² through after 0.9 · 1842 s.
    let answer = close("wax", &wax, &contact, 1842.0, 343_400.0, 35.0);
    assert_eq!(answer.moment.melted, 1.0);
    let right = (343_400.0 - 336_870.615) / 184.2;
    let off = (answer.moment.flow_w_m2 - right).abs();
    assert!(off <= answer.flow_error_w_m2, "off by {off}: {answer:?}");
    assert!(answer.flow_error_w_m2 < 0.15 * right, "{answer:?}");
}

/// The heat grows with time and never exceeds what the layer can hold at the temperature of the skin.
#[test]
fn a_layer_warms_through_and_then_takes_up_no_more() {
    let layer = with_pcm(28.8, 150.0);
    // 118.2 kg/m³ · 25 mm · (1.62 J/(g K) · 12 K + 0.1 · 150 J/g)
    let most = 118.2 * 0.025 * (1620.0 * 12.0 + 15_000.0);
    assert!((layer.most_j_m2(&TOUCH) - most).abs() < 1e-6);
    let mut before = 0.0;
    for seconds in [1.0, 60.0, 1800.0, 7200.0, 28_800.0, 604_800.0] {
        let answer = layer.after(&TOUCH, seconds).unwrap();
        let heat = answer.moment.heat_j_m2;
        println!("{seconds} s: {answer:?}");
        assert!(
            before < heat || most - heat < 1e-5 * most,
            "{seconds} s: {heat} after {before}"
        );
        assert!(heat <= most * (1.0 + 1e-9), "{seconds} s: {heat}");
        before = heat;
    }
    let week = layer.after(&TOUCH, 604_800.0).unwrap();
    assert!(
        (week.moment.heat_j_m2 - most).abs() <= week.error_j_m2,
        "{week:?}"
    );
    assert_eq!(week.moment.melted, 1.0);
    assert!((week.moment.surface_c - TOUCH.skin_c).abs() < 1e-3);
}

/// What is liquid before the touch takes up no heat of fusion. The share counts it, also in the part that no heat has
/// reached yet.
#[test]
fn liquid_at_the_start_adds_no_heat() {
    let liquid = Layer {
        thickness_m: 0.1,
        ..with_pcm(18.0, 150.0)
    };
    let plain = Layer {
        melting: None,
        ..liquid
    };
    let [with, without] = [liquid, plain].map(|layer| layer.after(&TOUCH, 60.0).unwrap());
    assert!((with.moment.heat_j_m2 - without.moment.heat_j_m2).abs() < 1e-6);
    assert_eq!([with.moment.melted, without.moment.melted], [1.0, 0.0]);
    // Half of the melting range lies below the start.
    let half = Layer {
        thickness_m: 0.1,
        ..with_pcm(22.0, 150.0)
    };
    let melted = half.after(&TOUCH, 1.0).unwrap().moment.melted;
    assert!((0.5..0.52).contains(&melted), "{melted}");
}

/// A thin sheet that conducts well needs too many steps for a night. A short touch of it works.
#[test]
fn a_calculation_with_too_many_steps_is_not_started() {
    let foil = Layer {
        thickness_m: 1e-4,
        conductivity_w_m_k: 10.0,
        density_kg_m3: 2000.0,
        heat_capacity_j_kg_k: 700.0,
        melting: None,
    };
    let thick_cover = Contact {
        resistance_m2_k_w: 2.0,
        ..TOUCH
    };
    assert_eq!(foil.after(&thick_cover, 28_800.0), None);
    assert!(foil.after(&thick_cover, 0.1).is_some());
}

/// Invalid contact, time, layer, melting, or overflowing inputs return `None` instead of nonfinite or negative outputs.
/// Equal temperatures, zero resistance, sharp/zero-latent transitions, and warmer contacts remain supported.
#[test]
fn invalid_or_overflowing_inputs_are_refused() {
    let layers = [PLAIN, with_pcm(28.8, 150.0)];
    let bad_temps = [
        (34.0, 22.0),
        (28.8, 28.79),
        (f64::NAN, 34.0),
        (22.0, f64::NAN),
        (f64::INFINITY, 34.0),
        (f64::NEG_INFINITY, 34.0),
        (22.0, f64::INFINITY),
        (22.0, f64::NEG_INFINITY),
    ];
    let bad_seconds = [0.0, -10.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let bad_resistances = [-0.01, -0.5, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let equal = Contact {
        start_c: 28.8,
        skin_c: 28.8,
        ..TOUCH
    };
    for layer in layers {
        for (start_c, skin_c) in bad_temps {
            let contact = Contact {
                start_c,
                skin_c,
                ..TOUCH
            };
            assert_eq!(layer.touched(&contact, 60.0, 16), None);
            assert_eq!(layer.after(&contact, 60.0), None);
        }
        for seconds in bad_seconds {
            for contact in [TOUCH, equal] {
                assert_eq!(layer.touched(&contact, seconds, 16), None);
                assert_eq!(layer.after(&contact, seconds), None);
            }
        }
        for resistance_m2_k_w in bad_resistances {
            let contact = Contact {
                resistance_m2_k_w,
                ..TOUCH
            };
            assert_eq!(layer.touched(&contact, 60.0, 16), None);
            assert_eq!(layer.after(&contact, 60.0), None);
        }

        // Equal temperatures take up no heat with zero error and preserve the initial melted share.
        let expected_melted = if layer.melting.is_some() { 0.5 } else { 0.0 };
        let moment = layer.touched(&equal, 60.0, 16).unwrap();
        assert_eq!(moment.heat_j_m2, 0.0);
        assert_eq!(moment.flow_w_m2, 0.0);
        assert_eq!(moment.surface_c, equal.skin_c);
        assert!(
            (moment.melted - expected_melted).abs() < 1e-12,
            "{moment:?}"
        );
        let answer = layer.after(&equal, 60.0).unwrap();
        assert_eq!(answer.moment.heat_j_m2, 0.0);
        assert_eq!(answer.moment.flow_w_m2, 0.0);
        assert_eq!(answer.moment.surface_c, equal.skin_c);
        assert!(
            (answer.moment.melted - expected_melted).abs() < 1e-12,
            "{answer:?}"
        );
        assert_eq!(answer.error_j_m2, 0.0);
        assert_eq!(answer.flow_error_w_m2, 0.0);

        // Zero resistance and warmer skin still take up positive finite heat with nonnegative errors.
        let direct = Contact {
            resistance_m2_k_w: 0.0,
            ..TOUCH
        };
        for contact in [TOUCH, direct] {
            let warm_moment = layer.touched(&contact, 60.0, 16).unwrap();
            assert!(warm_moment.heat_j_m2 > 0.0 && warm_moment.flow_w_m2 > 0.0);
            let warm = layer.after(&contact, 60.0).unwrap();
            assert!(warm.moment.heat_j_m2 > 0.0 && warm.moment.flow_w_m2 > 0.0);
            assert!(warm.error_j_m2 >= 0.0 && warm.flow_error_w_m2 >= 0.0);
            if contact.resistance_m2_k_w == 0.0 {
                assert_eq!(warm.moment.surface_c, contact.skin_c);
            }
            if layer.melting.is_some() {
                assert!(warm.moment.melted > 0.0);
            } else {
                assert_eq!(warm.moment.melted, 0.0);
            }
        }
    }

    // Nonpositive/nonfinite basic layer properties and invalid melting spans/heats are refused.
    let bad_positive = [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let mut bad_layers = Vec::new();
    for bad in bad_positive {
        bad_layers.push(Layer {
            thickness_m: bad,
            ..PLAIN
        });
        bad_layers.push(Layer {
            conductivity_w_m_k: bad,
            ..PLAIN
        });
        bad_layers.push(Layer {
            density_kg_m3: bad,
            ..PLAIN
        });
        bad_layers.push(Layer {
            heat_capacity_j_kg_k: bad,
            ..PLAIN
        });
    }
    for melting in [
        Melting {
            onset_c: 30.0,
            end_c: 26.0,
            heat_j_kg: 15_000.0,
        },
        Melting {
            onset_c: 30.0,
            end_c: 26.0,
            heat_j_kg: 2_000.0,
        },
        Melting {
            onset_c: f64::NAN,
            end_c: 30.0,
            heat_j_kg: 15_000.0,
        },
        Melting {
            onset_c: 26.0,
            end_c: f64::INFINITY,
            heat_j_kg: 15_000.0,
        },
        Melting {
            onset_c: 27.485,
            end_c: 30.115,
            heat_j_kg: -15_000.0,
        },
        Melting {
            onset_c: 27.485,
            end_c: 30.115,
            heat_j_kg: f64::NAN,
        },
        Melting {
            onset_c: 27.485,
            end_c: 30.115,
            heat_j_kg: f64::INFINITY,
        },
    ] {
        bad_layers.push(Layer {
            melting: Some(melting),
            ..PLAIN
        });
    }
    for layer in bad_layers {
        assert_eq!(layer.touched(&TOUCH, 60.0, 16), None, "{layer:?}");
        assert_eq!(layer.after(&TOUCH, 60.0), None, "{layer:?}");
    }

    // Arithmetic overflows in follow or refine never return a nonfinite answer.
    let overflow_cases = [
        (
            Layer {
                thickness_m: 1e308,
                ..PLAIN
            },
            TOUCH,
            60.0,
        ),
        (
            Layer {
                density_kg_m3: 1e200,
                heat_capacity_j_kg_k: 1e200,
                ..PLAIN
            },
            TOUCH,
            60.0,
        ),
        (
            Layer {
                thickness_m: 1e-200,
                conductivity_w_m_k: 1e300,
                ..PLAIN
            },
            TOUCH,
            60.0,
        ),
        (
            PLAIN,
            Contact {
                start_c: -1e308,
                skin_c: 1e308,
                ..TOUCH
            },
            60.0,
        ),
        (
            Layer {
                melting: Some(Melting {
                    onset_c: -1e308,
                    end_c: 1e308,
                    heat_j_kg: 15_000.0,
                }),
                ..PLAIN
            },
            TOUCH,
            60.0,
        ),
        (PLAIN, TOUCH, 1e-320),
    ];
    for (layer, contact, seconds) in overflow_cases {
        assert_eq!(layer.touched(&contact, seconds, 16), None);
        assert_eq!(layer.after(&contact, seconds), None);
    }
    // `follow` stays finite here, but `refine`'s `flow_error_w_m2` divides by `LAST * seconds` and overflows.
    let refine_overflow = Layer {
        thickness_m: 1.0,
        conductivity_w_m_k: 1e100,
        density_kg_m3: 1e100,
        heat_capacity_j_kg_k: 1.0,
        melting: None,
    };
    let extreme_contact = Contact {
        start_c: 0.0,
        skin_c: 2e107,
        resistance_m2_k_w: 0.0,
    };
    assert_eq!(refine_overflow.after(&extreme_contact, 1e-200), None);

    // Sharp transitions (`onset_c == end_c`) and zero-latent melting remain accepted.
    let sharp = Layer {
        melting: Some(Melting {
            onset_c: 28.0,
            end_c: 28.0,
            heat_j_kg: 15_000.0,
        }),
        ..PLAIN
    };
    let zero_latent = Layer {
        melting: Some(Melting {
            onset_c: 28.0,
            end_c: 28.0,
            heat_j_kg: 0.0,
        }),
        ..PLAIN
    };
    let plain_answer = PLAIN.after(&TOUCH, 60.0).unwrap();
    let sharp_answer = sharp.after(&TOUCH, 60.0).unwrap();
    let zero_answer = zero_latent.after(&TOUCH, 60.0).unwrap();
    assert!(sharp_answer.moment.heat_j_m2 > plain_answer.moment.heat_j_m2);
    assert!(sharp_answer.moment.melted > 0.0);
    assert!((zero_answer.moment.heat_j_m2 - plain_answer.moment.heat_j_m2).abs() < 1e-9);
    assert_eq!(zero_answer.moment.melted, 0.0);
}
