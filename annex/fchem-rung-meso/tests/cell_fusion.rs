//! Finite states invented to give independent analytical pressure and temperature checks.
#![forbid(unsafe_code)]
use fchem_elements::{Rational as Q, RationalInterval as Bounds};
use fchem_rung_meso::fusion::{
    Isobar, Phase, PhaseData, Reference,
    cell::{Cell, State},
    liquidus::{Feasibility, Ingredient, design_from_phases},
};

fn q(n: i128) -> Q {
    Q::integer(n)
}
fn dec(s: &str) -> Q {
    s.parse().unwrap()
}
fn narrow(found: Bounds, target: &str, tol: &str) {
    assert!(found.contains(dec(target)), "{found:?} missed {target}");
    assert!(
        found.hi().checked_sub(found.lo()).unwrap() <= dec(tol),
        "{found:?}"
    );
}
fn state(e: &str, n: u64, v: i128) -> State {
    State {
        energy_ev: dec(e),
        volume_a3: q(v),
        degeneracy: n,
    }
}
fn single(count: u32) -> Cell {
    Cell {
        pressure_pa: q(100000),
        grid_k: vec![q(100), q(480)],
        molecules_per_cell: count,
        liquid: vec![state("0.04", 4, 100)],
        crystals: [("alpha".to_owned(), vec![state("0", 1, 100)])].into(),
    }
}

#[test]
fn a_second_liquid_level_changes_heat_at_an_identical_transition() {
    // x = exp(-0.02 eV/kT). Both 4x² = 1 and x + 2x² = 1 have
    // x = 1/2. The mean energy of the latter is only 0.03 eV.
    let mut m = single(1);
    let a = m.fusion().unwrap();
    narrow(a.tm_k, "334.835614917328265", "0.000001");
    narrow(a.heat_j_mol, "3859.413284932400736", "0.000000001");
    m.liquid = vec![state("0.02", 1, 100), state("0.04", 2, 100)];
    let b = m.fusion().unwrap();
    assert_eq!(b.tm_k, a.tm_k);
    narrow(b.heat_j_mol, "2894.559963699300552", "0.00001");
    m.molecules_per_cell = 2;
    let c = m.fusion().unwrap();
    assert_eq!(c.tm_k, a.tm_k);
    narrow(c.heat_j_mol, "1447.279981849650276", "0.00001");
    m.molecules_per_cell = 1;
    m.grid_k = vec![q(100), q(191), q(221), q(309), q(480)];
    m.liquid.reverse();
    for s in m.liquid.iter_mut().chain(m.crystals.values_mut().flatten()) {
        s.energy_ev = s.energy_ev.checked_sub(q(999999)).unwrap();
        s.degeneracy *= 10_000_000_000;
    }
    assert_eq!(m.fusion().unwrap(), b);
    let mut m = single(1);
    m.liquid = vec![state("0.03125", 2, 100), state("0.0625", 5, 100)];
    // 2x + 5x² = 1. A coarse grid must not blur the root.
    let r = m.fusion().unwrap();
    narrow(r.tm_k, "292.871493359879068", "0.000001");
    narrow(r.heat_j_mol, "4282.152017184799279", "0.00002");
}

#[test]
fn at_a_triple_tie_heat_and_pressure_response_belong_to_each_branch() {
    let mut m = single(1);
    // At this pressure one extra Å³ costs exactly 0.001 eV.
    m.pressure_pa = dec("160217663.4");
    m.crystals
        .insert("beta".into(), vec![state("0.025", 2, 95)]);
    m.crystals
        .insert("earlier".into(), vec![state("0.02", 1, 100)]);
    let x = m.fusion().unwrap();
    assert_eq!(x.earlier, ["earlier"]);
    assert_eq!(x.possible_last.len(), 2);
    let (a, b) = (&x.possible_last[0], &x.possible_last[1]);
    assert_eq!((a.crystal.as_str(), b.crystal.as_str()), ("alpha", "beta"));
    assert_eq!(a.tm_k, b.tm_k);
    assert_eq!(x.heat_j_mol.lo(), b.heat_j_mol.lo());
    assert_eq!(x.heat_j_mol.hi(), a.heat_j_mol.hi());
    assert_eq!(a.slope_k_mpa, Bounds::point(Q::ZERO));
    narrow(b.volume_cm3_mol, "3.01107038", "0");
    narrow(b.heat_j_mol, "1929.706642466200368", "0.000000001");
    narrow(b.slope_k_mpa, "0.52246988223978846", "0.000001");
    let mut other = single(1);
    other.pressure_pa = m.pressure_pa;
    other.liquid[0].volume_a3 = q(110);
    let y = other.fusion().unwrap();
    narrow(y.tm_k, "418.54451864666", "0.000001");
    narrow(
        y.possible_last[0].slope_k_mpa,
        "0.52246988223978846",
        "0.000001",
    );
}

