//! Analytic controls independent of the frozen gas calculations.
use fchem_rung_meso::virial::{Curve, Order, Pair};
use std::f64::consts::PI;

fn curve(weight: f64, u: &[f64]) -> Curve {
    Curve {
        weight,
        energies_k: u.to_vec(),
    }
}

fn near(got: f64, want: f64) {
    assert!(
        (got - want).abs() < 2e-12 * want.abs().max(1.0),
        "{got} != {want}"
    );
}

fn core(r: f64) -> f64 {
    2.0 * PI * r * r * r / 3.0 * 0.602_214_076
}

#[test]
fn closed_core_constant_shell_and_zero_outside() {
    for order in [Order::Issued, Order::Refined] {
        let u = [curve(1.0, &[35.0; 4])];
        let p = Pair::compile(&[1.2, 2.0, 2.5, 4.0], &u, order).unwrap();
        for t in [0.1, 20.0, 1_000.0, 90_000.0] {
            let state = p.at(t).unwrap();
            near(
                state.b2,
                core(1.2) - (core(4.0) - core(1.2)) * (-35.0 / t).exp_m1(),
            );
            near(state.b2, state.repulsion);
            near(state.attraction, 0.0);
            near(state.mean_energy_b2, state.b2);
        }
        assert_eq!(p.boyle(1.0, 5000.0).unwrap(), None);
    }
}

/// The energy is a billionth of the temperature. A difference of e^x from 1 would keep about seven digits of that.
#[test]
fn a_weak_shell_keeps_its_digits() {
    for order in [Order::Issued, Order::Refined] {
        for u in [1e-6, 1e-9] {
            let p = Pair::compile(&[0.01, 2.0, 4.0], &[curve(1.0, &[u; 3])], order).unwrap();
            for t in [300.0, 1_000.0] {
                let got = p.at(t).unwrap().b2 - core(0.01);
                let want = (core(4.0) - core(0.01)) * -(-u / t).exp_m1();
                assert!(
                    (got / want - 1.0).abs() < 1e-9,
                    "{u} K at {t} K: {got}, not {want}"
                );
            }
        }
    }
}

#[test]
fn mayer_transform_precedes_angular_average() {
    let p = Pair::compile(
        &[1.0, 1.5, 3.0],
        &[curve(0.75, &[10.0; 3]), curve(0.25, &[250.0; 3])],
        Order::Issued,
    )
    .unwrap();
    let s = p.at(50.0).unwrap();
    let shell = core(3.0) - core(1.0);
    near(
        s.b2,
        core(1.0) - shell * (0.75 * (-0.2_f64).exp_m1() + 0.25 * (-5.0_f64).exp_m1()),
    );
    near(s.mean_energy_b2, core(1.0) - shell * (-1.4_f64).exp_m1());
    assert!(s.mean_energy_b2 > s.b2 + 10.0);
}

// U/k_B = 100(2-r) K crosses zero at 2 A. The same straight line
// must be reproduced on an irregular mesh with and without that knot.
fn linear(t: f64, lo: f64, hi: f64) -> f64 {
    let d = t / 100.0;
    let primitive = |r: f64| d * ((r - 2.0) / d).exp() * (r * r - 2.0 * d * r + 2.0 * d * d);
    core(hi) - core(lo) - 2.0 * PI * 0.602_214_076 * (primitive(hi) - primitive(lo))
}

#[test]
fn sign_split_and_boyle_root_follow_a_known_linear_potential() {
    let r = [1.7, 1.8, 2.0, 2.3, 2.75];
    let u = [curve(1.0, &[30.0, 20.0, 0.0, -30.0, -75.0])];
    let pair = Pair::compile(&r, &u, Order::Issued).unwrap();
    let second = Pair::compile(
        &[1.7, 2.3, 2.75],
        &[curve(1.0, &[30.0, -30.0, -75.0])],
        Order::Refined,
    )
    .unwrap();
    for t in [12.0, 50.0, 100.0, 250.0] {
        let v = pair.at(t).unwrap();
        near(v.repulsion, core(1.7) + linear(t, 1.7, 2.0));
        near(v.attraction, -linear(t, 2.0, 2.75));
        near(v.b2, second.at(t).unwrap().b2);
        near(v.b2, v.mean_energy_b2);
    }
    let t = pair.boyle(12.0, 5000.0).unwrap().unwrap();
    near(core(1.7) + linear(t, 1.7, 2.75), 0.0);
    assert_eq!(pair.boyle(12.0, 0.99 * t).unwrap(), None);
    assert_eq!(pair.boyle(1.01 * t, 5000.0).unwrap(), None);
    near(second.boyle(12.0, 5000.0).unwrap().unwrap(), t);
    assert!(pair.at(t * 0.999999).unwrap().b2 < 0.0);
    assert!(pair.at(t * 1.000001).unwrap().b2 > 0.0);
}

#[test]
fn energy_temperature_and_length_scaling_are_distinct() {
    let a = Pair::compile(
        &[1.0, 1.2, 3.0],
        &[curve(1.0, &[10.0, -1.0, -3.0])],
        Order::Refined,
    )
    .unwrap();
    let b = Pair::compile(
        &[2.0, 2.4, 6.0],
        &[curve(1.0, &[50.0, -5.0, -15.0])],
        Order::Refined,
    )
    .unwrap();
    near(a.at(20.0).unwrap().b2 * 8.0, b.at(100.0).unwrap().b2);
    near(
        a.boyle(1.0, 2000.0).unwrap().unwrap() * 5.0,
        b.boyle(1.0, 2000.0).unwrap().unwrap(),
    );
}

#[test]
fn incomplete_unclosed_and_unresolved_calculations_refuse() {
    let r = [1.0, 2.0, 3.0];
    let a = curve(1.0, &[5.0, -3.0, -2.0]);
    let p = std::slice::from_ref(&a);
    for x in [
        &[][..],
        &[1.0, 2.0],
        &[0.0, 1.0, 2.0],
        &[1.0, 2.0, 2.0],
        &[1.0, 4.0, 3.0],
        &[1.0, 2.0, f64::INFINITY],
        &[1.0, f64::NAN, 3.0],
    ] {
        assert!(Pair::compile(x, p, Order::Issued).is_err());
    }
    for rows in [
        vec![],
        vec![a.clone(), a.clone()],
        vec![curve(0.0, &[5.0; 3]), a.clone()],
        vec![curve(-1.0, &[5.0; 3]), curve(2.0, &[3.0; 3])],
        vec![curve(f64::NAN, &[5.0; 3])],
        vec![curve(1.0, &[])],
        vec![curve(1.0, &[5.0, f64::NAN, 6.0])],
        vec![curve(1.0, &[0.0, 1.0, 2.0])],
        vec![curve(1.0, &[-1.0, 1.0, 2.0])],
        vec![curve(1.0, &[1.0, 2.0, f64::INFINITY])],
    ] {
        assert!(Pair::compile(&r, &rows, Order::Issued).is_err());
    }
    let pair = Pair::compile(&r, p, Order::Issued).unwrap();
    for bad in [f64::NAN, f64::INFINITY, 0.0, -1.0, 0.001, 1e5] {
        assert!(pair.at(bad).is_err());
        assert!(pair.boyle(bad, 500.0).is_err());
        assert!(pair.boyle(1.0, bad).is_err());
    }
    assert!(pair.boyle(8.0, 8.0).is_err());
    assert!(pair.boyle(9.0, 8.0).is_err());
}
