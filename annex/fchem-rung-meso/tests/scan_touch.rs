//! fc-bd-001-azgys. Supplied curves are synthetic. Use the same contact for every shape.

use fchem_rung_meso::touch::{Contact, Layer, Melting, ScannedLayer};

const PLAIN: Layer = Layer {
    thickness_m: 0.020,
    conductivity_w_m_k: 0.04,
    density_kg_m3: 100.0,
    heat_capacity_j_kg_k: 1500.0,
    melting: None,
};

const CONTACT: Contact = Contact {
    start_c: 25.85,
    skin_c: 27.85,
    resistance_m2_k_w: 0.03,
};

fn two_peaks(first: f64, second: f64) -> ScannedLayer {
    let profile = [
        (25.85, 0.0),
        (26.85, first),
        (27.85, 0.0),
        (28.85, second),
        (29.85, 0.0),
    ];
    ScannedLayer::new(PLAIN, &profile).unwrap()
}

fn near(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-9 * b.abs().max(1.0), "{a} vs {b}");
}

#[test]
fn exact_integrals_at_and_between_peaks_include_sensible_heat() {
    let scan = two_peaks(7500.0, 2500.0);
    for (offset, excess) in [
        (-2.0, 0.0),
        (0.0, 0.0),
        (0.5, 937.5),
        (1.0, 3750.0),
        (1.5, 6562.5),
        (2.0, 7500.0),
        (2.5, 7812.5),
        (3.0, 8750.0),
        (3.5, 9687.5),
        (4.0, 10000.0),
        (8.0, 10000.0),
    ] {
        let t = 25.85 + offset;
        let h = 1500.0 * offset + excess;
        near(scan.enthalpy_j_kg(t), h);
        near(scan.temperature_c(h), t);
        near(scan.transition_share(t), excess / 10000.0);
    }
    near(scan.most_j_m2(&CONTACT), 21000.0);
    near(two_peaks(2000.0, 6000.0).most_j_m2(&CONTACT), 10000.0);
    // The first half of the early peak has already been consumed.
    near(
        scan.most_j_m2(&Contact {
            start_c: 26.85,
            ..CONTACT
        }),
        10500.0,
    );
}

#[test]
fn stable_inverse_through_flat_gaps_and_narrow_falling_sides() {
    let curve = ScannedLayer::new(
        PLAIN,
        &[
            (-1.0, 0.0),
            (0.0, 0.0),
            (0.01, 1e6),
            (0.02, 0.0),
            (4.0, 0.0),
            (5.0, 200.0),
            (8.0, 200.0),
            (9.0, 0.0),
        ],
    )
    .unwrap();
    near(curve.transition_heat_j_kg(), 10800.0);
    let mut previous = -1.0e10;
    for i in -2000..=10000 {
        let t = f64::from(i) / 1000.0;
        let h = curve.enthalpy_j_kg(t);
        assert!(h > previous);
        previous = h;
        near(curve.temperature_c(h), t);
        near(
            curve.enthalpy_j_kg(curve.temperature_c(h + 0.125)),
            h + 0.125,
        );
    }
}

#[test]
fn flat_excess_gives_the_old_uniform_and_plain_limits() {
    let uniform = Layer {
        melting: Some(Melting {
            onset_c: 25.85,
            end_c: 29.85,
            heat_j_kg: 10000.0,
        }),
        ..PLAIN
    };
    let scan = ScannedLayer::new(PLAIN, &[(25.85, 2500.0), (29.85, 2500.0)]).unwrap();
    near(scan.most_j_m2(&CONTACT), 16000.0);
    for seconds in [0.25, 60.0, 600.0] {
        let a = scan.touched(&CONTACT, seconds, 32).unwrap();
        let b = uniform.touched(&CONTACT, seconds, 32).unwrap();
        near(a.heat_j_m2, b.heat_j_m2);
        near(a.flow_w_m2, b.flow_w_m2);
        near(a.melted, b.melted);
        // Within the flat interval, excess and total enthalpy have a fixed ratio.
        near(a.melted * 20000.0, a.heat_j_m2 * 2500.0 / 4000.0);
        for (start_c, skin_c, share) in [(20.0, 24.0, 0.0), (30.0, 34.0, 1.0)] {
            let touch = Contact {
                start_c,
                skin_c,
                ..CONTACT
            };
            let hot = scan.touched(&touch, seconds, 32).unwrap();
            let plain = PLAIN.touched(&touch, seconds, 32).unwrap();
            near(hot.heat_j_m2, plain.heat_j_m2);
            near(hot.melted, share);
        }
    }
}

#[test]
fn one_step_accounts_for_all_and_only_the_reached_mass() {
    // One cell in the reached depth, already part way through a transition.
    let touch = Contact {
        start_c: 26.85,
        ..CONTACT
    };
    let scan = two_peaks(7500.0, 2500.0);
    let seconds = 0.01;
    let depth = 8.0 * f64::sqrt(seconds * 0.04 / (100.0 * 1500.0));
    assert!(depth < PLAIN.thickness_m);
    let q = seconds / (0.03 + 0.5 * depth / 0.04);
    let h = 5250.0 + q / (depth * 100.0);
    let extra = h - 1500.0 * (scan.temperature_c(h) - 25.85) - 3750.0;
    let now = scan.touched(&touch, seconds, 1).unwrap();
    near(now.heat_j_m2, q);
    near(now.melted, 0.375 + extra * (depth / 0.02) / 10000.0);
}

