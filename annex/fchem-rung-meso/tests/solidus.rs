//! Synthetic free energies. At constant H and S an ideal liquid first
//! appears at H/(S + R ln k) for k identical, present components.
#![forbid(unsafe_code)]

use fchem_elements::{Rational as Q, RationalInterval as Bounds};
use fchem_rung_meso::fusion::{
    Isobar, Phase, PhaseData, Reference,
    cell::{Cell, State},
    liquidus::{Ingredient, Liquid, MAX_PARTS},
};

fn q(n: i128) -> Q {
    Q::integer(n)
}

fn point(n: i128) -> Bounds {
    Bounds::point(q(n))
}

fn close(found: Bounds, expected: &str, tolerance: &str) {
    assert!(
        found.contains(expected.parse().unwrap()),
        "missed {expected} in {found:?}"
    );
    assert!(
        found.hi().checked_sub(found.lo()).unwrap() <= tolerance.parse::<Q>().unwrap(),
        "{found:?}"
    );
}

fn phase(g: i128, h: i128) -> Phase {
    Phase {
        reference: Reference::Gibbs(point(g)),
        h_j_mol: vec![point(h); 2],
    }
}

fn charge(parts: &[u32]) -> Vec<Ingredient<PhaseData>> {
    parts
        .iter()
        .enumerate()
        .map(|(i, &n)| Ingredient {
            id: format!("component-{i:02}"),
            min_parts: n,
            max_parts: n.max(1),
            phase_data: PhaseData::Molar(Isobar {
                pressure_pa: q(101325),
                grid_k: vec![q(200), q(350)],
                liquid: phase(4000, 12000),
                crystals: [("alpha".into(), phase(0, 0))].into(),
            }),
        })
        .collect()
}

fn molar(row: &mut Ingredient<PhaseData>) -> &mut Isobar {
    let PhaseData::Molar(p) = &mut row.phase_data else {
        panic!("expected molar test data")
    };
    p
}

#[test]
fn the_first_liquid_can_have_a_different_composition_from_the_selected_feed() {
    let mut feeds = charge(&[10, 30, 30, 30]);
    for f in &mut feeds {
        f.min_parts = 0;
        f.max_parts = 100;
    }
    for (max, amount, span) in [(10, "0.4", "7.059343937859"), (100, "1", "0")] {
        feeds[0].max_parts = max;
        let report = Liquid::Ideal.melting_range(100, q(235), &feeds).unwrap();
        let (design, fractions) = Liquid::Ideal
            .design_with_fractions(100, q(235), &feeds)
            .unwrap();
        assert_eq!(report.design, design);
        assert_eq!(report.fractions, fractions);
        let s = &report.solidus;
        close(s.temperature_k, "232.890809417921", "0.000001");
        close(s.melting_span_k, span, "0.000002");
        close(s.max_liquid_mole_fraction, amount, "0.0000001");
        assert_eq!(s.first_liquid.len(), 4);
        for (x, feed) in s.first_liquid.iter().zip(&design.recipe) {
            assert_eq!(x.id, feed.id);
            close(x.mole_fraction, "0.25", "0.00000001");
        }
        let mut reversed = feeds.clone();
        reversed.reverse();
        assert_eq!(
            report,
            Liquid::Ideal.melting_range(100, q(235), &reversed).unwrap()
        );
        let colder = Liquid::Ideal.melting_range(100, q(215), &feeds).unwrap();
        assert_eq!(*s, colder.solidus);
        assert_eq!(colder.fractions.liquid_mole_fraction, point(0));
        assert_ne!(fractions.liquid_mole_fraction, point(0));
    }
}

#[test]
fn absence_and_a_single_portion_in_a_million_are_different() {
    let f = charge(&[30, 70, 0, 0]);
    let a = Liquid::Ideal
        .melting_range(100, q(285), &f)
        .unwrap()
        .solidus;
    close(a.temperature_k, "262.219732788008", "0.000001");
    close(a.max_liquid_mole_fraction, "0.6", "0.0000001");
    for x in &a.first_liquid[..2] {
        close(x.mole_fraction, "0.5", "0.00000002");
    }
    for x in &a.first_liquid[2..] {
        assert_eq!(x.mole_fraction, point(0));
    }
    let tiny = charge(&[1, MAX_PARTS - 1]);
    let b = Liquid::Ideal
        .melting_range(MAX_PARTS, q(280), &tiny)
        .unwrap()
        .solidus;
    assert_eq!(a.temperature_k, b.temperature_k);
    close(b.max_liquid_mole_fraction, "0.000002", "0.000000000003");
    let c = Liquid::Ideal
        .melting_range(MAX_PARTS, q(285), &charge(&[300000, 700000, 0, 0]))
        .unwrap();
    assert_eq!(a, c.solidus);
}

