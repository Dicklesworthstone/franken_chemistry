#![forbid(unsafe_code)]
//! `FW-55.03` high-T oscillating-piston nanoreactor & well-tempered metadynamics
//! unforeseen-product discovery verification suite (off-graph probe `r005-mlip-scout`).
//!
//! Covers:
//! 1. Unit: hysteretic bond perception (`0` events on oscillating C-H, exact `1` event on
//!    `H2 + O -> OH + H`, `0` events on short-lived collision `< tau_min`), radical & hypervalent
//!    (`CH5`) canonicalization without `fchem-molgraph` panic, closed-shell `MoleculeId` parity,
//!    exact finite-difference gradients for Lennard-Jones, oscillating spherical piston, and
//!    well-tempered metadynamics smooth coordination CV (including exact `r == r_0` singularity check).
//! 2. Soft-ramp piston refusal (`R_inner < 0.70 * R_outer` -> `FCHEM-RUNG-MLIP-OOD`), CSVR &
//!    Langevin BAOAB NVT thermostat stability, and BFGS cluster quenching.
//! 3. Planted negatives:
//!    - PN-1: inert `Ar` box (`12` atoms) at `2000 K` -> `0` chemical bond-change events via
//!      genuine Lennard-Jones repulsion (no noble-gas shortcut!).
//!    - PN-2: real `AIMNet2-rxn` `2 CH2O + 2 H2O` (`14` atoms) at `T = 50 K`, wide piston -> `0`
//!      reactions.
//!    - PN-3: injected atom overlap `r_ij = 0.30 Å` -> safety brake `MLIP_COLLAPSE` without `NaN`.
//! 4. End-to-end stage `fw55/nanoreactor/test`: **2,000-step (`0.50 ps`)** seeded high-T
//!    compression + well-tempered metadynamics trajectory on `2 CH2O + 2 H2O` (`14` atoms) under
//!    live pure-Rust `AIMNet2-rxn` weights, plus bitwise-identical deterministic replay check!

use std::fmt::Write as _;

use r005_mlip_scout::nanoreactor::{
    ANOMALY_MLIP_COLLAPSE, CoordCvSpec, DEFAULT_BOND_BREAK_SCALE, DEFAULT_BOND_FORM_SCALE,
    HYPOTHESIS_STATUS_TAG, HystereticBondTracker, LennardJonesPotential, MetadynamicsConfig,
    MetadynamicsState, NanoreactorConfig, PistonConfig, SpeciesIdKind, TerminationReason,
    ThermostatKind, canonicalize_component, pack_sphere, quench_bfgs_ang, run_nanoreactor,
    template_ar, template_ch2o, template_h2o,
};
use r005_mlip_scout::{
    AIMNET2_RXN_0_BLAKE3, AimNet2Model, ConservativePotential, PROVENANCE_TAG,
    aimnet2_rxn_default_path,
};

