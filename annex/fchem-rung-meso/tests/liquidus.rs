//! The four synthetic branches have G_l - G_s = 12000 - 40 T in J/mol.
//! For a present fraction x their exact crossing is 12000 / (40 - R ln x).
#![forbid(unsafe_code)]

use fchem_elements::{Rational as Q, RationalInterval as Bounds};
use fchem_rung_meso::fusion::{
    Isobar, Phase, Reference,
    liquidus::{Feasibility, Ingredient, MAX_COMPONENTS, MAX_PARTS, design},
};

fn q(n: i128) -> Q {
    Q::integer(n)
}
fn point(n: i128) -> Bounds {
    Bounds::point(q(n))
}
fn phase(g: i128, h: i128) -> Phase {
    Phase {
        reference: Reference::Gibbs(point(g)),
        h_j_mol: vec![point(h); 2],
    }
}
fn feed(n: usize, total: u32) -> Vec<Ingredient> {
    (0..n)
        .map(|i| Ingredient {
            id: format!("substance-{i:02}"),
            min_parts: 0,
            max_parts: total,
            phase_data: Isobar {
                pressure_pa: q(101325),
                grid_k: vec![q(200), q(350)],
                liquid: phase(4000, 12000),
                crystals: [("alpha".to_owned(), phase(0, 0))].into(),
            },
        })
        .collect()
}
fn band(a: i128, b: i128) -> Bounds {
    Bounds::new(Q::new(a, 1_000_000).unwrap(), Q::new(b, 1_000_000).unwrap()).unwrap()
}

#[test]
fn equal_split_minimizes_the_largest_of_four_fraction_dependent_temperatures() {
    let mut f = feed(4, 100);
    let r = design(100, q(235), &f).unwrap();
    assert_eq!(r.at_target, Feasibility::Supported);
    assert_eq!(r.best_liquidus_k, band(232890809, 232890810));
    assert_eq!(r.recipe_liquidus_k, r.best_liquidus_k);
    for c in &r.recipe {
        assert_eq!((c.parts, c.sufficient_cap, c.necessary_cap), (25, 26, 26));
        assert_eq!(c.possible_last, ["alpha"]);
    }
    f.reverse();
    assert_eq!(design(100, q(235), &f).unwrap(), r);
    let cold = design(100, q(230), &f).unwrap();
    assert_eq!(cold.at_target, Feasibility::Excluded);
    assert!(cold.recipe.iter().all(|c| c.necessary_cap == 23));
    f[3].max_parts = 10;
    let constrained = design(100, q(240), &f).unwrap();
    assert_eq!(constrained.best_liquidus_k, band(239950153, 239950154));
    assert_eq!(
        constrained
            .recipe
            .iter()
            .map(|c| c.parts)
            .collect::<Vec<_>>(),
        [10, 30, 30, 30]
    );
    assert!(constrained.recipe[0].possible_last.is_empty());
    assert!(
        constrained.recipe[1..]
            .iter()
            .all(|c| c.possible_last == ["alpha"])
    );
}

#[test]
fn simultaneous_energy_and_integral_uncertainty_never_becomes_a_point_answer() {
    let mut f = feed(4, 100);
    for c in &mut f {
        c.phase_data.liquid.reference = Reference::Gibbs(Bounds::new(q(3800), q(4200)).unwrap());
    }
    let uncertain = design(100, q(235), &f).unwrap();
    assert_eq!(uncertain.at_target, Feasibility::Unresolved);
    assert_eq!(uncertain.best_liquidus_k, band(228457014, 237500109));
    for c in &uncertain.recipe {
        assert_eq!((c.sufficient_cap, c.necessary_cap), (23, 29));
    }
    for c in &mut f {
        c.phase_data.liquid.reference = Reference::Linear {
            g0_j_mol: point(3000),
            lambda: vec![q(0), q(1)],
            mean_delta_u_j_mol: vec![point(1200), point(800)],
        };
    }
    assert_eq!(design(100, q(235), &f).unwrap(), uncertain);
    assert_eq!(
        design(100, q(228), &f).unwrap().at_target,
        Feasibility::Excluded
    );
    assert_eq!(
        design(100, q(238), &f).unwrap().at_target,
        Feasibility::Supported
    );
}