#[test]
fn pure_charge_starts_and_finishes_at_the_same_unknown_temperature() {
    let mut f = charge(&[0, 100, 0]);
    molar(&mut f[1]).liquid.reference = Reference::Gibbs(Bounds::new(q(3900), q(4100)).unwrap());
    let r = Liquid::Ideal.melting_range(100, q(300), &f).unwrap();
    let s = r.solidus;
    assert_eq!(s.temperature_k, r.design.recipe_liquidus_k);
    assert!(s.temperature_k.lo() < q(300) && s.temperature_k.hi() > q(300));
    assert_eq!(s.melting_span_k, point(0));
    assert_eq!(s.max_liquid_mole_fraction, point(1));
    assert_eq!(
        s.first_liquid
            .iter()
            .map(|x| x.mole_fraction)
            .collect::<Vec<_>>(),
        [point(0), point(1), point(0)]
    );
}

#[test]
fn a_hot_lower_endpoint_can_bracket_the_last_melt_but_miss_the_first() {
    let mut counts = [1; 16];
    counts[15] = 85;
    let mut f = charge(&counts);
    let old = Liquid::Ideal
        .design_with_fractions(100, q(250), &f)
        .unwrap();
    assert!(old.1.liquid_mole_fraction.lo() > Q::ZERO);
    let error = Liquid::Ideal.melting_range(100, q(250), &f).unwrap_err();
    assert!(error.reason.contains("first melt"), "{error:?}");
    for input in &mut f {
        let p = molar(input);
        p.grid_k[0] = q(150);
        p.liquid = phase(6000, 12000);
    }
    let s = Liquid::Ideal
        .melting_range(100, q(250), &f)
        .unwrap()
        .solidus;
    close(s.temperature_k, "190.317335053902", "0.000001");
    close(s.max_liquid_mole_fraction, "0.16", "0.0000001");
    for x in s.first_liquid {
        close(x.mole_fraction, "0.0625", "0.00000001");
    }
}

#[test]
fn a_more_stable_crystal_raises_the_onset_and_depletes_that_component() {
    let mut f = charge(&[30, 70]);
    molar(&mut f[0])
        .crystals
        .insert("beta".into(), phase(-2000, -2000));
    let s = Liquid::Ideal
        .melting_range(100, q(276), &f)
        .unwrap()
        .solidus;
    // Independently minimize max(14000/(40-R ln x), 12000/(40-R ln(1-x))).
    close(s.temperature_k, "279.508297718828", "0.000001");
    close(
        s.first_liquid[0].mole_fraction,
        "0.2972141015503",
        "0.00000002",
    );
    close(
        s.first_liquid[1].mole_fraction,
        "0.7027858984497",
        "0.00000002",
    );
}

#[test]
fn bound_both_interaction_extremes_and_preserve_the_ideal_limit() {
    let f = charge(&[30, 70]);
    let compute = |lo, hi| {
        Liquid::Regular {
            interaction_j_mol: Bounds::new(q(lo), q(hi)).unwrap(),
        }
        .melting_range(100, q(278), &f)
    };
    let wide = compute(-2000, 2000).unwrap().solidus;
    for (w, first, span) in [
        (-2000, "251.293910588508", "23.810146374588"),
        (0, "262.219732788008", "17.073726057775"),
        (2000, "273.145554987508", "10.337305740961"),
    ] {
        let s = compute(w, w).unwrap().solidus;
        close(s.temperature_k, first, "0.000001");
        close(s.melting_span_k, span, "0.000002");
        close(s.max_liquid_mole_fraction, "0.6", "0.0000001");
        assert!(wide.temperature_k.contains(first.parse().unwrap()));
        assert!(wide.melting_span_k.contains(span.parse().unwrap()));
        assert!(
            wide.max_liquid_mole_fraction
                .contains("0.6".parse().unwrap())
        );
    }
    assert_eq!(
        compute(0, 0).unwrap(),
        Liquid::Ideal.melting_range(100, q(278), &f).unwrap()
    );
    assert!(
        compute(-12000, 0)
            .unwrap_err()
            .reason
            .contains("fusion heat")
    );
    assert!(
        compute(0, 3400)
            .unwrap_err()
            .reason
            .contains("one stable liquid")
    );
}

