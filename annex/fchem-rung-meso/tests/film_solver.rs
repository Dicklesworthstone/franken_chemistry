//! Independent controls for conservative finite-chain temporal evolution.
//!
//! These controls exercise the numerical solver. They do not close the physical
//! partition MMS or establish an endpoint-admission or certified error bound.

use fchem_elements::RefusalCode;
use fchem_rung_meso::film_migration::solver::{
    ChainRates, TimeControl, integrate, integrate_with_upper_bounds,
};

fn fixed_step(step: f64) -> TimeControl {
    // Loose local-error controls isolate the time-discretization order; the
    // maximum step prevents the adaptive controller from changing the mesh.
    TimeControl::new(step, step, 1.0e-12, 1.0, 1.0, 1.0e-12, 100_000).unwrap()
}

fn adaptive(relative: f64) -> TimeControl {
    TimeControl::new(1.0, 8.0, 1.0e-12, relative, 1.0e-13, 1.0e-12, 100_000).unwrap()
}

fn order_tolerance() -> f64 {
    let ledger = include_str!("../../../crates/fchem-vv/fchem-gate-tolerances.toml");
    let section = ledger
        .split("[gate.\"G-VV-CG1-02\"]")
        .nth(1)
        .unwrap()
        .split("[gate.")
        .next()
        .unwrap();
    section
        .lines()
        .find_map(|line| {
            line.strip_prefix("bound")
                .and_then(|rest| rest.split_once('='))
                .map(|(_, value)| value.split('#').next().unwrap().trim().parse().unwrap())
        })
        .unwrap()
}

#[test]
fn two_reservoir_exchange_matches_independent_closed_form_and_face_amount() {
    let rates = ChainRates::new(vec![3.0], vec![1.0]).unwrap();
    let control = fixed_step(0.005);
    let result = integrate(&rates, &[2.0, 3.0], 2.0, &control).unwrap();
    // dm0/dt = -3*m0 + m1, m0+m1=5. The equilibrium is 5/4 and
    // the one nonzero eigenvalue is -4, independently of the CN algorithm.
    let expected_left = 1.25 + 0.75 * f64::exp(-8.0);
    assert!((result.final_mass_kg()[0] - expected_left).abs() < 1.0e-7);
    assert!((result.final_mass_kg()[1] - (5.0 - expected_left)).abs() < 1.0e-7);
    assert!((result.edge_transfers_kg()[0] - (2.0 - expected_left)).abs() < 1.0e-7);
    assert_eq!(result.initial_mass_kg(), &[2.0, 3.0]);
    assert_eq!(result.elapsed_s(), 2.0);
    assert!(result.max_mass_balance_relative_error() <= control.mass_balance_relative_tolerance());
    assert!(result.max_node_balance_relative_error() <= control.mass_balance_relative_tolerance());
    assert!(result.accumulated_local_error_estimate_kg() > 0.0);
    assert!(result.maximum_accepted_step_s() <= control.max_step_s());
    assert_eq!(
        result.attempted_steps(),
        result.accepted_steps() + result.rejected_steps()
    );
}

#[test]
fn irreversible_receiver_keeps_every_departed_amount_in_the_chain() {
    let rates = ChainRates::new(vec![2.0, 3.0], vec![0.0, 0.0]).unwrap();
    let result = integrate(&rates, &[1.0, 0.0, 0.0], 1.0, &fixed_step(0.001)).unwrap();
    // Sequential first-order transfer 0 -> 1 -> 2, with node 2 absorbing.
    let left = f64::exp(-2.0);
    let middle = 2.0 * (f64::exp(-2.0) - f64::exp(-3.0));
    let right = 1.0 - left - middle;
    for (actual, expected) in result.final_mass_kg().iter().zip([left, middle, right]) {
        assert!(actual >= &0.0);
        assert!((actual - expected).abs() < 1.0e-7);
    }
    assert!((result.edge_transfers_kg()[0] - (middle + right)).abs() < 1.0e-7);
    assert!((result.edge_transfers_kg()[1] - right).abs() < 1.0e-7);
}

