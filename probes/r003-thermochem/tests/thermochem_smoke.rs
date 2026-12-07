#![forbid(unsafe_code)]
//! `FW-52.01` off-graph smoke tests for `probes/r003-thermochem/` plus real `fchem-packs`
//! `material-tsv-v1` round-trip verification of the 4 staged CC-BY-4.0 packs (`FW-50.03`/`FW-50.04`).
//!
//! All computed thermodynamic/ODE values are strictly `Estimated` (`admitted: false`,
//! `writes_to_chemdb: false`).

use std::path::Path;

use fs_qty::chemistry::SpeciesId;
use fs_qty::{Amount, Pressure, Temperature};
use fs_thermochem::equilibrium::composition::{EquilibriumEnthalpySolveV1, EquilibriumSolveV1};
use fs_thermochem::kinetics::gri30::{Gri30Calorics, cantera_gri30};
use fs_thermochem::kinetics::hydrogen::{HydrogenCalorics, cantera_h2o2};
use fsci_integrate::{BdfSolver, BdfSolverConfig, OdeSolverState, ToleranceValue};
use fsci_runtime::RuntimeMode;

#[test]
fn cantera_h2o2_loads_10_species_29_channels() {
    let mech = cantera_h2o2(HydrogenCalorics::ContinuousAt300K)
        .expect("cantera_h2o2 (ohmech) mechanism must load");
    assert_eq!(mech.thermodynamics().models().len(), 10);
    assert_eq!(mech.reactions().len(), 29);
    assert!(
        mech.reactions().iter().all(|r| r.is_reversible()),
        "ohmech channels should be reversible"
    );
}

#[test]
fn cantera_gri30_loads_53_species_325_channels() {
    let mech = cantera_gri30(Gri30Calorics::ContinuousAt300K)
        .expect("cantera_gri30 (GRI-Mech 3.0) mechanism must load");
    assert_eq!(mech.thermodynamics().models().len(), 53);
    assert_eq!(mech.reactions().len(), 325);
    let irrev = mech.reactions().iter().filter(|r| !r.is_reversible()).count();
    assert_eq!(irrev, 16, "GRI-Mech 3.0 carries 16 irreversible channels");
}

#[test]
fn adiabatic_h2_o2_equilibrium_closes_residuals() {
    let mech = cantera_h2o2(HydrogenCalorics::ContinuousAt300K)
        .expect("cantera_h2o2 must load");
    let eq = mech.thermodynamics();

    let h2 = SpeciesId::new("H2").expect("H2 id");
    let o2 = SpeciesId::new("O2").expect("O2 id");
    let feed = vec![(h2, Amount::new(1.0)), (o2, Amount::new(0.5))];
    let p_atm = Pressure::new(101_325.0);
    let t_in = Temperature::new(300.0);

    let controls = EquilibriumEnthalpySolveV1 {
        equilibrium: EquilibriumSolveV1 {
            relative_balance_tolerance: 1e-11,
            dimensionless_potential_tolerance: 1e-10,
            maximum_iterations: 256,
            maximum_backtracks: 32,
        },
        minimum_temperature_k: 300.0,
        maximum_temperature_k: fs_thermochem::kinetics::hydrogen::MAXIMUM_TEMPERATURE_K,
        enthalpy_tolerance_j: 1e-5,
        maximum_temperature_iterations: 128,
    };

    let sol = eq
        .equilibrate_hp(p_atm, &feed, t_in, controls, || false)
        .expect("stoichiometric H2 + 0.5 O2 adiabatic HP equilibrium must converge");
    assert!(sol.is_bound_to(eq));

    let t_ad = sol.temperature().value();
    assert!(
        (2950.0..=3200.0).contains(&t_ad),
        "emergent stoichiometric H2/O2 adiabatic flame T expected ~3079 K, got {t_ad:.2} K"
    );
    let res = sol.residuals();
    assert!(
        res.maximum_relative_element_residual < 1e-10,
        "element residual too large: {:e}",
        res.maximum_relative_element_residual
    );
    assert!(
        sol.relative_mass_residual().abs() < 1e-10,
        "mass residual too large: {:e}",
        sol.relative_mass_residual()
    );
    let dh = sol
        .enthalpy_residual()
        .expect("HP equilibrium has target enthalpy")
        .value()
        .abs();
    assert!(dh < 1e-5, "enthalpy residual too large: {dh:e} J");

    // Verify water is dominant product purely by Gibbs minimization (zero reaction rules).
    let x_h2o = sol
        .species()
        .iter()
        .find(|s| s.species.as_str() == "H2O")
        .expect("H2O present")
        .mole_fraction;
    assert!(x_h2o > 0.5, "expected H2O mole fraction > 0.5, got {x_h2o}");
    println!(
        "H2 + 0.5 O2 (300 K, 1 atm) emergent HP equilibrium [Estimated]: T_ad = {t_ad:.2} K, X_H2O = {x_h2o:.4}, max_elem_res = {:e}, dH = {:e} J",
        res.maximum_relative_element_residual, dh
    );
}