#[test]
fn a_smaller_earlier_peak_can_win_the_contact_and_the_order_can_reverse() {
    let early = two_peaks(6000.0, 2000.0);
    let late = two_peaks(2000.0, 8000.0);
    let swapped = two_peaks(2000.0, 6000.0);
    near(swapped.transition_heat_j_kg(), early.transition_heat_j_kg());
    near(swapped.most_j_m2(&CONTACT), late.most_j_m2(&CONTACT));
    assert!(early.most_j_m2(&CONTACT) > late.most_j_m2(&CONTACT));
    let hot = Contact {
        skin_c: 31.0,
        ..CONTACT
    };
    assert!(early.most_j_m2(&hot) < late.most_j_m2(&hot));
    for time in [1.0, 20.0, 60.0] {
        let a = early.touched(&CONTACT, time, 96).unwrap();
        let b = late.touched(&CONTACT, time, 96).unwrap();
        let c = swapped.touched(&CONTACT, time, 96).unwrap();
        near(b.heat_j_m2, c.heat_j_m2);
        assert!(a.heat_j_m2 > b.heat_j_m2, "{time}: {a:?} vs {b:?}");
        assert!(a.melted <= 0.75 && b.melted <= 0.2);
        near(b.melted * 10000.0, c.melted * 8000.0);
    }
}

#[test]
fn contact_converges_and_accounts_for_transient_heat() {
    let scan = two_peaks(7500.0, 2500.0);
    let values = [8, 16, 32, 64, 128].map(|n| scan.touched(&CONTACT, 60.0, n).unwrap());
    let finest = values[4].heat_j_m2;
    let changes: Vec<_> = values
        .windows(2)
        .map(|v| (v[1].heat_j_m2 - v[0].heat_j_m2).abs())
        .collect();
    assert!(changes[3] < changes[0] / 8.0, "{changes:?}");
    let found = scan.after(&CONTACT, 60.0).unwrap();
    let m = found.moment;
    assert!((m.heat_j_m2 - finest).abs() <= found.error_j_m2 + changes[3]);
    assert!(m.heat_j_m2 > 0.0 && m.heat_j_m2 <= scan.most_j_m2(&CONTACT));
    assert!(m.melted * 20000.0 < m.heat_j_m2);
    near(m.surface_c + 0.03 * m.flow_w_m2, CONTACT.skin_c);
}

#[test]
fn compare_to_temperature_equation_across_the_heating_curve() {
    // Independent temperature balance, 768 graded cells through the whole
    // thickness, implicit/explicit LSODA, flux integrated at the boundary.
    // Flow is the average over the last tenth, as in the native solver.
    // The 384 -> 768 change in heat and flow is below 0.01% here.
    for (scan, points) in [
        (
            two_peaks(7500.0, 2500.0),
            [
                (1.0, 53.502_078, 49.217_575),
                (60.0, 1_590.150_698, 19.194_878),
                (1800.0, 12_617.745_745, 3.744_821),
            ],
        ),
        (
            two_peaks(2000.0, 6000.0),
            [
                (1.0, 51.403_962, 46.175_117),
                (60.0, 1_265.357_101, 14.077_797),
                (1800.0, 8_404.668_353, 1.853_683),
            ],
        ),
    ] {
        for (seconds, heat, flow) in points {
            let found = scan.after(&CONTACT, seconds).unwrap();
            let m = found.moment;
            let heat_limit = found.error_j_m2 + 0.0025 * heat;
            let flow_limit = found.flow_error_w_m2 + 0.0025 * flow;
            assert!(
                (m.heat_j_m2 - heat).abs() <= heat_limit,
                "{seconds} s: {m:?}, expected {heat} J/m²"
            );
            assert!(
                (m.flow_w_m2 - flow).abs() <= flow_limit,
                "{seconds} s: {m:?}, expected {flow} W/m²"
            );
            near(
                m.surface_c + CONTACT.resistance_m2_k_w * m.flow_w_m2,
                CONTACT.skin_c,
            );
        }
    }
}

#[test]
fn refuse_ambiguous_invalid_or_unresolvable_curves() {
    let linear = [(0.0, 0.0), (1.0, 2.0)];
    for invalid in [
        &[][..],
        &linear[..1],
        &[(0.0, 0.0), (1.0, 0.0)],
        &[(0.0, 1.0), (0.0, 2.0)],
        &[(1.0, 1.0), (0.0, 2.0)],
        &[(0.0, 1.0), (1.0, -1.0)],
        &[(0.0, f64::NAN), (1.0, 1.0)],
        &[(f64::INFINITY, 0.0), (1.0, 2.0)],
        &[(0.0, f64::MAX), (1.0, 1.0)],
    ] {
        assert!(ScannedLayer::new(PLAIN, invalid).is_err(), "{invalid:?}");
    }
    assert!(
        ScannedLayer::new(
            Layer {
                heat_capacity_j_kg_k: 0.0,
                ..PLAIN
            },
            &linear
        )
        .is_err()
    );
    let uniform = Layer {
        melting: Some(Melting {
            onset_c: 0.0,
            end_c: 1.0,
            heat_j_kg: 50.0,
        }),
        ..PLAIN
    };
    assert!(ScannedLayer::new(uniform, &linear).is_err());
    let scan = ScannedLayer::new(PLAIN, &linear).unwrap();
    assert!(scan.transition_share(f64::NAN).is_nan());
    assert!(scan.enthalpy_j_kg(f64::NAN).is_nan());
    assert!(scan.temperature_c(f64::NAN).is_nan());
    assert!(scan.touched(&CONTACT, 60.0, 0).is_none());
    assert!(scan.touched(&CONTACT, 60.0, usize::MAX).is_none());
}
