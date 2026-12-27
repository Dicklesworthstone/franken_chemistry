//! Phase amounts at the requested temperature, including nonunique coexistence.
#![forbid(unsafe_code)]

use fchem_elements::{Rational as Q, RationalInterval as Bounds};
use fchem_rung_meso::fusion::{
    Isobar, Phase, PhaseData, Reference,
    cell::{Cell, State},
    liquidus::{Fractions, Ingredient, design_from_phases, design_with_fractions},
};

fn q(n: i128) -> Q {
    Q::integer(n)
}
fn point(n: i128) -> Bounds {
    Bounds::point(q(n))
}
fn decimal(s: &str) -> Q {
    s.parse().unwrap()
}
fn near(interval: Bounds, exact: &str, tolerance: &str) {
    assert!(
        interval.contains(decimal(exact)),
        "{interval:?} missed {exact}"
    );
    assert!(
        interval.hi().checked_sub(interval.lo()).unwrap() <= decimal(tolerance),
        "{interval:?}"
    );
}
fn four() -> Vec<Ingredient<PhaseData>> {
    let phase = |g, h| Phase {
        reference: Reference::Gibbs(point(g)),
        h_j_mol: vec![point(h); 2],
    };
    (0..4)
        .map(|i| Ingredient {
            id: format!("part-{i}"),
            min_parts: 0,
            max_parts: if i == 0 { 10 } else { 100 },
            phase_data: PhaseData::Molar(Isobar {
                pressure_pa: q(101325),
                grid_k: vec![q(200), q(350)],
                liquid: phase(4000, 12000),
                crystals: [("alpha".into(), phase(0, 0))].into(),
            }),
        })
        .collect()
}
fn check(total: u32, t: Q, inputs: &[Ingredient<PhaseData>]) -> Fractions {
    let (d, f) = design_with_fractions(total, t, inputs).unwrap();
    assert_eq!(d, design_from_phases(total, t, inputs).unwrap());
    assert_eq!(d.recipe.len(), f.amounts.len());
    let mut low = Q::ZERO;
    let mut high = Q::ZERO;
    for (row, b) in d.recipe.iter().zip(&f.amounts) {
        assert_eq!(row.id, b.id);
        let feed = q(i128::from(row.parts));
        assert!(b.liquid_parts.lo() >= Q::ZERO && b.solid_parts.lo() >= Q::ZERO);
        assert_eq!(
            b.liquid_parts.lo().checked_add(b.solid_parts.hi()).unwrap(),
            feed
        );
        assert_eq!(
            b.liquid_parts.hi().checked_add(b.solid_parts.lo()).unwrap(),
            feed
        );
        low = low.checked_add(b.liquid_parts.lo()).unwrap();
        high = high.checked_add(b.liquid_parts.hi()).unwrap();
    }
    let m = q(i128::from(total));
    let window = f.liquid_mole_fraction;
    assert!(window.lo() >= Q::ZERO && window.hi() <= q(1));
    // Total and row bounds round separately, always to the outside.
    let allowance = Q::new(i128::from(total) + 16, 1_000_000_000_000).unwrap();
    for (fraction,sum) in [(window.lo(),low),(window.hi(),high)] {
        let amount=fraction.checked_mul(m).unwrap();
        assert!(amount<=sum.checked_add(allowance).unwrap());
        assert!(sum<=amount.checked_add(allowance).unwrap());
    }
    f
}
#[test]
fn last_crystal_and_first_drop_are_different_questions() {
    let mut inputs = four();
    assert_eq!(check(100, q(230), &inputs).liquid_mole_fraction, point(0));
    assert_eq!(check(100, q(240), &inputs).liquid_mole_fraction, point(1));
    let f = check(100, q(235), &inputs);
    // s = exp((40 - 12000/235)/R), L = 10/(1-3s).
    near(
        f.liquid_mole_fraction,
        "0.48285407289089721",
        "0.0000000001",
    );
    assert_eq!(f.amounts[0].liquid_parts, point(10));
    assert_eq!(f.amounts[0].solid_parts, point(0));
    for a in &f.amounts[1..] {
        near(a.liquid_parts, "12.76180242969657382", "0.00000001");
        near(a.solid_parts, "17.23819757030342618", "0.00000001");
    }
    inputs.reverse();
    assert_eq!(check(100, q(235), &inputs), f);
    assert_eq!(
        check(100, decimal("232.890809"), &inputs).liquid_mole_fraction,
        point(0)
    );
    near(
        check(100, decimal("232.890810"), &inputs).liquid_mole_fraction,
        "0.40000001858684055",
        "0.000000001",
    );
}