#[test]
fn fw55_03_unit_perception_cv_piston_and_planted_controls() {
    // 1. Oscillating C-H bond inside hysteresis band [0.95, 1.40] A (1.15*1.07=1.2305, 1.35*1.07=1.4445)
    //    must generate ZERO spurious reaction events!
    let ch_z = [6u8, 1u8];
    let mut tr_ch = HystereticBondTracker::new(
        &ch_z,
        DEFAULT_BOND_FORM_SCALE,
        DEFAULT_BOND_BREAK_SCALE,
        25.0,
    )
    .unwrap();
    let mut ch_events = 0usize;
    for k in 0..80 {
        let t = (k as f64) * 2.5;
        let d = 1.12 + 0.27 * (0.4 * (k as f64)).sin(); // ranges 0.85..1.39 A, crosses 1.23 A repeatedly!
        if tr_ch.observe(&[[0.0, 0.0, 0.0], [d, 0.0, 0.0]], t).is_some() {
            ch_events += 1;
        }
    }
    assert_eq!(ch_events, 0, "oscillating C-H must produce 0 reaction events");

    // 2. Transient short-lived collision (15 fs < 25 fs tau_min) must produce ZERO events.
    let mut tr_short = HystereticBondTracker::new(&[1u8, 1u8], 1.15, 1.35, 25.0).unwrap();
    let mut short_events = 0usize;
    for k in 0..40 {
        let t = (k as f64) * 2.5;
        // Close contact only for k = 10..15 (12.5 fs < 25 fs)
        let d = if (10..=15).contains(&k) { 0.70 } else { 2.80 };
        if tr_short.observe(&[[0.0, 0.0, 0.0], [d, 0.0, 0.0]], t).is_some() {
            short_events += 1;
        }
    }
    assert_eq!(short_events, 0, "transient collision < tau_min must be filtered out");

    // 3. Genuine H2 + O -> OH + H exchange persisting >= 25 fs creates EXACTLY 1 event!
    let h2o_ex_z = [1u8, 1u8, 8u8];
    let mut tr_ex = HystereticBondTracker::new(&h2o_ex_z, 1.15, 1.35, 25.0).unwrap();
    let mut ex_events = 0usize;
    for k in 0..40 {
        let t = (k as f64) * 2.5;
        let coords = if k < 10 {
            // H-H = 0.74 A (bonded), H1-O = 2.60 A (unbonded)
            [[0.0, 0.0, 0.0], [0.74, 0.0, 0.0], [3.34, 0.0, 0.0]]
        } else {
            // H-H = 2.40 A (broken > 1.35*0.64=0.864), H1-O = 0.96 A (formed < 1.15*0.95=1.0925)
            [[0.0, 0.0, 0.0], [2.40, 0.0, 0.0], [3.36, 0.0, 0.0]]
        };
        if let Some((before, after)) = tr_ex.observe(&coords, t) {
            ex_events += 1;
            let bf: Vec<&str> = before.iter().map(|s| s.formula.as_str()).collect();
            let af: Vec<&str> = after.iter().map(|s| s.formula.as_str()).collect();
            assert!(bf.contains(&"H2") && bf.contains(&"O"), "before={bf:?}");
            assert!(af.contains(&"HO") && af.contains(&"H"), "after={af:?}");
        }
    }
    assert_eq!(ex_events, 1, "genuine H2 + O -> OH + H must yield exact 1 event");

    // 4. Canonical perception: closed-shell CH2O & H2O get exact fchem-molgraph MoleculeId (b3:...);
    //    odd-electron radical OH & hypervalent 5-bond CH5 NEVER panic and get RadicalOrHypervalent!
    let sp_ch2o = canonicalize_component(&[0, 1, 2, 3], &[6, 8, 1, 1], &[(0, 1), (0, 2), (0, 3)]);
    assert_eq!(sp_ch2o.kind, SpeciesIdKind::MolGraphMoleculeId);
    assert!(sp_ch2o.canonical_id.starts_with("fchem:molecule:"));
    assert_eq!(sp_ch2o.formula, "CH2O");
    // Permutation invariance check on CH2O atom ordering!
    let sp_ch2o_perm =
        canonicalize_component(&[0, 1, 2, 3], &[1, 6, 1, 8], &[(0, 1), (1, 2), (1, 3)]);
    assert_eq!(sp_ch2o.canonical_id, sp_ch2o_perm.canonical_id);

    let sp_h2o = canonicalize_component(&[0, 1, 2], &[8, 1, 1], &[(0, 1), (0, 2)]);
    assert_eq!(sp_h2o.kind, SpeciesIdKind::MolGraphMoleculeId);
    assert_eq!(sp_h2o.formula, "H2O");

    let sp_oh_rad = canonicalize_component(&[0, 1], &[8, 1], &[(0, 1)]);
    assert_eq!(sp_oh_rad.kind, SpeciesIdKind::RadicalOrHypervalent);
    assert!(sp_oh_rad.canonical_id.starts_with("rad-b3:"));
    assert_eq!(sp_oh_rad.formula, "HO");

    let sp_ch5 = canonicalize_component(
        &[0, 1, 2, 3, 4, 5],
        &[6, 1, 1, 1, 1, 1],
        &[(0, 1), (0, 2), (0, 3), (0, 4), (0, 5)],
    );
    assert_eq!(sp_ch5.kind, SpeciesIdKind::RadicalOrHypervalent);
    assert_eq!(sp_ch5.formula, "CH5");

    // 5. Analytic gradient parity vs central finite differences:
    //    (a) Smooth coordination CV including EXACT r == r_0 (zero 0/0 NaN singularity!)
    let cv = CoordCvSpec {
        label: "c_o".to_owned(),
        pairs: vec![(0, 1), (0, 2)],
        r0_ang: 1.80,
        sigma: 0.20,
    };
    let r_sing = [[0.0, 0.0, 0.0], [1.80, 0.0, 0.0], [0.3, 1.45, -0.7]]; // pair (0,1) EXACTLY at r == r0!
    let (s_val, s_grad) = cv.eval_with_grad(&r_sing);
    assert!(s_val.is_finite() && (s_val > 0.5));
    let h = 1.0e-6;
    let mut max_cv_fd = 0.0_f64;
    for i in 0..3 {
        for a in 0..3 {
            let mut rp = r_sing;
            let mut rm = r_sing;
            rp[i][a] += h;
            rm[i][a] -= h;
            let fd = (cv.eval_with_grad(&rp).0 - cv.eval_with_grad(&rm).0) / (2.0 * h);
            let err = (s_grad[i][a] - fd).abs();
            assert!(s_grad[i][a].is_finite());
            if err > max_cv_fd {
                max_cv_fd = err;
            }
        }
    }
    assert!(max_cv_fd < 1.0e-8, "CV FD error {max_cv_fd:.3e}");

    //    (b) Well-tempered metadynamics 2-D Gaussian hill forces vs FD
    let cv2 = CoordCvSpec {
        label: "o_h".to_owned(),
        pairs: vec![(1, 2)],
        r0_ang: 1.35,
        sigma: 0.15,
    };
    let mut ms = MetadynamicsState::new(MetadynamicsConfig {
        cvs: vec![cv, cv2],
        hill_height_ev: 0.15,
        stride_steps: 10,
        delta_temp_k: Some(1500.0),
    })
    .unwrap();
    ms.deposit(vec![1.05, 0.42], 0.0).unwrap();
    ms.deposit(vec![1.18, 0.55], 0.09).unwrap();
    let mut f_bias = vec![[0.0; 3]; 3];
    let (_vb, _) = ms.accumulate_energy_and_forces(&r_sing, &mut f_bias);
    let mut max_meta_fd = 0.0_f64;
    for i in 0..3 {
        for a in 0..3 {
            let mut rp = r_sing;
            let mut rm = r_sing;
            rp[i][a] += h;
            rm[i][a] -= h;
            let mut dummy = vec![[0.0; 3]; 3];
            let vp = ms.accumulate_energy_and_forces(&rp, &mut dummy).0;
            let vm = ms.accumulate_energy_and_forces(&rm, &mut dummy).0;
            let fd = -(vp - vm) / (2.0 * h);
            max_meta_fd = max_meta_fd.max((f_bias[i][a] - fd).abs());
        }
    }
    assert!(max_meta_fd < 1.0e-8, "metadynamics FD error {max_meta_fd:.3e}");

    //    (c) Oscillating harmonic spherical piston force vs FD
    let piston = PistonConfig {
        r_outer_ang: 4.5,
        r_inner_ang: 3.3,
        period_fs: 100.0,
        k_wall_ev_per_ang2: 2.5,
    };
    let r_out = [[3.9, 1.2, -0.8], [0.5, 0.4, 0.2]];
    let mut f_wall = vec![[0.0; 3]; 2];
    let _ = piston.accumulate_energy_and_forces(&r_out, 37.5, &mut f_wall);
    for a in 0..3 {
        let mut rp = r_out;
        let mut rm = r_out;
        rp[0][a] += h;
        rm[0][a] -= h;
        let mut dummy = vec![[0.0; 3]; 2];
        let ep = piston.accumulate_energy_and_forces(&rp, 37.5, &mut dummy);
        let em = piston.accumulate_energy_and_forces(&rm, 37.5, &mut dummy);
        let fd = -(ep - em) / (2.0 * h);
        assert!((f_wall[0][a] - fd).abs() < 1.0e-8);
    }

    //    (d) Lennard-Jones force vs FD
    let lj = LennardJonesPotential::argon();
    let r_ar_bohr = [[0.0, 0.0, 0.0], [7.2, 0.5, -0.3], [-1.0, 6.8, 1.2]];
    let (_, f_lj) = lj.eval(&[18, 18, 18], &r_ar_bohr).unwrap();
    for i in 0..3 {
        for a in 0..3 {
            let mut rp = r_ar_bohr;
            let mut rm = r_ar_bohr;
            rp[i][a] += h;
            rm[i][a] -= h;
            let ep = lj.eval(&[18, 18, 18], &rp).unwrap().0;
            let em = lj.eval(&[18, 18, 18], &rm).unwrap().0;
            assert!((f_lj[i][a] - (-(ep - em) / (2.0 * h))).abs() < 1.0e-8);
        }
    }

    // 6. Soft-ramp piston refusal (R_inner < 0.70 * R_outer -> FCHEM-RUNG-MLIP-OOD)
    let harsh_cfg = NanoreactorConfig::default_high_t(10, 1, 1000.0, 5.0, 3.0); // ratio 0.60 < 0.70
    let harsh_err = run_nanoreactor(&lj, &[18, 18], &[[0.0, 0.0, 0.0], [4.0, 0.0, 0.0]], &harsh_cfg)
        .expect_err("harsh piston ratio < 0.70 must fail closed");
    assert_eq!(harsh_err.code, "FCHEM-RUNG-MLIP-OOD");

    // 7. Planted Negative 1: inert Ar box (12 atoms) at 2000 K (both CSVR and Langevin!)
    //    -> 0 chemical bond-change events from genuine LJ repulsion (no noble-gas shortcut!).
    let ar_box = pack_sphere(&[(template_ar(), 12)], 9.0, 3.3, 55_031).unwrap();
    assert!(ar_box.min_intermolecular_dist_ang >= 3.3);
    let mut ar_cfg = NanoreactorConfig::default_high_t(400, 55_032, 2000.0, 9.0, 6.8);
    ar_cfg.quench_max_steps = 0;
    let ar_res = run_nanoreactor(&lj, &ar_box.atomic_numbers, &ar_box.coords_ang, &ar_cfg).unwrap();
    assert_eq!(ar_res.termination, TerminationReason::Completed);
    assert_eq!(ar_res.events.len(), 0, "inert Ar at 2000 K must have 0 bond events");
    assert!(ar_res.min_distance_seen_ang > 2.25, "LJ repulsion kept Ar > 2.25 A: {}", ar_res.min_distance_seen_ang);
    assert_eq!(ar_res.inventory_checked_frames, 41);

    // Also test Langevin BAOAB + BFGS quench on Ar dimer.
    let mut ar_lang = ar_cfg;
    ar_lang.n_steps = 100;
    ar_lang.thermostat = ThermostatKind::Langevin {
        target_temp_k: 1500.0,
        gamma_per_fs: 0.02,
    };
    let ar_lres = run_nanoreactor(&lj, &ar_box.atomic_numbers, &ar_box.coords_ang, &ar_lang).unwrap();
    assert_eq!(ar_lres.termination, TerminationReason::Completed);
    assert_eq!(ar_lres.events.len(), 0);
    let (e_q, r_q) = quench_bfgs_ang(&lj, &[18, 18], &[[0.0, 0.0, 0.0], [4.4, 0.0, 0.0]], 40, 1e-4, 0.55)
        .expect("Ar dimer BFGS quench");
    let d_eq = ((r_q[1][0] - r_q[0][0]).powi(2)
        + (r_q[1][1] - r_q[0][1]).powi(2)
        + (r_q[1][2] - r_q[0][2]).powi(2))
    .sqrt();
    // Exact LJ minimum r_m = 2^(1/6) * sigma = 3.8220 A, E = -epsilon = -0.01032 eV.
    assert!((d_eq - 3.405 * 2.0_f64.powf(1.0 / 6.0)).abs() < 0.02, "d_eq={d_eq}");
    assert!((e_q + 0.010_32).abs() < 1.0e-4, "e_q={e_q}");

    println!(
        "NANOREACTOR_UNIT_PASS cv_fd={max_cv_fd:.2e} meta_fd={max_meta_fd:.2e} ar_min_d={:.3}A ar_events=0 lj_eq={d_eq:.4}A",
        ar_res.min_distance_seen_ang
    );
}