#[test]
fn temporal_error_is_second_order_for_an_independent_finite_chain_eigenmode() {
    let nodes = 7;
    let rate = 1.75;
    let wave = std::f64::consts::PI / nodes as f64;
    let eigenvalue = 4.0 * rate * f64::sin(wave * 0.5).powi(2);
    let mode: Vec<f64> = (0..nodes)
        .map(|i| f64::cos(wave * (i as f64 + 0.5)))
        .collect();
    let initial: Vec<f64> = mode.iter().map(|v| 1.0 + 0.2 * v).collect();
    let rates = ChainRates::new(vec![rate; nodes - 1], vec![rate; nodes - 1]).unwrap();
    let duration = 2.0;
    // This is the exact discrete spatial eigenmode of the sealed path graph;
    // it isolates temporal order, without a spatial-reference solver.
    let exact: Vec<f64> = mode
        .iter()
        .map(|v| 1.0 + 0.2 * f64::exp(-eigenvalue * duration) * v)
        .collect();
    let mut errors = Vec::new();
    for step in [0.5, 0.25, 0.125, 0.0625] {
        let result = integrate(&rates, &initial, duration, &fixed_step(step)).unwrap();
        assert_eq!(result.rejected_steps(), 0);
        let error = result
            .final_mass_kg()
            .iter()
            .zip(&exact)
            .map(|(actual, expected)| (actual - expected).abs())
            .fold(0.0, f64::max);
        errors.push(error);
    }
    let tolerance = order_tolerance();
    let orders: Vec<f64> = errors
        .windows(2)
        .map(|error| f64::ln(error[0] / error[1]) / f64::ln(2.0))
        .collect();
    for order in &orders {
        assert!(
            (order - 2.0).abs() <= tolerance,
            "errors={errors:?}, orders={orders:?}"
        );
    }
    assert!((orders[1] - orders[2]).abs() <= tolerance);
}

/// A film of 50 µm with a coefficient of 1e-12 m²/s on 32 cells, and a foil that holds as much. Everything is even within
/// hours. Then about 730 equal steps follow, and each repeats the rounding of the one before.
#[test]
fn a_year_of_fast_exchange_closes_as_well_as_a_day() {
    let cells = 32;
    let inside = 1.0e-12 / (5.0e-5_f64 / 32.0).powi(2);
    let mut forward = vec![inside; cells];
    let mut reverse = forward.clone();
    forward[cells - 1] = 2.0 * inside;
    reverse[cells - 1] = 2.0 * inside / 32.0;
    let rates = ChainRates::new(forward, reverse).unwrap();
    let mut initial = vec![1.0 / 32.0; cells];
    initial.push(0.0);
    let control = TimeControl::new(1.0, 43_200.0, 1.0e-3, 1.0e-6, 1.0e-12, 1.0e-12, 100_000);
    let year = integrate(&rates, &initial, 365.0 * 86_400.0, &control.unwrap()).unwrap();
    let (foil, film) = year.final_mass_kg().split_last().unwrap();
    assert!((foil - 0.5).abs() < 1.0e-10, "{foil}");
    for cell in film {
        assert!((cell - 0.5 / 32.0).abs() < 1.0e-11, "{cell}");
    }
    let errors = [
        year.max_mass_balance_relative_error(),
        year.max_node_balance_relative_error(),
    ];
    assert!(errors.iter().all(|error| *error < 1.0e-13), "{errors:?}");

    // No step closes to 1e-18, however short it is.
    let control = TimeControl::new(1.0, 43_200.0, 1.0e-3, 1.0e-6, 1.0e-12, 1.0e-18, 100_000);
    let refused = integrate(&rates, &initial, 86_400.0, &control.unwrap()).unwrap_err();
    assert!(refused.reason.contains("balance"), "{refused:?}");
    let advice = &refused.next_actions[0];
    assert!(
        advice.starts_with("Raise the balance tolerance"),
        "{advice}"
    );
}

