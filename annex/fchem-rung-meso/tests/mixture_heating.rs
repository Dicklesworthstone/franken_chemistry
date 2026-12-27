//! Independent pure-phase, limiting and closed-form controls for isobaric heating.
#![forbid(unsafe_code)]

use fchem_elements::{Rational as Q, RationalInterval as Bounds};
use fchem_rung_meso::fusion::{
    Isobar, Phase, PhaseData, Reference,
    cell::{Cell, State},
    liquidus::{Ingredient, Liquid},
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
fn feed(n: usize, parts: u32) -> Vec<Ingredient<PhaseData>> {
    (0..n)
        .map(|index| Ingredient {
            id: format!("molecule-{index}"),
            min_parts: 0,
            max_parts: parts,
            phase_data: PhaseData::Molar(Isobar {
                pressure_pa: q(100000),
                grid_k: vec![q(200), q(350)],
                liquid: phase(4000, 12000),
                crystals: [("alpha".into(), phase(0, 0))].into(),
            }),
        })
        .collect()
}
fn molar(row: &mut Ingredient<PhaseData>) -> &mut Isobar {
    let PhaseData::Molar(p) = &mut row.phase_data else {
        panic!("expected molar phases")
    };
    p
}
fn narrow(found: Bounds, expected: &str) {
    assert!(
        found.contains(expected.parse().unwrap()),
        "{expected} outside {found:?}"
    );
    assert!(
        found.hi().checked_sub(found.lo()).unwrap() <= "0.00001".parse().unwrap(),
        "{found:?}"
    );
}

#[test]
fn a_partly_melted_start_reverses_the_benefit() {
    let mut components = feed(4, 100);
    components[0].max_parts = 10;
    let early = Liquid::Ideal
        .heating(100, q(210), q(235), &components, true)
        .unwrap();
    let late = Liquid::Ideal
        .heating(100, q(235), q(310), &components, false)
        .unwrap();
    let same = Liquid::Ideal
        .melting_range(100, q(235), &components)
        .unwrap();
    assert_eq!(early.design, same.design);
    assert_eq!(early.fractions, same.fractions);
    assert_eq!(early.solidus, Some(same.solidus));
    assert_eq!(late.solidus, None);
    assert_eq!(
        early.heat.final_liquid_mole_fraction,
        late.heat.initial_liquid_mole_fraction
    );
    assert_eq!(early.heat.initial_liquid_mole_fraction, point(0));
    assert_eq!(late.heat.final_liquid_mole_fraction, point(1));
    // L = 0.1 / (1 - 3 exp((40-12000/235)/R)).
    narrow(early.heat.pooled_j_mol, "5794.2488746908");
    narrow(early.heat.gain_j_mol, "5794.2488746908");
    narrow(late.heat.pooled_j_mol, "6205.7511253092");
    narrow(late.heat.gain_j_mol, "-5794.2488746908");
    assert_eq!(early.heat.separate_j_mol, point(0));
    assert_eq!(late.heat.separate_j_mol, point(12000));
    // Changing a different energy origin for each species cannot change either heat.
    for (i, part) in components.iter_mut().enumerate() {
        let offset = if i % 2 == 0 {
            999_999_900_000
        } else {
            -999_999_900_000
        };
        let p = molar(part);
        p.liquid = phase(4000 + offset, 12000 + offset);
        p.crystals.insert("alpha".into(), phase(offset, offset));
    }
    components.reverse();
    assert_eq!(
        Liquid::Ideal
            .heating(100, q(210), q(235), &components, true)
            .unwrap(),
        early
    );
}

#[test]
fn regular_liquid_contains_excess_heat_once_for_the_dissolved_amount_only() {
    let components = feed(2, 100);
    for w in [-2000, 0, 2000] {
        let liquid = Liquid::Regular {
            interaction_j_mol: point(w),
        };
        let heat = liquid
            .heating(100, q(210), q(320), &components, false)
            .unwrap()
            .heat;
        assert_eq!(heat.pooled_j_mol, point(12000 + w / 4));
        assert_eq!(heat.separate_j_mol, point(12000));
        assert_eq!(heat.mixing_change_j_mol, point(w / 4));
        assert_eq!(heat.gain_j_mol, point(w / 4));
    }
    let liquid = Liquid::Regular {
        interaction_j_mol: Bounds::new(q(-2000), q(2000)).unwrap(),
    };
    let whole = liquid
        .heating(100, q(210), q(320), &components, false)
        .unwrap()
        .heat;
    assert_eq!(whole.gain_j_mol, Bounds::new(q(-500), q(500)).unwrap());
    let warm = liquid
        .heating(100, q(310), q(320), &components, true)
        .unwrap()
        .heat;
    assert_eq!(warm.mixing_change_j_mol, point(0));
    assert_eq!(warm.gain_j_mol, point(0));
    assert_eq!(warm.pooled_j_mol, point(0));
}

#[test]
fn separate_pure_melting_and_crystal_ties_retain_the_entire_jump() {
    let mut pair = feed(2, 100);
    let heat = Liquid::Ideal
        .heating(100, q(210), q(300), &pair, false)
        .unwrap()
        .heat;
    let ambiguous = Bounds::new(q(0), q(12000)).unwrap();
    assert_eq!(heat.pooled_j_mol, point(12000));
    assert_eq!(heat.separate_j_mol, ambiguous);
    assert_eq!(heat.gain_j_mol, ambiguous);

    pair[0].min_parts = 100;
    molar(&mut pair[0])
        .crystals
        .insert("beta".into(), phase(500, 2500));
    // At 250 K alpha and beta tie. Above, beta is lower until
    // 12000-40T = 2500-10T. Nothing melts at the first crystal change.
    for (a, b, lo, hi) in [
        (200, 250, 0, 2500),
        (200, 260, 2500, 2500),
        (260, 350, 9500, 9500),
    ] {
        let heat = Liquid::Ideal
            .heating(100, q(a), q(b), &pair, false)
            .unwrap()
            .heat;
        let expected = Bounds::new(q(lo), q(hi)).unwrap();
        assert_eq!(heat.pooled_j_mol, expected);
        assert_eq!(heat.separate_j_mol, expected);
        assert!(heat.gain_j_mol.contains(q(0)));
    }
}

#[test]
fn sensible_heat_uses_the_actual_grid_and_refuses_extrapolation() {
    let mut pair = feed(2, 1);
    pair[0].min_parts = 1;
    let phase = molar(&mut pair[0]);
    phase.grid_k.insert(1, q(250));
    phase.liquid.h_j_mol = [12000, 12500, 13000].map(point).to_vec();
    phase.crystals.get_mut("alpha").unwrap().h_j_mol = [0, 750, 1000].map(point).to_vec();
    let run = |a, b| Liquid::Ideal.heating(1, q(a), q(b), &pair, true);
    let dry = run(200, 250).unwrap().heat;
    assert_eq!(dry.pooled_j_mol, point(750));
    assert_eq!(dry.final_liquid_mole_fraction, point(0));
    assert_eq!(
        run(205, 245).unwrap().heat.pooled_j_mol,
        Bounds::new(q(0), q(750)).unwrap()
    );
    assert_eq!(run(250, 350).unwrap().heat.pooled_j_mol, point(12250));
    for (a, b) in [(200, 200), (201, 200), (199, 320), (0, 310), (299, 351)] {
        assert!(run(a, b).is_err());
    }
}

fn cell(n: u32) -> PhaseData {
    let m = i128::from(n);
    PhaseData::Cell(Cell {
        pressure_pa: q(100000),
        grid_k: vec![q(115), q(350)],
        molecules_per_cell: n,
        liquid: vec![State {
            energy_ev: Q::new(3 * m, 100).unwrap(),
            volume_a3: q(110 * m),
            degeneracy: 4_u64.pow(n),
        }],
        crystals: [(
            "ground".into(),
            vec![State {
                energy_ev: q(0),
                volume_a3: q(100 * m),
                degeneracy: 1,
            }],
        )]
        .into(),
    })
}

#[test]
fn cell_replication_and_pressure_volume_use_molecules_not_cells() {
    let mut components = feed(2, 2);
    for n in 1..=3 {
        components[0].phase_data = cell(n);
        components[1].phase_data = cell(1);
        let run = Liquid::Ideal
            .heating(2, q(115), q(320), &components, true)
            .unwrap();
        // N_A (0.03 eV + 100 kPa * 10 cubic angstroms).
        narrow(run.heat.separate_j_mol, "2895.1621777753");
        narrow(run.heat.pooled_j_mol, "2895.1621777753");
        narrow(run.heat.gain_j_mol, "0");
        narrow(run.solidus.unwrap().temperature_k, "167.45263878");
    }
    let mut hybrid = feed(2, 2);
    hybrid[0].phase_data = cell(2);
    let p = molar(&mut hybrid[1]);
    p.grid_k[0] = q(115);
    p.liquid = phase(7400, 12000);
    for c in &mut hybrid {
        c.min_parts = 1;
    }
    let h = Liquid::Ideal
        .heating(2, q(115), q(320), &hybrid, true)
        .unwrap()
        .heat;
    narrow(h.pooled_j_mol, "7447.58108888765");
    narrow(h.separate_j_mol, "7447.58108888765");
}