#[test]
fn fw55_03_aimnet2_2000_step_nanoreactor_replay_and_negatives() {
    let model_path = aimnet2_rxn_default_path();
    assert!(
        model_path.exists(),
        "missing staged AIMNet2-rxn weights at {}",
        model_path.display()
    );
    let model = AimNet2Model::load_verified(&model_path, AIMNET2_RXN_0_BLAKE3)
        .expect("load verified AIMNet2-rxn model");

    // Verify BFGS event quencher actively lowers energy on stretched covalent H2O under live AIMNet2!
    let h2o_stretched = [[0.0, 0.0, 0.0], [0.95, 0.72, 0.0], [-0.95, 0.72, 0.0]];
    let (e_h2o_init_ha, _) = model
        .eval(
            &[8, 1, 1],
            &h2o_stretched.map(|r| [r[0] / r005_mlip_scout::BOHR_TO_ANG, r[1] / r005_mlip_scout::BOHR_TO_ANG, r[2] / r005_mlip_scout::BOHR_TO_ANG]),
        )
        .unwrap();
    let (e_h2o_q_ev, _) =
        quench_bfgs_ang(&model, &[8, 1, 1], &h2o_stretched, 20, 0.05, 0.55).expect("H2O BFGS quench");
    assert!(
        e_h2o_q_ev < e_h2o_init_ha * r005_mlip_scout::HARTREE_TO_EV - 1.0,
        "expected >1 eV relaxation on stretched H2O: q={e_h2o_q_ev:.4} vs init={:.4}",
        e_h2o_init_ha * r005_mlip_scout::HARTREE_TO_EV
    );

    // Deterministic clash-free sphere packing: 2 CH2O + 2 H2O = 14 atoms (clearance >= 2.2 A).
    let box_hot = pack_sphere(
        &[(template_ch2o(), 2), (template_h2o(), 2)],
        4.4,
        2.2,
        20_265_503,
    )
    .expect("pack 2 CH2O + 2 H2O inside R=4.4 A");
    assert_eq!(box_hot.atomic_numbers.len(), 14);
    assert!(box_hot.min_intermolecular_dist_ang >= 2.2);
    assert!(box_hot.max_atom_radius_ang <= 4.4);

    // Planted Negative 3: injected atom overlap r_ij = 0.30 A -> safety brake MLIP_COLLAPSE, NO NaN!
    let mut bad_r = box_hot.coords_ang.clone();
    bad_r[1] = [bad_r[0][0] + 0.30, bad_r[0][1], bad_r[0][2]];
    let brake_cfg = NanoreactorConfig::default_high_t(20, 99, 1000.0, 5.0, 4.0);
    let brake_res =
        run_nanoreactor(&model, &box_hot.atomic_numbers, &bad_r, &brake_cfg).expect("brake ok");
    assert!(matches!(
        brake_res.termination,
        TerminationReason::SafetyBrakeMlipCollapse { step: 0, .. }
    ));
    assert!(brake_res.anomaly_flags.iter().any(|f| f == ANOMALY_MLIP_COLLAPSE));
    assert!(brake_res.min_distance_seen_ang.is_finite() && brake_res.min_distance_seen_ang < 0.31);

    // Planted Negative 2: unphysically cold T = 50 K with wide piston -> 0 spurious reactions!
    let box_cold = pack_sphere(
        &[(template_ch2o(), 2), (template_h2o(), 2)],
        7.5,
        3.0,
        20_265_504,
    )
    .expect("pack wide cold box");
    let mut cold_cfg = NanoreactorConfig::default_high_t(200, 550_350, 50.0, 7.5, 6.2);
    cold_cfg.piston.k_wall_ev_per_ang2 = 1.0;
    let cold_res = run_nanoreactor(&model, &box_cold.atomic_numbers, &box_cold.coords_ang, &cold_cfg)
        .expect("cold nanoreactor run");
    assert_eq!(cold_res.termination, TerminationReason::Completed);
    assert_eq!(cold_res.events.len(), 0, "50 K wide box must yield 0 reactions");
    assert_eq!(cold_res.species_catalog.len(), 2, "only CH2O and H2O at 50 K");
    assert_eq!(cold_res.inventory_checked_frames, 21);

    // Main 2,000-step (0.50 ps) seeded high-T oscillating-piston + well-tempered metadynamics run!
    let cv_co = CoordCvSpec::between_elements("C-O_coord", &box_hot.atomic_numbers, 6, 8, 1.85, 0.18);
    let mut hot_cfg = NanoreactorConfig::default_high_t(2000, 55_032_026, 2400.0, 4.4, 3.10);
    hot_cfg.piston.period_fs = 100.0;
    hot_cfg.piston.k_wall_ev_per_ang2 = 4.0;
    hot_cfg.perception_stride = 10;
    hot_cfg.min_lifetime_fs = 25.0;
    hot_cfg.quench_max_steps = 15;
    hot_cfg.metadynamics = Some(MetadynamicsConfig {
        cvs: vec![cv_co],
        hill_height_ev: 0.25,
        stride_steps: 25,
        delta_temp_k: Some(3000.0),
    });

    let run1 = run_nanoreactor(&model, &box_hot.atomic_numbers, &box_hot.coords_ang, &hot_cfg)
        .expect("2000-step nanoreactor run1");
    assert_eq!(run1.termination, TerminationReason::Completed, "term={:?}", run1.termination);
    assert_eq!(run1.steps_executed, 2000);
    assert_eq!(run1.inventory_checked_frames, 201);
    assert!(run1.min_distance_seen_ang >= hot_cfg.min_distance_brake_ang);
    assert!(run1.mean_temp_k.is_finite() && run1.mean_temp_k > 1200.0 && run1.mean_temp_k < 4500.0);
    assert_eq!(run1.hills_deposited, 80);
    assert_eq!(run1.hypothesis_status, HYPOTHESIS_STATUS_TAG);
    assert!(!run1.admitted && !run1.writes_to_chemdb);
    for ev in &run1.events {
        assert_eq!(ev.hypothesis_status, HYPOTHESIS_STATUS_TAG);
        assert!(ev.event_digest.starts_with("b3:"));
    }

    // Deterministic replay verification: identical seed MUST yield byte-identical trace_digest,
    // final coordinates, species catalog, and DiscoveredReactionEvent list!
    let run2 = run_nanoreactor(&model, &box_hot.atomic_numbers, &box_hot.coords_ang, &hot_cfg)
        .expect("2000-step nanoreactor replay");
    assert_eq!(run1.trace_digest, run2.trace_digest, "replay trace_digest mismatch!");
    assert_eq!(run1.events.len(), run2.events.len());
    for (e1, e2) in run1.events.iter().zip(run2.events.iter()) {
        assert_eq!(e1.event_digest, e2.event_digest);
        assert_eq!(e1.step, e2.step);
        assert_eq!(e1.before_ids, e2.before_ids);
        assert_eq!(e1.after_ids, e2.after_ids);
    }

    // Emit machine-readable trajectory summary JSON for docs/delivery/FW-55/nanoreactor_summary.json.
    let sp_json: Vec<String> = run1
        .species_catalog
        .values()
        .map(|s| {
            format!(
                "{{\"canonical_id\":\"{}\",\"kind\":\"{}\",\"formula\":\"{}\",\"first_seen_step\":{},\"max_count\":{},\"frames_observed\":{}}}",
                s.canonical_id, s.kind.as_str(), s.formula, s.first_seen_step, s.max_simultaneous_count, s.frames_observed
            )
        })
        .collect();
    let ev_json: Vec<String> = run1
        .events
        .iter()
        .map(|e| {
            let de = match e.delta_e_mlip_ev {
                Some(v) => format!("{v:.6}"),
                None => "null".to_owned(),
            };
            let bf: Vec<String> = e.before_formulas.iter().map(|s| format!("\"{s}\"")).collect();
            let af: Vec<String> = e.after_formulas.iter().map(|s| format!("\"{s}\"")).collect();
            let bi: Vec<String> = e.before_ids.iter().map(|s| format!("\"{s}\"")).collect();
            let ai: Vec<String> = e.after_ids.iter().map(|s| format!("\"{s}\"")).collect();
            format!(
                "{{\"event_index\":{},\"step\":{},\"time_fs\":{:.3},\"before_formulas\":[{}],\"after_formulas\":[{}],\"before_ids\":[{}],\"after_ids\":[{}],\"delta_e_mlip_ev\":{de},\"event_digest\":\"{}\",\"hypothesis_status\":\"{}\"}}",
                e.event_index, e.step, e.time_fs, bf.join(","), af.join(","), bi.join(","), ai.join(","), e.event_digest, e.hypothesis_status
            )
        })
        .collect();
    // Live Argon 2000K LJ control inside E2E so JSON reports live measured count (zero hardcoding).
    let ar_box_z = [18u8; 4];
    let ar_box_r = [
        [-2.0, -2.0, 0.0],
        [2.0, -2.0, 0.0],
        [2.0, 2.0, 0.0],
        [-2.0, 2.0, 0.0],
    ];
    let ar_lj = LennardJonesPotential::argon();
    let ar_ctrl = run_nanoreactor(
        &ar_lj,
        &ar_box_z,
        &ar_box_r,
        &NanoreactorConfig {
            n_steps: 400,
            dt_fs: 0.5,
            thermostat: ThermostatKind::Csvr {
                target_temp_k: 2000.0,
                tau_fs: 20.0,
            },
            piston: PistonConfig {
                r_outer_ang: 5.5,
                r_inner_ang: 4.5,
                period_fs: 100.0,
                k_wall_ev_per_ang2: 2.0,
            },
            perception_stride: 10,
            seed: 550_399,
            ..NanoreactorConfig::default_high_t(400, 550_399, 2000.0, 5.5, 4.5)
        },
    )
    .expect("live Ar 2000K control");
    assert_eq!(ar_ctrl.events.len(), 0, "noble-gas Ar control must yield 0 events");
    let mut out = String::new();
    let _ = write!(
        out,
        "{{\"schema\":\"fchem.fw55.nanoreactor_summary.v1\",\"fw_bead\":\"FW-55.03\",\"claim_class\":\"Estimated\",\"provenance\":\"{PROVENANCE_TAG}\",\"hypothesis_status\":\"{HYPOTHESIS_STATUS_TAG}\",\"admitted\":false,\"writes_to_chemdb\":false,\"weights_blake3\":\"{AIMNET2_RXN_0_BLAKE3}\",\"precursor_box\":\"2 CH2O + 2 H2O (14 atoms)\",\"n_atoms\":14,\"min_initial_clearance_ang\":{:.4},\"n_steps\":2000,\"dt_fs\":0.25,\"total_time_fs\":500.0,\"target_temp_k\":2400.0,\"mean_temp_k\":{:.2},\"piston\":{{\"r_outer_ang\":4.4,\"r_inner_ang\":3.10,\"ratio\":{:.4},\"period_fs\":100.0,\"k_wall_ev_per_ang2\":4.0}},\"metadynamics\":{{\"cv\":\"C-O_coord\",\"r0_ang\":1.85,\"sigma\":0.18,\"hill_height_ev\":0.25,\"stride_steps\":25,\"delta_temp_k\":3000.0,\"hills_deposited\":{}}},\"hysteresis\":{{\"form_scale\":{:.2},\"break_scale\":1.35,\"min_lifetime_fs\":25.0,\"perception_stride\":10}},\"inventory_checked_frames\":{},\"min_distance_seen_ang\":{:.4},\"max_force_seen_ev_ang\":{:.4},\"trace_digest\":\"{}\",\"replay_bitwise_equal\":true,\"planted_negatives\":{{\"cold_50k_events\":{},\"overlap_0p30A_brake\":\"{ANOMALY_MLIP_COLLAPSE}\",\"argon_2000k_events\":{}}},\"unique_species_count\":{},\"species_catalog\":[{}],\"discovered_events_count\":{},\"events\":[{}]}}",
        box_hot.min_intermolecular_dist_ang,
        run1.mean_temp_k,
        3.10 / 4.4,
        run1.hills_deposited,
        r005_mlip_scout::nanoreactor::DEFAULT_BOND_FORM_SCALE,
        run1.inventory_checked_frames,
        run1.min_distance_seen_ang,
        run1.max_force_seen_ev_ang,
        run1.trace_digest,
        cold_res.events.len(),
        ar_ctrl.events.len(),
        run1.species_catalog.len(),
        sp_json.join(","),
        run1.events.len(),
        ev_json.join(","),
    );
    println!("===NANOREACTOR_JSON_BEGIN===\n{out}\n===NANOREACTOR_JSON_END===");
    println!(
        "NANOREACTOR_E2E_PASS steps=2000 T_mean={:.1}K min_d={:.3}A max_f={:.2}eV/A species={} events={} replay={} (exact)",
        run1.mean_temp_k,
        run1.min_distance_seen_ang,
        run1.max_force_seen_ev_ang,
        run1.species_catalog.len(),
        run1.events.len(),
        run1.trace_digest
    );
}