#[test]
fn oversized_step_is_rejected_without_clipping_a_depleting_species() {
    let rates = ChainRates::new(vec![1.0], vec![0.0]).unwrap();
    let control = TimeControl::new(8.0, 8.0, 1.0e-12, 1.0e-7, 1.0e-13, 1.0e-12, 100_000).unwrap();
    let result = integrate(&rates, &[1.0, 0.0], 8.0, &control).unwrap();
    assert!(result.positivity_rejections() > 0);
    assert!(result.error_rejections() > 0);
    assert!(result.final_mass_kg().iter().all(|mass| *mass >= 0.0));
    assert!(result.final_mass_kg()[0] > 0.0);
    assert!((result.final_mass_kg()[0] - f64::exp(-8.0)).abs() < 1.0e-6);
    assert!(result.max_mass_balance_relative_error() <= control.mass_balance_relative_tolerance());
    assert!(result.max_node_balance_relative_error() <= control.mass_balance_relative_tolerance());
}

#[test]
fn tightening_local_error_control_improves_an_independent_transient() {
    let rates = ChainRates::new(vec![3.0], vec![1.0]).unwrap();
    let loose = integrate(&rates, &[1.0, 0.0], 0.7, &adaptive(1.0e-4)).unwrap();
    let tight = integrate(&rates, &[1.0, 0.0], 0.7, &adaptive(1.0e-9)).unwrap();
    let exact = 0.25 + 0.75 * f64::exp(-2.8);
    let loose_error = (loose.final_mass_kg()[0] - exact).abs();
    let tight_error = (tight.final_mass_kg()[0] - exact).abs();
    assert!(tight_error < loose_error / 10.0);
    assert!(tight.accepted_steps() > loose.accepted_steps());
    assert!(tight.error_rejections() > 0);
    assert!(
        tight.accumulated_local_error_estimate_kg() < loose.accumulated_local_error_estimate_kg()
    );
}

#[test]
fn an_upper_domain_bound_rejects_coarse_overshoot_even_with_positive_rhs() {
    let rates = ChainRates::new(vec![1.0, 1.0], vec![1.0, 1.0]).unwrap();
    let control = fixed_step(100.0);
    let initial = [1.0, 1.0, 0.99];
    // For a nearly uniform state, a large CN step can have positive RHS but
    // overshoot 1 kg at the initially depleted endpoint. Check all trial states,
    // including the coarse comparison, before any applicability claim.
    let unrestricted = integrate(&rates, &initial, 100.0, &control).unwrap();
    let bounded =
        integrate_with_upper_bounds(&rates, &initial, 100.0, &control, &[1.0; 3]).unwrap();
    assert_eq!(unrestricted.positivity_rejections(), 0);
    assert_eq!(unrestricted.accepted_steps(), 1);
    assert!(bounded.bounds_rejections() > 0);
    assert!(bounded.accepted_steps() > unrestricted.accepted_steps());
    assert!(bounded.final_mass_kg().iter().all(|mass| *mass <= 1.0));
    assert_eq!(bounded.elapsed_s(), 100.0);
}

#[test]
fn zero_transport_and_zero_duration_return_exact_identity_states() {
    let control = adaptive(1.0e-6);
    let isolated = ChainRates::new(vec![], vec![]).unwrap();
    let immobile = ChainRates::new(vec![0.0, 0.0], vec![0.0, 0.0]).unwrap();
    let mobile = ChainRates::new(vec![3.0, 2.0], vec![1.0, 4.0]).unwrap();
    for (rates, initial, duration) in [
        (&isolated, vec![0.125], 1.0e9),
        (&immobile, vec![0.125, 0.25, 0.5], 1.0e9),
        (&mobile, vec![0.0, 0.0, 0.0], 1.0e9),
        (&mobile, vec![0.125, 0.25, 0.5], 0.0),
    ] {
        let result = integrate(rates, &initial, duration, &control).unwrap();
        assert_eq!(result.final_mass_kg(), initial);
        assert!(result.edge_transfers_kg().iter().all(|flow| *flow == 0.0));
        assert_eq!(result.elapsed_s(), duration);
        assert_eq!(result.accepted_steps(), 0);
        assert_eq!(result.attempted_steps(), 0);
        assert_eq!(result.accumulated_local_error_estimate_kg(), 0.0);
        assert_eq!(result.max_mass_balance_relative_error(), 0.0);
    }
}

