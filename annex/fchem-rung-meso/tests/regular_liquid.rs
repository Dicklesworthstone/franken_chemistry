//! Independent controls for a constant binary regular solution. For H and S
//! constant, a crystal at x disappears at (H + W (1-x)^2)/(S - R ln x).
#![forbid(unsafe_code)]

use fchem_elements::{Rational as Q, RationalInterval as Bounds};
use fchem_rung_meso::fusion::{
    Isobar, Phase, PhaseData, Reference,
    cell::{Cell, State},
    liquidus::{Feasibility, Ingredient, Liquid, MAX_PARTS, design_with_fractions},
};

fn q(n: i128) -> Q {
    Q::integer(n)
}
fn dec(s: &str) -> Q {
    s.parse().unwrap()
}
fn point(n: i128) -> Bounds {
    Bounds::point(q(n))
}
fn regular(w: i128) -> Liquid {
    Liquid::Regular {
        interaction_j_mol: point(w),
    }
}
fn narrow(found: Bounds, target: &str, tolerance: &str) {
    assert!(found.contains(dec(target)), "{found:?} missed {target}");
    assert!(
        found.hi().checked_sub(found.lo()).unwrap() <= dec(tolerance),
        "{found:?}"
    );
}
fn phase(g: i128, h: i128) -> Phase {
    Phase {
        reference: Reference::Gibbs(point(g)),
        h_j_mol: vec![point(h); 2],
    }
}
fn pair(n: u32) -> [Ingredient<PhaseData>; 2] {
    ["A", "B"].map(|id| Ingredient {
        id: id.into(),
        min_parts: 0,
        max_parts: n,
        phase_data: PhaseData::Molar(Isobar {
            pressure_pa: q(101325),
            grid_k: vec![q(200), q(350)],
            liquid: phase(4000, 12000),
            crystals: [("alpha".to_owned(), phase(0, 0))].into(),
        }),
    })
}

#[test]
fn interaction_sign_reverses_feasibility_with_unchanged_pure_inputs() {
    let feed = pair(100);
    let ideal = design_with_fractions(100, q(265), &feed).unwrap();
    assert_eq!(
        regular(0)
            .design_with_fractions(100, q(265), &feed)
            .unwrap(),
        ideal
    );
    assert_eq!(ideal.0.at_target, Feasibility::Supported);
    for (w, tm, cap, status, fraction) in [
        (-2000, "251.293910588507", 60, Feasibility::Supported, 1),
        (2000, "273.145554987508", 36, Feasibility::Excluded, 0),
    ] {
        let (d, split) = regular(w)
            .design_with_fractions(100, q(265), &feed)
            .unwrap();
        assert_eq!(d.at_target, status);
        assert_eq!(d.recipe_liquidus_k, d.best_liquidus_k);
        narrow(d.best_liquidus_k, tm, "0.000001");
        assert_eq!(split.liquid_mole_fraction, point(fraction));
        for row in d.recipe {
            assert_eq!(
                (row.parts, row.sufficient_cap, row.necessary_cap),
                (50, cap, cap)
            );
            assert_eq!(row.possible_last, ["alpha"]);
        }
    }
    let uncertain = Liquid::Regular {
        interaction_j_mol: Bounds::new(q(-2000), q(2000)).unwrap(),
    };
    let (d, split) = uncertain.design_with_fractions(100, q(265), &feed).unwrap();
    assert_eq!(d.at_target, Feasibility::Unresolved);
    assert_eq!(
        d.best_liquidus_k,
        Bounds::new(dec("251.29391"), dec("273.145555")).unwrap()
    );
    assert_eq!(
        split.liquid_mole_fraction,
        Bounds::new(Q::ZERO, Q::ONE).unwrap()
    );
    for (row, amount) in d.recipe.iter().zip(split.amounts) {
        assert_eq!((row.sufficient_cap, row.necessary_cap), (36, 60));
        assert_eq!(amount.liquid_parts, Bounds::new(q(0), q(50)).unwrap());
        assert_eq!(amount.solid_parts, amount.liquid_parts);
    }
}