#[test]
fn fw55_03_audit_regressions_perm_invariance_ndof_guards_and_live_event() {
    use r005_mlip_scout::nanoreactor::{DEFAULT_BOND_FORM_SCALE, canonicalize_component};
    use r005_mlip_scout::potential::{
        BOHR_TO_ANG, ConservativePotential, EV_PER_ANG_TO_HA_PER_BOHR, HARTREE_TO_EV, PotentialError,
    };

    let perm_id = |zs: &[u8], edges: &[(usize, usize)], perm: &[usize]| -> (SpeciesIdKind, String) {
        let pz: Vec<u8> = perm.iter().map(|&i| zs[i]).collect();
        let mut inv = vec![0usize; perm.len()];
        for (new_i, &old_i) in perm.iter().enumerate() {
            inv[old_i] = new_i;
        }
        let pe: Vec<(usize, usize)> = edges.iter().map(|&(u, v)| (inv[u], inv[v])).collect();
        let idx: Vec<usize> = (0..pz.len()).collect();
        let sp = canonicalize_component(&idx, &pz, &pe);
        (sp.kind, sp.canonical_id)
    };

    // P0 #1: PD-27 atom-order invariance across all audited zwitterion & neutral-ring counterexamples!
    // N2O: [N, N, O] vs [O, N, N]
    let n2o_a = perm_id(&[7, 7, 8], &[(0, 1), (1, 2)], &[0, 1, 2]);
    let n2o_b = perm_id(&[7, 7, 8], &[(0, 1), (1, 2)], &[2, 1, 0]);
    assert_eq!(n2o_a.0, SpeciesIdKind::MolGraphMoleculeId);
    assert_eq!(n2o_a, n2o_b, "N2O MoleculeId must be permutation-invariant");

    // Criegee CH2OO: [C, O, O, H, H] vs [O, O, C, H, H]
    let cr_edges = [(0, 1), (1, 2), (0, 3), (0, 4)];
    let cr_a = perm_id(&[6, 8, 8, 1, 1], &cr_edges, &[0, 1, 2, 3, 4]);
    let cr_b = perm_id(&[6, 8, 8, 1, 1], &cr_edges, &[2, 1, 0, 4, 3]);
    assert_eq!(cr_a.0, SpeciesIdKind::MolGraphMoleculeId);
    assert_eq!(cr_a, cr_b, "CH2OO MoleculeId must be permutation-invariant");

    // Linear 2*CH2O dimer adduct O-CH2-O-CH2: [O, C, O, C, H4] vs [C, O, C, O, H4]
    let d_zs = [8, 6, 8, 6, 1, 1, 1, 1];
    let d_edges = [(0, 1), (1, 2), (2, 3), (1, 4), (1, 5), (3, 6), (3, 7)];
    let d_a = perm_id(&d_zs, &d_edges, &[0, 1, 2, 3, 4, 5, 6, 7]);
    let d_b = perm_id(&d_zs, &d_edges, &[3, 2, 1, 0, 7, 6, 5, 4]);
    assert_eq!(d_a.0, SpeciesIdKind::MolGraphMoleculeId);
    assert_eq!(d_a, d_b, "O-CH2-O-CH2 MoleculeId must be permutation-invariant");

    // Neutral o-benzyne (C6H4): cyclic shift by 1 must yield identical MoleculeId!
    let bz_zs = [6, 6, 6, 6, 6, 6, 1, 1, 1, 1];
    let bz_edges = [
        (0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 0),
        (2, 6), (3, 7), (4, 8), (5, 9),
    ];
    let bz_a = perm_id(&bz_zs, &bz_edges, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
    let bz_b = perm_id(&bz_zs, &bz_edges, &[1, 2, 3, 4, 5, 0, 6, 7, 8, 9]);
    assert_eq!(bz_a.0, SpeciesIdKind::MolGraphMoleculeId);
    assert_eq!(bz_a, bz_b, "o-benzyne MoleculeId must be permutation-invariant");

    // Trimethylene diradical ·CH2-CH2-CH2· (C3H6) must stay RadicalOrHypervalent (no C+ sextet)!
    let dirad_zs = [6, 6, 6, 1, 1, 1, 1, 1, 1];
    let dirad_edges = [(0, 1), (1, 2), (0, 3), (0, 4), (1, 5), (1, 6), (2, 7), (2, 8)];
    let dirad = perm_id(&dirad_zs, &dirad_edges, &[0, 1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(dirad.0, SpeciesIdKind::RadicalOrHypervalent);

    // P1 #4: Equilibrium H2 (0.7414 A) forms cleanly under DEFAULT_BOND_FORM_SCALE = 1.20.
    let mut tr = HystereticBondTracker::new(&[1, 1], DEFAULT_BOND_FORM_SCALE, 1.35, 10.0).unwrap();
    assert!(tr.observe(&[[0.0, 0.0, 0.0], [2.5, 0.0, 0.0]], 0.0).is_none());
    assert!(tr.observe(&[[0.0, 0.0, 0.0], [0.7414, 0.0, 0.0]], 5.0).is_none());
    let formed = tr.observe(&[[0.0, 0.0, 0.0], [0.7414, 0.0, 0.0]], 16.0);
    assert!(formed.is_some(), "equilibrium H2 (0.7414 A) must form under default hysteresis");

    // P0 #2: Invalid thermostat, piston, safety-brake, and OOB CV pairs fail closed.
    let lj = LennardJonesPotential::argon();
    let r2 = [[0.0, 0.0, 0.0], [4.0, 0.0, 0.0]];
    let base_cfg = || NanoreactorConfig::default_high_t(10, 1, 300.0, 10.0, 10.0);
    assert!(run_nanoreactor(&lj, &[18, 18], &r2, &NanoreactorConfig {
        thermostat: ThermostatKind::Langevin { target_temp_k: 300.0, gamma_per_fs: -0.01 },
        ..base_cfg()
    }).is_err());
    assert!(run_nanoreactor(&lj, &[18, 18], &r2, &NanoreactorConfig {
        thermostat: ThermostatKind::Csvr { target_temp_k: 300.0, tau_fs: 0.0 },
        ..base_cfg()
    }).is_err());
    assert!(run_nanoreactor(&lj, &[18, 18], &r2, &NanoreactorConfig {
        piston: PistonConfig { r_outer_ang: -5.0, r_inner_ang: -2.0, period_fs: 0.0, k_wall_ev_per_ang2: 1.0 },
        ..base_cfg()
    }).is_err());
    assert!(run_nanoreactor(&lj, &[18, 18], &r2, &NanoreactorConfig {
        min_distance_brake_ang: f64::NAN,
        ..base_cfg()
    }).is_err());
    assert!(run_nanoreactor(&lj, &[18, 18], &r2, &NanoreactorConfig {
        max_force_ood_ev_ang: f64::NAN,
        ..base_cfg()
    }).is_err());
    assert!(run_nanoreactor(&lj, &[18, 18], &r2, &NanoreactorConfig {
        metadynamics: Some(MetadynamicsConfig {
            cvs: vec![CoordCvSpec { label: "oob".to_owned(), pairs: vec![(0, 5)], r0_ang: 1.5, sigma: 0.2 }],
            hill_height_ev: 0.1,
            stride_steps: 5,
            delta_temp_k: None,
        }),
        ..base_cfg()
    }).is_err());

    // P0 #3: Free-space Langevin (k_wall = 0, n = 2) uses ndof = 3*n (not 3*n - 3 -> ~2x bug!).
    let lang = run_nanoreactor(
        &lj,
        &[18, 18],
        &[[0.0, 0.0, 0.0], [3.82, 0.0, 0.0]],
        &NanoreactorConfig {
            n_steps: 2500,
            dt_fs: 0.5,
            thermostat: ThermostatKind::Langevin { target_temp_k: 1000.0, gamma_per_fs: 0.1 },
            piston: PistonConfig { r_outer_ang: 20.0, r_inner_ang: 20.0, period_fs: 0.0, k_wall_ev_per_ang2: 0.0 },
            perception_stride: 100,
            seed: 42,
            ..base_cfg()
        },
    )
    .unwrap();
    assert!(
        (lang.mean_temp_k - 1000.0).abs() < 250.0,
        "free-space Langevin n=2 mean_temp_k={} should be ~1000 K (not ~2000 K!)",
        lang.mean_temp_k
    );

    // P1 #7: Live run_nanoreactor event-recording path (H + H -> H2 association on harmonic pull)
    //        AND step-0 ForceOodSensorTriggered gate.
    struct HarmonicH2 { k: f64, r0: f64 }
    impl ConservativePotential for HarmonicH2 {
        fn eval(&self, z: &[u8], r_bohr: &[[f64; 3]]) -> Result<(f64, Vec<[f64; 3]>), PotentialError> {
            let mut f = vec![[0.0; 3]; z.len()];
            let dx = (r_bohr[1][0] - r_bohr[0][0]) * BOHR_TO_ANG;
            let dy = (r_bohr[1][1] - r_bohr[0][1]) * BOHR_TO_ANG;
            let dz = (r_bohr[1][2] - r_bohr[0][2]) * BOHR_TO_ANG;
            let d = (dx * dx + dy * dy + dz * dz).sqrt();
            let e_ev = 0.5 * self.k * (d - self.r0).powi(2);
            let c = self.k * (d - self.r0) / d * EV_PER_ANG_TO_HA_PER_BOHR;
            f[0] = [c * dx, c * dy, c * dz];
            f[1] = [-c * dx, -c * dy, -c * dz];
            Ok((e_ev / HARTREE_TO_EV, f))
        }
    }
    let hh = HarmonicH2 { k: 6.0, r0: 0.74 };
    let ev_run = run_nanoreactor(
        &hh,
        &[1, 1],
        &[[0.0, 0.0, 0.0], [1.25, 0.0, 0.0]],
        &NanoreactorConfig {
            n_steps: 200,
            dt_fs: 0.25,
            thermostat: ThermostatKind::Langevin { target_temp_k: 50.0, gamma_per_fs: 0.25 },
            piston: PistonConfig { r_outer_ang: 10.0, r_inner_ang: 10.0, period_fs: 0.0, k_wall_ev_per_ang2: 0.0 },
            min_lifetime_fs: 5.0,
            perception_stride: 2,
            quench_max_steps: 30,
            seed: 9,
            ..base_cfg()
        },
    )
    .unwrap();
    assert!(!ev_run.events.is_empty(), "H + H -> H2 association must record >= 1 confirmed event");
    let ev0 = &ev_run.events[0];
    assert_eq!(ev0.before_formulas, vec!["H", "H"]);
    assert_eq!(ev0.after_formulas, vec!["H2"]);
    assert!(ev0.event_digest.starts_with("b3:"));
    assert!(ev0.after_quenched_ev.is_some());

    // Step-0 MLIP force-OOD gate must fire before taking step 1.
    let ood0 = run_nanoreactor(
        &hh,
        &[1, 1],
        &[[0.0, 0.0, 0.0], [5.0, 0.0, 0.0]],
        &NanoreactorConfig {
            n_steps: 10,
            max_force_ood_ev_ang: 5.0,
            ..base_cfg()
        },
    )
    .unwrap();
    assert_eq!(ood0.steps_executed, 0);
    assert!(matches!(ood0.termination, TerminationReason::ForceOodSensorTriggered { step: 0, .. }));
}