#[test]
fn bdf_solver_integrates_stiff_scalar_decay() {
    let mut rhs = |_t: f64, y: &[f64]| vec![-1000.0 * y[0]];
    let y0 = [1.0_f64];
    let t_end = 0.01_f64; // 10 e-foldings: exact y(0.01) = exp(-10)
    let config = BdfSolverConfig {
        t0: 0.0,
        y0: &y0,
        t_bound: t_end,
        rtol: 1e-8,
        atol: ToleranceValue::Scalar(1e-12),
        max_step: f64::INFINITY,
        first_step: None,
        mode: RuntimeMode::Strict,
        max_order: 5,
    };
    let mut solver = BdfSolver::new(&mut rhs, config).expect("BdfSolver::new must succeed");
    let mut steps = 0usize;
    while solver.state() == OdeSolverState::Running {
        let out = solver.step_with(&mut rhs).expect("BDF step must succeed");
        steps += 1;
        assert!(steps < 500, "stiff decay took excessive steps: {steps}");
        if out.state == OdeSolverState::Finished {
            break;
        }
    }
    assert!((solver.t() - t_end).abs() < 1e-14);
    let exact = (-10.0_f64).exp();
    let rel_err = (solver.y()[0] - exact).abs() / exact;
    assert!(
        rel_err < 1e-5,
        "stiff BDF decay y(0.01)={} vs exact={exact} (rel_err={rel_err:e}, steps={steps})",
        solver.y()[0]
    );
}

#[test]
fn staged_ccby_packs_roundtrip_via_fchem_packs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/delivery/FW-50/staged-packs");
    let expected = [
        ("fchem-pcm-ma11101896", 30usize, 88usize),
        ("fchem-pcm-polym13121987", 17usize, 75usize),
        ("fchem-pu-polym13081255", 36usize, 77usize),
        ("fchem-pu-ijms23147904", 38usize, 105usize),
    ];
    for (pack_id, want_obs, want_claims) in expected {
        let dir = root.join(pack_id);
        let raw_files = fchem_packs::emit::material_tsv::read_dir(&dir)
            .unwrap_or_else(|e| panic!("read_dir({pack_id}) failed: {e:?}"));
        let parsed = fchem_packs::emit::material_tsv::read(&raw_files)
            .unwrap_or_else(|e| panic!("read({pack_id}) failed: {e:?}"));
        assert_eq!(parsed.header.pack_id, pack_id);
        assert_eq!(parsed.header.licence, "CC-BY-4.0");
        assert_eq!(parsed.pack.claims().observation_ids().count(), want_obs, "{pack_id} obs");
        assert_eq!(parsed.pack.claims().claims_ordered().count(), want_claims, "{pack_id} claims");

        // Canonical write -> read -> write must be strictly byte-identical.
        let canonical1 = fchem_packs::emit::material_tsv::write(&parsed)
            .unwrap_or_else(|e| panic!("write1({pack_id}) failed: {e:?}"));
        let reparsed = fchem_packs::emit::material_tsv::read(&canonical1)
            .unwrap_or_else(|e| panic!("reread({pack_id}) failed: {e:?}"));
        let canonical2 = fchem_packs::emit::material_tsv::write(&reparsed)
            .unwrap_or_else(|e| panic!("write2({pack_id}) failed: {e:?}"));
        assert_eq!(
            canonical1, canonical2,
            "{pack_id}: emit -> read -> emit must be byte-identical"
        );
    }
}
