//! Phase competition with independent analytic enthalpy and entropy controls.
#![forbid(unsafe_code)]

use fchem_elements::{Rational as Q, RationalInterval as Bounds};
use fchem_rung_meso::fusion::{
    Isobar, MAX_COUPLINGS, MAX_SOLIDS, MAX_TEMPERATURES, Phase, Reference,
};

fn q(x: i128) -> Q {
    Q::integer(x)
}
fn span(lo: i128, hi: i128) -> Bounds {
    Bounds::new(q(lo), q(hi)).unwrap()
}
fn point(x: i128) -> Bounds {
    span(x, x)
}
fn phase(g: i128, h: i128) -> Phase {
    Phase {
        reference: Reference::Gibbs(point(g)),
        h_j_mol: vec![point(h); 2],
    }
}
fn sample() -> Isobar {
    Isobar {
        pressure_pa: q(101325),
        grid_k: vec![q(250), q(450)],
        liquid: phase(2000, 12000),
        crystals: [
            ("alpha".to_owned(), phase(0, 0)),
            ("beta".to_owned(), phase(500, 4500)),
        ]
        .into(),
    }
}

#[test]
fn an_earlier_solid_transition_is_not_last_fusion() {
    let mut p = sample();
    let answer = p.fusion().unwrap();
    // G_alpha=0. G_beta=4500 - 16 T. The stable crystal switches at
    // 281.25 K. G_l=12000 - 40 T first crosses alpha and then beta.
    assert_eq!(answer.possible_last.len(), 1);
    assert_eq!(answer.possible_last[0].crystal, "beta");
    assert_eq!(answer.earlier, ["alpha"]);
    assert_eq!(answer.tm_k, Bounds::point(Q::new(625, 2).unwrap()));
    assert_eq!(answer.heat_j_mol, point(7500));
    p.crystals.remove("beta");
    let alone = p.fusion().unwrap();
    assert_eq!(alone.tm_k, point(300));
    assert_eq!(alone.heat_j_mol, point(12000));
}

#[test]
fn ties_and_overlap_preserve_both_conditional_heats() {
    let mut p = sample();
    p.crystals.insert("beta".into(), phase(750, 4500));
    let tied = p.fusion().unwrap();
    assert_eq!(tied.tm_k, point(300));
    assert_eq!(tied.possible_last.len(), 2);
    assert_eq!(tied.heat_j_mol, span(7500, 12000));
    p.crystals.get_mut("beta").unwrap().reference = Reference::Gibbs(span(600, 900));
    let b = p.fusion().unwrap();
    assert_eq!(b.possible_last.len(), 2);
    assert_eq!(b.tm_k.lo(), q(300));
    assert_eq!(b.tm_k.hi(), "307.37705".parse().unwrap());
    assert!(b.tm_k.contains(Q::new(18750, 61).unwrap()));
    assert_eq!(b.possible_last[0].tm_k, point(300));
    assert_eq!(b.possible_last[0].heat_j_mol, point(12000));
    assert_eq!(b.possible_last[1].tm_k, b.tm_k);
    assert_eq!(b.possible_last[1].heat_j_mol, point(7500));
}

#[test]
fn common_liquid_uncertainty_cannot_make_a_dominated_crystal_stable() {
    let mut p = sample();
    p.liquid.reference = Reference::Gibbs(span(1000, 3000));
    p.crystals.insert("higher".into(), phase(1, 0));
    let a = p.fusion().unwrap();
    assert_eq!(a.dominated, ["higher"]);
    assert_eq!(a.possible_last.len(), 2);
    p.crystals.remove("higher");
    let b = p.fusion().unwrap();
    assert_eq!(a.tm_k, b.tm_k);
    assert_eq!(a.possible_last, b.possible_last);
}

fn coupling(mean: Vec<Bounds>) -> Reference {
    Reference::Linear {
        g0_j_mol: point(1000),
        lambda: vec![q(0), Q::new(1, 2).unwrap(), q(1)],
        mean_delta_u_j_mol: mean,
    }
}

#[test]
fn linear_coupling_uses_ensemble_mean_bounds_and_concavity() {
    let mut p = sample();
    p.liquid.reference = coupling(vec![point(1100), point(1000), point(900)]);
    let a = p.fusion().unwrap();
    assert_eq!(a.liquid_g_j_mol, span(1950, 2050));
    assert!(a.tm_k.contains(Q::new(37500, 121).unwrap()));
    assert!(a.tm_k.contains(Q::new(37500, 119).unwrap()));
    p.liquid.reference = coupling(vec![point(1000), span(-1000, 5000), point(1000)]);
    assert_eq!(p.fusion().unwrap(), sample().fusion().unwrap());
    p.liquid.reference = coupling(vec![point(1000), span(-1000, 5000), point(1001)]);
    assert!(p.fusion().is_err());
    p.liquid.reference = coupling(vec![point(1000); 2]);
    assert!(p.fusion().is_err());
}