#[test]
fn directed_rates_and_initial_states_validate_the_numerical_domain() {
    for (forward, reverse) in [
        (vec![1.0], vec![]),
        (vec![-1.0], vec![0.0]),
        (vec![f64::NAN], vec![0.0]),
        (vec![0.0], vec![f64::INFINITY]),
        (vec![f64::MAX; 2], vec![f64::MAX; 2]),
        (vec![1.0; 258], vec![1.0; 258]),
    ] {
        assert_eq!(
            ChainRates::new(forward, reverse).unwrap_err().code,
            RefusalCode::NetworkDomain
        );
    }
    assert_eq!(
        ChainRates::new(vec![0.0; 257], vec![0.0; 257])
            .unwrap()
            .node_count(),
        258
    );
    let rates = ChainRates::new(vec![1.0], vec![2.0]).unwrap();
    assert_eq!(rates.forward_s_inv(), &[1.0]);
    assert_eq!(rates.reverse_s_inv(), &[2.0]);
    for (initial, duration) in [
        (vec![], 1.0),
        (vec![1.0], 1.0),
        (vec![-1.0, 2.0], 1.0),
        (vec![f64::NAN, 2.0], 1.0),
        (vec![f64::MAX, f64::MAX], 1.0),
        (vec![1.0, 2.0], f64::INFINITY),
        (vec![1.0, 2.0], -1.0),
    ] {
        assert_eq!(
            integrate(&rates, &initial, duration, &adaptive(1.0e-6))
                .unwrap_err()
                .code,
            RefusalCode::NetworkDomain
        );
    }
    for bounds in [
        vec![],
        vec![1.0],
        vec![0.5, 2.0],
        vec![1.0, f64::NAN],
        vec![1.0, -1.0],
    ] {
        assert_eq!(
            integrate_with_upper_bounds(&rates, &[1.0, 2.0], 1.0, &adaptive(1.0e-6), &bounds)
                .unwrap_err()
                .code,
            RefusalCode::NetworkDomain
        );
    }
}

#[test]
fn numerical_controls_and_exhausted_budgets_refuse_without_a_partial_result() {
    for values in [
        (0.0, 1.0, 1.0e-6, 1.0e-6, 1.0e-9, 1.0e-12, 100),
        (1.0, f64::INFINITY, 1.0e-6, 1.0e-6, 1.0e-9, 1.0e-12, 100),
        (1.0, 1.0, 2.0, 1.0e-6, 1.0e-9, 1.0e-12, 100),
        (2.0, 1.0, 1.0e-6, 1.0e-6, 1.0e-9, 1.0e-12, 100),
        (1.0, 1.0, 1.0e-6, 2.0, 1.0e-9, 1.0e-12, 100),
        (1.0, 1.0, 1.0e-6, 1.0e-6, 0.0, 1.0e-12, 100),
        (1.0, 1.0, 1.0e-6, 1.0e-6, 1.0e-9, 1.0e-11, 100),
        (1.0, 1.0, 1.0e-6, 1.0e-6, 1.0e-9, 1.0e-12, 0),
        (1.0, 1.0, 1.0e-6, 1.0e-6, 1.0e-9, 1.0e-12, 100_001),
    ] {
        assert!(
            TimeControl::new(
                values.0, values.1, values.2, values.3, values.4, values.5, values.6
            )
            .is_err()
        );
    }
    let rates = ChainRates::new(vec![1.0], vec![0.0]).unwrap();
    let attempts = TimeControl::new(0.001, 0.001, 1.0e-12, 1.0, 1.0, 1.0e-12, 1).unwrap();
    let error = integrate(&rates, &[1.0, 0.0], 1.0, &attempts).unwrap_err();
    assert_eq!(error.code, RefusalCode::NetworkDomain);
    assert!(error.reason.contains("exhausted"));
    let no_subdivision = TimeControl::new(4.0, 4.0, 4.0, 1.0, 1.0, 1.0e-12, 100).unwrap();
    let error = integrate(&rates, &[1.0, 0.0], 4.0, &no_subdivision).unwrap_err();
    assert_eq!(error.code, RefusalCode::NetworkDomain);
    assert!(error.reason.contains("negative CN"));
}

/// Independent cosine series for the retained fraction of a uniform slab with
/// a sealed face and a perfect sink at the opposite face (`fc-bd-001-lvzvy`).
fn slab_sink_retained_fraction(fourier: f64) -> f64 {
    let pi = std::f64::consts::PI;
    (0..200_u32)
        .map(|m| {
            let odd = 2.0 * f64::from(m) + 1.0;
            let p = odd * 0.5 * pi;
            8.0 / (pi * pi * odd * odd) * (-p * p * fourier).exp()
        })
        .sum()
}