#[test]
fn liquid_composition_differs_from_the_feed_in_a_partial_melt() {
    // Solve 12000 - 40T + RT ln s + W(1-s)^2 = 0 at T = 278.
    // B is saturated and all A dissolves. L = 30/(1-s) portions.
    let mut feed = pair(100);
    feed[0].max_parts = 30;
    let expected = regular(2000)
        .design_with_fractions(100, q(278), &feed)
        .unwrap();
    feed.reverse();
    assert_eq!(
        regular(2000)
            .design_with_fractions(100, q(278), &feed)
            .unwrap(),
        expected
    );
    let (d, split) = expected;
    assert_eq!(d.at_target, Feasibility::Excluded);
    narrow(d.best_liquidus_k, "283.482860728469", "0.000001");
    assert_eq!(d.recipe[0].parts, 30);
    assert!(d.recipe[0].possible_last.is_empty());
    assert_eq!(d.recipe[1].parts, 70);
    assert_eq!(d.recipe[1].possible_last, ["alpha"]);
    narrow(
        split.liquid_mole_fraction,
        "0.734368553758102065",
        "0.00000000001",
    );
    assert_eq!(split.amounts[0].liquid_parts, point(30));
    assert_eq!(split.amounts[0].solid_parts, point(0));
    narrow(
        split.amounts[1].liquid_parts,
        "43.4368553758102065",
        "0.000000001",
    );
    narrow(
        split.amounts[1].solid_parts,
        "26.5631446241897935",
        "0.000000001",
    );
    let (d, split) = regular(-2000)
        .design_with_fractions(100, q(278), &feed)
        .unwrap();
    narrow(d.best_liquidus_k, "275.104056963095", "0.000001");
    assert_eq!(d.at_target, Feasibility::Supported);
    assert_eq!(split.liquid_mole_fraction, point(1));
}

#[test]
fn recheck_the_last_crystal_and_its_temperature_for_each_liquid() {
    let mut feed = pair(100);
    feed[0].min_parts = 75;
    feed[0].max_parts = 75;
    let PhaseData::Molar(p) = &mut feed[0].phase_data else {
        unreachable!()
    };
    p.crystals.insert("beta".into(), phase(1300, 4500));
    for (w, last, t) in [
        (-2000, "alpha", "280.12412472292"),
        (2000, "beta", "288.91416271245"),
    ] {
        let d = regular(w).design(100, q(283), &feed).unwrap();
        narrow(d.recipe_liquidus_k, t, "0.000001");
        assert_eq!(d.recipe[0].possible_last, [last]);
        assert!(d.recipe[1].possible_last.is_empty());
    }
    feed[0].min_parts = 100;
    feed[0].max_parts = 100;
    let ideal = design_with_fractions(100, dec("312.5"), &feed).unwrap();
    assert_eq!(
        ideal.1.liquid_mole_fraction,
        Bounds::new(Q::ZERO, Q::ONE).unwrap()
    );
    assert_eq!(ideal.1.amounts[1].solid_parts, point(0));
    assert_eq!(ideal.1.amounts[1].liquid_parts, point(0));
    for w in [-2000, 2000] {
        let (d, f) = regular(w)
            .design_with_fractions(100, dec("312.5"), &feed)
            .unwrap();
        assert_eq!(d.recipe_liquidus_k, ideal.0.recipe_liquidus_k);
        assert_eq!(f, ideal.1);
    }
}

fn level(e: &str, degeneracy: u64) -> State {
    State {
        energy_ev: dec(e),
        volume_a3: q(100),
        degeneracy,
    }
}

fn cells() -> [Ingredient<PhaseData>; 2] {
    [1, 2].map(|n| Ingredient {
        id: format!("size-{n}"),
        min_parts: 0,
        max_parts: 100,
        phase_data: PhaseData::Cell(Cell {
            pressure_pa: q(100000),
            grid_k: vec![q(100), q(480)],
            molecules_per_cell: n,
            liquid: vec![level("0.04", 4)],
            crystals: [("alpha".to_owned(), vec![level("0", 1)])].into(),
        }),
    })
}