#[test]
fn coincident_enthalpies_preserve_the_signed_volume_moment() {
    let mut m = single(2);
    m.pressure_pa = q(160217663400);
    for (n, slope) in [
        (1, "-0.02612349411198942"),
        (2, "0"),
        (3, "0.02612349411198942"),
    ] {
        m.liquid = vec![state("-0.96", n, 101), state("1.04", 4 - n, 99)];
        let r = m.fusion().unwrap();
        narrow(r.tm_k, "334.83561491732", "0.000001");
        narrow(r.possible_last[0].slope_k_mpa, slope, "0.000001");
    }
}

#[test]
fn a_common_excitation_cancels_only_at_the_requested_pressure() {
    let mut m = single(1);
    m.pressure_pa = q(160217663400);
    let n = 27100;
    let delta = Q::new(1, 1 << 20).unwrap();
    let mut a = state("0", n + 1, 100);
    let mut b = state("-1.9375", 5 * (n + 1), 102);
    a.energy_ev = delta;
    b.energy_ev = b.energy_ev.checked_add(delta).unwrap();
    let c = State {
        degeneracy: 7 * (n + 1),
        ..b.clone()
    };
    m.liquid = vec![c, a, b];
    m.crystals.insert(
        "alpha".into(),
        vec![state("0", n, 100), state("0.0625", 12 * n, 100)],
    );
    let r = m.fusion().unwrap();
    narrow(r.tm_k, "299.919360463509", "0.000001");
    narrow(r.heat_j_mol, "0.09201558315592767562", "0.000000001");
    narrow(
        r.possible_last[0].volume_cm3_mol,
        "0.6222750383351",
        "0.00001",
    );
    narrow(r.possible_last[0].slope_k_mpa, "2028.268746758", "0.001");
    for row in &mut m.liquid {
        row.energy_ev = row.energy_ev.checked_sub(delta).unwrap();
    }
    assert!(m.fusion().is_err());
}

#[test]
fn positive_endpoint_heats_do_not_excuse_a_reversal_in_the_middle() {
    // An extra solid level becomes populated around the middle of the grid,
    // before the upper liquid level. ΔH(275 K) < 0 but both endpoints pass.
    let mut m = single(1);
    m.grid_k = vec![q(200), q(400)];
    m.liquid = vec![state("0.03125", 4, 100), state("0.28125", 4000, 100)];
    m.crystals
        .get_mut("alpha")
        .unwrap()
        .push(state("0.09375", 100, 100));
    let err = m.fusion().unwrap_err();
    assert!(err.reason.contains("fusion enthalpy"), "{err:?}");
}

fn pair(n: u32) -> [Ingredient<PhaseData>; 2] {
    [1, 2].map(|m| Ingredient {
        id: format!("id-{m}"),
        min_parts: 0,
        max_parts: n,
        phase_data: PhaseData::Cell(single(m)),
    })
}