/// A 50 µm film on 32 cells with D = 1e-12 m²/s emptying into a perfect sink
/// for 30 days finishes well within 100,000 tries, matches the analytical
/// series early on, keeps every cell nonnegative, and closes balances to 1e-12.
#[test]
fn a_fast_film_emptying_into_a_perfect_sink_finishes_within_100000_tries() {
    let cells = 32;
    let thickness_m = 5.0e-5_f64;
    let d_m2_s = 1.0e-12_f64;
    let inside = d_m2_s / (thickness_m / cells as f64).powi(2);
    let mut forward = vec![inside; cells];
    let mut reverse = vec![inside; cells];
    forward[cells - 1] = 2.0 * inside;
    reverse[cells - 1] = 0.0;
    let rates = ChainRates::new(forward, reverse).unwrap();
    let mut initial = vec![1.0 / cells as f64; cells];
    initial.push(0.0);
    let control =
        TimeControl::new(1.0, 43_200.0, 1.0e-3, 1.0e-6, 1.0e-12, 1.0e-12, 100_000).unwrap();

    for early_s in [200.0, 1_000.0] {
        let early = integrate(&rates, &initial, early_s, &control).unwrap();
        let (sink, film) = early.final_mass_kg().split_last().unwrap();
        let film_sum: f64 = film.iter().sum();
        let fourier = d_m2_s * early_s / (thickness_m * thickness_m);
        let expected_film = slab_sink_retained_fraction(fourier);
        assert!(
            (film_sum - expected_film).abs() < 1.0e-3,
            "t={early_s}s: film={film_sum} expected={expected_film}"
        );
        assert!(
            (sink - (1.0 - expected_film)).abs() < 1.0e-3,
            "t={early_s}s: sink={sink} expected={}",
            1.0 - expected_film
        );
        assert!(early.max_mass_balance_relative_error() <= 1.0e-12);
        assert!(early.max_node_balance_relative_error() <= 1.0e-12);
    }

    let thirty_days = integrate(&rates, &initial, 30.0 * 86_400.0, &control).unwrap();
    assert!(
        thirty_days.attempted_steps() <= 100_000,
        "used {} attempts",
        thirty_days.attempted_steps()
    );
    assert!(thirty_days.final_mass_kg().iter().all(|m| *m >= 0.0));
    let (sink, film) = thirty_days.final_mass_kg().split_last().unwrap();
    let film_sum: f64 = film.iter().sum();
    assert!(film_sum < 1.0e-12, "film still holds {film_sum}");
    assert!((sink - 1.0).abs() < 1.0e-12, "sink holds {sink}");
    assert!(
        thirty_days.max_mass_balance_relative_error() <= 1.0e-12,
        "mass balance {}",
        thirty_days.max_mass_balance_relative_error()
    );
    assert!(
        thirty_days.max_node_balance_relative_error() <= 1.0e-12,
        "node balance {}",
        thirty_days.max_node_balance_relative_error()
    );
}

#[test]
fn exhausted_attempt_advice_matches_whether_the_limit_is_reached() {
    let rates = ChainRates::new(vec![1.0], vec![0.0]).unwrap();
    let below_cap = TimeControl::new(0.001, 0.001, 1.0e-12, 1.0, 1.0, 1.0e-12, 10).unwrap();
    let err_below = integrate(&rates, &[1.0, 0.0], 1.0, &below_cap).unwrap_err();
    assert_eq!(err_below.code, RefusalCode::NetworkDomain);
    let advice_below = &err_below.next_actions[0];
    assert!(advice_below.contains("fewer cells"), "{advice_below}");
    assert!(advice_below.contains("shorter time"), "{advice_below}");
    assert!(advice_below.contains("more tries"), "{advice_below}");
    assert!(advice_below.contains("100000"), "{advice_below}");

    let at_cap = TimeControl::new(0.001, 0.001, 1.0e-12, 1.0, 1.0, 1.0e-12, 100_000).unwrap();
    let err_at_cap = integrate(&rates, &[1.0, 0.0], 1_000.0, &at_cap).unwrap_err();
    assert_eq!(err_at_cap.code, RefusalCode::NetworkDomain);
    let advice_at_cap = &err_at_cap.next_actions[0];
    assert!(advice_at_cap.contains("fewer cells"), "{advice_at_cap}");
    assert!(advice_at_cap.contains("shorter time"), "{advice_at_cap}");
    assert!(advice_at_cap.contains("100000"), "{advice_at_cap}");
    assert!(!advice_at_cap.contains("more tries"), "{advice_at_cap}");
}