#[test]
fn zero_and_one_portion_limits_and_a_change_in_the_last_solid() {
    let mut f = feed(2, 100);
    f[0].phase_data
        .crystals
        .insert("beta".into(), phase(1300, 4500));
    f[0].min_parts = 100;
    let pure = design(100, Q::new(625, 2).unwrap(), &f).unwrap();
    assert_eq!(pure.at_target, Feasibility::Supported);
    assert_eq!(pure.best_liquidus_k.hi(), Q::new(625, 2).unwrap());
    assert_eq!(pure.recipe[0].possible_last, ["beta"]);
    assert!(pure.recipe[1].possible_last.is_empty());
    assert_eq!(pure.recipe[1].parts, 0);
    f[0].min_parts = 90;
    let ninety = design(100, q(300), &f).unwrap();
    assert_eq!(ninety.best_liquidus_k, band(301495222, 301495223));
    assert_eq!(ninety.at_target, Feasibility::Excluded);
    assert_eq!(ninety.recipe[0].possible_last, ["beta"]);
    f[0].min_parts = 50;
    let diluted = design(100, q(263), &f).unwrap();
    assert_eq!(diluted.best_liquidus_k, band(262219732, 262219733));
    assert!(
        diluted
            .recipe
            .iter()
            .all(|r| r.possible_last == ["alpha"] && r.parts == 50)
    );
    let one = design(1, q(300), &feed(2, 1)).unwrap();
    assert_eq!(one.at_target, Feasibility::Supported);
    assert_eq!(one.recipe[0].parts, 1);
    assert_eq!(one.recipe[1].parts, 0);
}

#[test]
fn a_grid_cell_can_leave_both_forms_possible() {
    // Independent forward integration in thermal_equilibrium.liquidus at x=3/4
    // gives [272.06297488565, 282.23375962738] with both forms of A.
    let mut f = feed(2, 4);
    f[0].min_parts = 3;
    f[0].max_parts = 3;
    let p = &mut f[0].phase_data;
    p.crystals.insert("beta".into(), phase(1300, 4500));
    p.grid_k.insert(1, q(260));
    p.liquid.h_j_mol = vec![point(12000), point(12600), point(18000)];
    for solid in p.crystals.values_mut() {
        solid.h_j_mol.push(solid.h_j_mol[0]);
    }
    let r = design(4, q(280), &f).unwrap();
    assert_eq!(r.at_target, Feasibility::Unresolved);
    assert_eq!(r.best_liquidus_k, band(272062974, 282233760));
    assert_eq!(r.recipe[0].possible_last, ["alpha", "beta"]);
    assert!(r.recipe[1].possible_last.is_empty());
}

#[test]
fn a_million_portions_without_enumeration_and_independent_energy_zeros() {
    let mut f = feed(MAX_COMPONENTS, MAX_PARTS);
    for (i, c) in f.iter_mut().enumerate() {
        c.phase_data.grid_k[0] = q(150);
        let z = if i % 2 == 0 {
            999_999_900_000
        } else {
            -999_999_900_000
        };
        c.phase_data.liquid = phase(z + 6000, z + 12000);
        c.phase_data
            .crystals
            .insert("alpha".to_owned(), phase(z, z));
    }
    let r = design(MAX_PARTS, q(217), &f).unwrap();
    assert_eq!(r.best_liquidus_k, band(190317335, 190317336));
    assert!(
        r.recipe
            .iter()
            .all(|v| v.parts == 62500 && v.sufficient_cap == 158799)
    );
    f[0].min_parts = 999999;
    f[1].min_parts = 1;
    let d = design(MAX_PARTS, q(300), &f).unwrap();
    assert_eq!(d.recipe[1].parts, 1);
    assert!(d.recipe[1].possible_last.is_empty());
    assert_eq!(d.recipe[0].possible_last, ["alpha"]);
    assert!(d.best_liquidus_k.lo() > q(299) && d.best_liquidus_k.hi() < q(300));
}

#[test]
fn refuse_impossible_limits_duplicate_identity_pressure_mismatch_and_unbracketed_optima() {
    let valid = feed(2, 12);
    for (n, m) in [(1, 1), (17, 4), (3, 0), (3, 1_000_001)] {
        assert!(design(m, q(250), &feed(n, m)).is_err());
    }
    for t in [199, 351] {
        assert!(design(12, q(t), &valid).is_err());
    }
    for k in 0..10 {
        let mut v = valid.clone();
        match k {
            0 => {
                v[0].min_parts = 10;
                v[1].min_parts = 3;
            }
            1 => {
                v[0].max_parts = 6;
                v[1].max_parts = 5;
            }
            2 => v[0].id = v[1].id.clone(),
            3 => v[1].phase_data.pressure_pa = q(1),
            4 => v[0].phase_data.grid_k[0] = q(201),
            5 => {
                for c in &mut v {
                    c.phase_data.liquid = phase(0, 12000);
                }
            }
            6 => {
                for c in &mut v {
                    c.phase_data.liquid = phase(11000, 12000);
                }
            }
            7 => v[0].phase_data.liquid = phase(4000, 0),
            8 => v[0].min_parts = 13,
            _ => v[1].max_parts = 0,
        }
        assert!(design(12, q(235), &v).is_err(), "{k}");
    }
}