#[test]
fn unequal_cells_change_the_optimum_and_can_be_combined_with_molar_data() {
    let mut feed = cells();
    assert_eq!(
        regular(0)
            .design_with_fractions(100, q(199), &feed)
            .unwrap(),
        design_with_fractions(100, q(199), &feed).unwrap()
    );
    for (w, k, t) in [
        (-900, 39, "182.09639057694"),
        (0, 38, "198.16746494486"),
        (1000, 37, "215.16567094764"),
    ] {
        let d = regular(w).design(100, q(199), &feed).unwrap();
        assert_eq!((d.recipe[0].parts, d.recipe[1].parts), (k, 100 - k));
        narrow(d.best_liquidus_k, t, "0.000001");
    }
    feed[0].phase_data = PhaseData::Molar(Isobar {
        pressure_pa: q(100000),
        grid_k: vec![q(100), q(480)],
        liquid: phase(8000, 12000),
        crystals: [("alpha".into(), phase(0, 0))].into(),
    });
    let d = regular(1000).design(100, q(199), &feed).unwrap();
    assert_eq!((d.recipe[0].parts, d.recipe[1].parts), (25, 75));
    narrow(d.best_liquidus_k, "244.29061825535", "0.000001");
}

#[test]
fn enforce_stability_over_the_entire_range_before_searching() {
    let feed = pair(100);
    let interaction = |v: &str| Liquid::Regular {
        interaction_j_mol: Bounds::point(dec(v)),
    };
    // 2 R (200 K) = 3325.785047261296 J/mol.
    let d = interaction("3325.785047")
        .design(100, q(300), &feed)
        .unwrap();
    narrow(d.best_liquidus_k, "280.38820083664", "0.000001");
    for w in ["3325.785048", "3400", "1000000000000"] {
        let e = interaction(w).design(100, q(300), &feed).unwrap_err();
        assert!(e.reason.contains("one stable liquid"), "{e:?}");
    }
    assert!(interaction("0.0000001").design(100, q(300), &feed).is_err());
    let e = regular(-12000).design(100, q(300), &feed).unwrap_err();
    assert!(e.reason.contains("partial fusion heat"), "{e:?}");
    let mut three = feed.to_vec();
    let mut c = feed[0].clone();
    c.id = "C".into();
    three.push(c);
    assert!(
        regular(0)
            .design(100, q(300), &three)
            .unwrap_err()
            .reason
            .contains("two ingredients")
    );
    let mut p = cells();
    // The larger cell has ΔH/m = 1929.7066424662... J/mol.
    interaction("-1929.706642").design(100, q(200), &p).unwrap();
    for excited in [false, true] {
        if excited && let PhaseData::Cell(c) = &mut p[1].phase_data {
            c.liquid.push(level("0.4", 1));
        }
        let e = interaction("-1929.706643")
            .design(100, q(200), &p)
            .unwrap_err();
        assert!(e.reason.contains("partial fusion heat"), "{e:?}");
    }
}

#[test]
fn extreme_scales_do_not_change_the_exact_total_or_lose_the_pure_limit() {
    let mut feed = pair(MAX_PARTS);
    let big = 1_000_000_000_000;
    for item in &mut feed {
        item.phase_data = PhaseData::Molar(Isobar {
            pressure_pa: q(big),
            grid_k: vec![q(500000), q(1000000)],
            liquid: phase(600_000_000_000, big),
            crystals: [("alpha".into(), phase(0, -big))].into(),
        });
    }
    let (d, f) = regular(-big)
        .design_with_fractions(MAX_PARTS, q(625000), &feed)
        .unwrap();
    assert!(d.recipe.iter().all(|r| r.parts == 500000));
    assert!(q(624998) < d.best_liquidus_k.lo() && d.best_liquidus_k.hi() < q(625000));
    assert_eq!(f.liquid_mole_fraction, point(1));
    feed[0].min_parts = MAX_PARTS - 1;
    feed[1].min_parts = 1;
    let d = regular(-big).design(MAX_PARTS, q(700000), &feed).unwrap();
    assert_eq!(d.at_target, Feasibility::Excluded);
    assert_eq!((d.recipe[0].parts, d.recipe[1].parts), (MAX_PARTS - 1, 1));
    assert!(d.recipe[1].possible_last.is_empty());
}