#[test]
fn dilution_uses_molecules_not_cells_and_works_alongside_molar_inputs() {
    // At the continuous minimizer, x = (1-x)^2. Integer counts 38 and
    // 62 minimize max(x, (1-x)^2) on the hundredth grid.
    let mut inputs = pair(100);
    let r = design_from_phases(100, q(199), &inputs).unwrap();
    assert_eq!(r.at_target, Feasibility::Supported);
    assert_eq!(
        r.recipe.iter().map(|p| p.parts).collect::<Vec<_>>(),
        [38, 62]
    );
    for c in &r.recipe {
        assert_eq!((c.sufficient_cap, c.necessary_cap), (c.parts, c.parts));
    }
    assert!(r.recipe[0].possible_last.is_empty());
    assert_eq!(r.recipe[1].possible_last, ["alpha"]);
    narrow(r.best_liquidus_k, "198.16746494486013", "0.000001");
    inputs.reverse();
    assert_eq!(design_from_phases(100, q(199), &inputs).unwrap(), r);
    assert_eq!(
        design_from_phases(100, q(197), &inputs).unwrap().at_target,
        Feasibility::Excluded
    );
    // A molar species restricted to zero parts leaves the cell result intact.
    let phase = |g, h| Phase {
        reference: Reference::Gibbs(Bounds::point(q(g))),
        h_j_mol: vec![Bounds::point(q(h)); 2],
    };
    inputs[0].phase_data = PhaseData::Molar(Isobar {
        pressure_pa: q(100000),
        grid_k: vec![q(100), q(480)],
        liquid: phase(8000, 12000),
        crystals: [("gamma".into(), phase(0, 0))].into(),
    });
    inputs[1].min_parts = 100;
    let pure = design_from_phases(100, q(300), &inputs).unwrap();
    assert_eq!(pure.best_liquidus_k, single(1).fusion().unwrap().tm_k);
    inputs[1].min_parts = 0;
    let both = design_from_phases(100, q(300), &inputs).unwrap();
    assert!(both.recipe.iter().all(|c| c.parts > 0));
    assert!(both.best_liquidus_k.hi() < q(300));
}

#[test]
fn common_cell_offsets_cancel_even_at_the_range_limits() {
    let mut m = single(1_000_000);
    m.grid_k = vec![dec("0.000001"), q(1_000_000)];
    let base = m.fusion().unwrap();
    for (p, v) in [
        (1_000_000, 1_000_000_000_000),
        (1_000_000_000_000, 1_000_000),
    ] {
        m.pressure_pa = q(p);
        m.liquid = vec![state("-9999999.96", 1_000_000_000_000, v)];
        m.crystals.insert(
            "alpha".to_owned(),
            vec![state("-10000000", 250_000_000_000, v)],
        );
        assert_eq!(m.fusion().unwrap(), base);
        // The entire far level remains in the upper bound even when its
        // reduced exponential is below a single unit of the working scale.
        m.liquid.push(state("10000000", 1, v));
        let with_tail = m.fusion().unwrap();
        assert_eq!(with_tail.tm_k, base.tm_k);
        assert_eq!(
            with_tail.possible_last[0].volume_cm3_mol,
            Bounds::point(Q::ZERO)
        );
        narrow(
            with_tail.heat_j_mol,
            "0.003859413284932400736",
            "0.00000000001",
        );
    }
}

#[test]
fn cell_limits_fail_closed_before_unbounded_work_or_precision_loss() {
    for i in 0..12 {
        let mut m = single(1);
        match i {
            0 => m.molecules_per_cell = 0,
            1 => m.molecules_per_cell = 1000001,
            2 => m.liquid.clear(),
            3 => m.liquid[0].energy_ev = q(10000001),
            4 => m.liquid[0].energy_ev = Q::new(1, 3).unwrap(),
            5 => m.liquid[0].volume_a3 = q(0),
            6 => m.liquid[0].degeneracy = 0,
            7 => m.liquid[0].degeneracy = 1_000_000_000_001,
            8 => {
                m.pressure_pa = q(1_000_000_000_000);
                m.liquid[0].volume_a3 = q(1_000_001);
            }
            9 => m.grid_k[1] = q(300),
            10 => m.grid_k[0] = q(350),
            _ => m.liquid = vec![m.liquid[0].clone(); 1025],
        }
        assert!(m.fusion().is_err(), "condition {i}");
    }
    let mut heavy = single(1);
    heavy.liquid = (0..1024)
        .map(|i| State {
            energy_ev: q(i),
            ..state("0", 4, 100)
        })
        .collect();
    heavy.crystals = (0..16)
        .map(|i| (format!("phase {i}"), vec![state("0", 1, 100)]))
        .collect();
    let err = heavy.fusion().unwrap_err();
    assert!(err.reason.contains("work limit"), "{err:?}");
}