#[test]
fn uncertainty_can_hide_an_invariant_point() {
    let mut inputs = four();
    for c in &mut inputs {
        c.max_parts = 100;
        if let PhaseData::Molar(p) = &mut c.phase_data {
            p.liquid.reference = Reference::Gibbs(Bounds::new(q(3800), q(4200)).unwrap());
        }
    }
    let f = check(100, q(235), &inputs);
    assert_eq!(f.liquid_mole_fraction, Bounds::new(q(0), q(1)).unwrap());
    let all = Bounds::new(q(0), q(25)).unwrap();
    assert!(
        f.amounts
            .iter()
            .all(|a| a.liquid_parts == all && a.solid_parts == all)
    );
}

#[test]
fn only_present_components_can_stabilize_a_liquid() {
    let mut inputs = four();
    inputs[0].min_parts = 100;
    inputs[0].max_parts = 100;
    assert_eq!(
        check(100, decimal("299.999999"), &inputs).liquid_mole_fraction,
        point(0)
    );
    assert_eq!(
        check(100, decimal("300.000001"), &inputs).liquid_mole_fraction,
        point(1)
    );
    let f = check(100, q(300), &inputs);
    assert_eq!(f.liquid_mole_fraction, Bounds::new(q(0), q(1)).unwrap());
    let any = Bounds::new(q(0), q(100)).unwrap();
    assert_eq!(f.amounts[0].liquid_parts, any);
    assert_eq!(f.amounts[0].solid_parts, any);
    assert!(
        f.amounts[1..]
            .iter()
            .all(|p| p.liquid_parts == point(0) && p.solid_parts == point(0))
    );
}

#[test]
fn a_trace_solvent_survives_rounding_of_negligible_solubility() {
    let mut inputs = four();
    for (c, (n, h, g)) in inputs
        .iter_mut()
        .zip([(1, 6000, 2000), (999_999, 400_000, 300_000)])
    {
        c.min_parts = n;
        c.max_parts = n;
        if let PhaseData::Molar(p) = &mut c.phase_data {
            p.grid_k = vec![q(100), q(480)];
            p.liquid.reference = Reference::Gibbs(point(g));
            p.liquid.h_j_mol = vec![point(h); 2];
        }
    }
    let f = check(1_000_000, q(200), &inputs[..2]);
    assert_eq!(f.amounts[0].liquid_parts, point(1));
    assert_eq!(f.liquid_mole_fraction.lo(), decimal("0.000001"));
    assert!(f.amounts[1].liquid_parts.hi() > q(0));
    assert!(f.amounts[1].liquid_parts.hi() <= decimal("0.000000000002"));
}

#[test]
fn the_cell_amount_is_a_molecular_count() {
    let mut inputs = four();
    let level = |energy_ev, degeneracy| State {
        energy_ev,
        degeneracy,
        volume_a3: q(100),
    };
    for (row, count) in inputs.iter_mut().zip([1, 2]) {
        row.max_parts = 100;
        row.phase_data = PhaseData::Cell(Cell {
            pressure_pa: q(100000),
            grid_k: vec![q(100), q(480)],
            molecules_per_cell: count,
            liquid: vec![level(decimal("0.04"), 4)],
            crystals: [("alpha".into(), vec![level(q(0), 1)])].into(),
        });
    }
    let f = check(100, q(198), &inputs[..2]);
    near(
        f.liquid_mole_fraction,
        "0.99838721863016561",
        "0.0000000001",
    );
    assert_eq!(f.amounts[0].liquid_parts, point(38));
    near(
        f.amounts[1].liquid_parts,
        "61.83872186301656185",
        "0.00000001",
    );
    near(
        f.amounts[1].solid_parts,
        "0.16127813698343815",
        "0.00000001",
    );
}