fn seeded_next(seed: &mut u64) -> u64 {
    // Fixed xorshift64* generator, seed retained in every failing assertion.
    *seed ^= *seed >> 12;
    *seed ^= *seed << 25;
    *seed ^= *seed >> 27;
    seed.wrapping_mul(2_685_821_657_736_338_717)
}

#[test]
fn seeded_closed_inventories_and_their_mirrors_close_every_node_and_face() {
    let mut seed = 0x1900_3c10_5ed0_2026_u64;
    let control = fixed_step(0.01);
    for case in 0..256 {
        let case_seed = seed;
        let nodes = 2 + (seeded_next(&mut seed) % 9) as usize;
        let forward: Vec<f64> = (0..nodes - 1)
            .map(|_| (seeded_next(&mut seed) % 257) as f64 / 64.0)
            .collect();
        let reverse: Vec<f64> = (0..nodes - 1)
            .map(|_| (seeded_next(&mut seed) % 257) as f64 / 64.0)
            .collect();
        let mut initial: Vec<f64> = (0..nodes)
            .map(|i| {
                if i % 3 == 0 {
                    0.0
                } else {
                    (seeded_next(&mut seed) % 1024) as f64 / 1024.0
                }
            })
            .collect();
        initial[0] = 0.25;
        let total: f64 = initial.iter().sum();
        let rates = ChainRates::new(forward.clone(), reverse.clone()).unwrap();
        let result = integrate(&rates, &initial, 0.25, &control)
            .unwrap_or_else(|error| panic!("case={case}, seed={case_seed:#x}: {error:?}"));
        let mirrored_rates = ChainRates::new(
            reverse.into_iter().rev().collect(),
            forward.into_iter().rev().collect(),
        )
        .unwrap();
        let mirrored_initial: Vec<f64> = initial.iter().copied().rev().collect();
        let mirrored = integrate(&mirrored_rates, &mirrored_initial, 0.25, &control)
            .unwrap_or_else(|error| panic!("mirror case={case}, seed={case_seed:#x}: {error:?}"));
        assert!(
            result.final_mass_kg().iter().all(|mass| *mass >= 0.0),
            "case={case}, seed={case_seed:#x}"
        );
        assert!(
            result.max_mass_balance_relative_error() <= control.mass_balance_relative_tolerance(),
            "case={case}, seed={case_seed:#x}"
        );
        assert!(
            result.max_node_balance_relative_error() <= control.mass_balance_relative_tolerance(),
            "case={case}, seed={case_seed:#x}"
        );
        for (node, &initial_mass) in initial.iter().enumerate() {
            let incoming = if node > 0 {
                result.edge_transfers_kg()[node - 1]
            } else {
                0.0
            };
            let outgoing = result.edge_transfers_kg().get(node).copied().unwrap_or(0.0);
            let reconstructed = initial_mass + incoming - outgoing;
            assert!(
                (result.final_mass_kg()[node] - reconstructed).abs() / total
                    <= control.mass_balance_relative_tolerance(),
                "node={node}, case={case}, seed={case_seed:#x}"
            );
            assert!(
                (result.final_mass_kg()[node] - mirrored.final_mass_kg()[nodes - 1 - node]).abs()
                    / total
                    <= control.mass_balance_relative_tolerance(),
                "mirror node={node}, case={case}, seed={case_seed:#x}"
            );
        }
        for edge in 0..nodes - 1 {
            assert!(
                (result.edge_transfers_kg()[edge] + mirrored.edge_transfers_kg()[nodes - 2 - edge])
                    .abs()
                    / total
                    <= control.mass_balance_relative_tolerance(),
                "mirror edge={edge}, case={case}, seed={case_seed:#x}"
            );
        }
    }
}