#[test]
fn node_heat_does_not_include_unreachable_temperatures() {
    let mut p = sample();
    p.grid_k = vec![q(250), q(300), q(450)];
    p.crystals.remove("beta");
    p.crystals.get_mut("alpha").unwrap().h_j_mol = vec![point(0); 3];
    p.liquid.h_j_mol = vec![point(12000), point(12000), point(18000)];
    let a = p.fusion().unwrap();
    assert_eq!(a.tm_k, point(300));
    assert_eq!(a.heat_j_mol, point(12000));
    p.liquid.h_j_mol = vec![point(12000), span(10000, 18000), point(11000)];
    assert!(p.fusion().is_err());
}

#[test]
fn many_temperature_cells_and_a_common_shift_leave_the_analytic_root_inside() {
    // Independent constant enthalpy solution even when the reciprocal
    // temperatures have a common denominator far beyond i128.
    for shift in [-999_999_000_000_i128, 0, 999_999_000_000] {
        let mut p = sample();
        p.grid_k = (0..256).map(|i| q(250 + i)).collect();
        p.liquid = phase(2000 + shift, 12000 + shift);
        p.liquid.h_j_mol.resize(256, point(12000 + shift));
        for s in p.crystals.values_mut() {
            let Reference::Gibbs(g) = &mut s.reference else {
                unreachable!()
            };
            *g = g.checked_add(point(shift)).unwrap();
            let h = s.h_j_mol[0].checked_add(point(shift)).unwrap();
            s.h_j_mol = vec![h; 256];
        }
        let a = p.fusion().unwrap();
        assert!(a.tm_k.contains(Q::new(625, 2).unwrap()));
        assert!(a.tm_k.hi().checked_sub(a.tm_k.lo()).unwrap() <= Q::new(2, 1000000).unwrap());
        assert_eq!(a.heat_j_mol, point(7500));
    }
}

#[test]
fn heating_with_constant_positive_heat_capacity_obeys_the_logarithmic_solution() {
    // H_l = 12000 + 20 (T - 250), H_s = 0. Integrate H/T² analytically.
    let mut previous = f64::INFINITY;
    for n in [1, 2, 4, 8, 16, 32, 64, 128] {
        let mut p = sample();
        p.crystals.remove("beta");
        p.grid_k = (0..=n)
            .map(|k| Q::new(250 * n + 200 * k, n).unwrap())
            .collect();
        p.liquid.h_j_mol = (0..=n)
            .map(|k| Bounds::point(Q::new(12000 * n + 4000 * k, n).unwrap()))
            .collect();
        p.crystals.get_mut("alpha").unwrap().h_j_mol = vec![point(0); p.grid_k.len()];
        let out = p.fusion().unwrap();
        let approx = |q: Q| q.numerator() as f64 / q.denominator() as f64;
        let (lo, hi) = (approx(out.tm_k.lo()), approx(out.tm_k.hi()));
        let gap = |t: f64| 8.0 - 7000.0 * (1.0 / 250.0 - 1.0 / t) - 20.0 * (t / 250.0).ln();
        assert!(gap(lo) >= 0.0 && gap(hi) <= 0.0);
        assert!(hi - lo < previous);
        previous = hi - lo;
        assert!(approx(out.heat_j_mol.lo()) <= 7000.0 + 20.0 * lo);
        assert!(approx(out.heat_j_mol.hi()) >= 7000.0 + 20.0 * hi);
    }
}

#[test]
fn reject_unbracketed_nonordinary_or_oversized_inputs() {
    for bad in [phase(0, 12000), phase(15000, 12000), phase(2000, 4500)] {
        let mut p = sample();
        p.liquid = bad;
        assert!(p.fusion().is_err());
    }
    let mut p = sample();
    p.pressure_pa = q(0);
    assert!(p.fusion().is_err());
    for grid in [
        vec![q(450), q(450)],
        vec![q(0), q(450)],
        vec![q(200), Q::new(1000, 3).unwrap()],
        vec![q(250); MAX_TEMPERATURES + 1],
    ] {
        let mut p = sample();
        p.grid_k = grid;
        assert!(p.fusion().is_err());
    }
    let mut p = sample();
    p.crystals = (0..=MAX_SOLIDS)
        .map(|i| (i.to_string(), phase(0, 0)))
        .collect();
    assert!(p.fusion().is_err());
    let mut p = sample();
    p.liquid.reference = Reference::Linear {
        g0_j_mol: point(1000),
        lambda: vec![q(0); MAX_COUPLINGS + 1],
        mean_delta_u_j_mol: vec![point(0); MAX_COUPLINGS + 1],
    };
    assert!(p.fusion().is_err());
}