fn levels(n: i128, liquid: bool) -> Vec<State> {
    (0..n)
        .map(|i| State {
            energy_ev: Q::new(i + if liquid { 40000 } else { 0 }, 1_000_000).unwrap(),
            volume_a3: q(100),
            degeneracy: if liquid { 4 } else { 1 },
        })
        .collect()
}

fn cell_pair() -> [Ingredient<PhaseData>; 2] {
    [1, 2].map(|n| Ingredient {
        id: format!("size-{n}"),
        min_parts: 0,
        max_parts: 100,
        phase_data: PhaseData::Cell(Cell {
            pressure_pa: q(100000),
            grid_k: vec![q(100), q(480)],
            molecules_per_cell: n,
            liquid: levels(1, true),
            crystals: [("alpha".to_owned(), levels(1, false))].into(),
        }),
    })
}

#[test]
fn first_liquid_counts_molecules_in_unequal_cells_and_in_a_mixed_representation() {
    let mut f = cell_pair();
    let r = Liquid::Ideal.melting_range(100, q(199), &f).unwrap();
    assert_eq!(r.design.recipe[0].parts, 38);
    let s = r.solidus;
    // x + y = 1, x = y² for equal cell energies, degeneracies and volumes.
    close(s.temperature_k, "197.63152606690259", "0.000001");
    close(s.melting_span_k, "0.53593887795755", "0.000002");
    close(
        s.first_liquid[0].mole_fraction,
        "0.38196601125010515",
        "0.00000002",
    );
    close(
        s.first_liquid[1].mole_fraction,
        "0.61803398874989485",
        "0.00000002",
    );
    close(s.max_liquid_mole_fraction, "0.99485291572496", "0.0000001");

    f[0].phase_data = PhaseData::Molar(Isobar {
        pressure_pa: q(100000),
        grid_k: vec![q(100), q(480)],
        liquid: phase(8000, 12000),
        crystals: [("alpha".into(), phase(0, 0))].into(),
    });
    let r = Liquid::Regular {
        interaction_j_mol: point(1000),
    }
    .melting_range(100, q(199), &f)
    .unwrap();
    assert_eq!(r.design.recipe[0].parts, 25);
    close(r.solidus.temperature_k, "243.962742897955", "0.000001");
    close(
        r.solidus.first_liquid[0].mole_fraction,
        "0.25121233452578",
        "0.00000002",
    );
    close(
        r.solidus.max_liquid_mole_fraction,
        "0.99517406448983",
        "0.0000001",
    );
}

#[test]
fn additional_temperatures_share_the_original_visit_allowance() {
    let mut f = cell_pair();
    let PhaseData::Cell(c) = &mut f[0].phase_data else {
        panic!("cell fixture")
    };
    // Five pairs of 1024 levels fit the original 144-probe allowance,
    // but not the additional 83 probes. Identical ladders cancel exactly.
    c.liquid = levels(1024, true);
    c.crystals = (0..5)
        .map(|i| (format!("phase-{i}"), levels(1024, false)))
        .collect();
    let old = Liquid::Ideal
        .design_with_fractions(100, q(199), &f)
        .unwrap();
    assert_eq!(old.0.recipe[0].parts, 38);
    let err = Liquid::Ideal.melting_range(100, q(199), &f).unwrap_err();
    assert!(err.reason.contains("work limit"), "{err:?}");
    f[1].min_parts = 100;
    let pure = Liquid::Ideal.melting_range(100, q(199), &f).unwrap();
    assert_eq!(pure.solidus.melting_span_k, point(0));
    assert_eq!(pure.solidus.first_liquid[0].mole_fraction, point(0));
}
