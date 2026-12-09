//! Integration, property, and planted-negative tests for `FW-54.02`:
//! 3-D Crippen–Havel distance-geometry molecular embedding, deterministic conformer
//! generation, proper-rotation SO(3) Kabsch alignment, and explicit-unit XYZ/extXYZ I/O.

use core::f64::consts::PI;

use fchem_molgraph::read_smiles;
use fsci_linalg::{DecompOptions, svd};
use r004_abinitio::EpistemicColor;
use r004_abinitio::geom3d::{
    DistanceBounds, EmbedConfig, Geometry3d, LengthUnit, embed_conformers, embed_smiles,
    expand_molecule, ideal_bond_length_ang, kabsch_rmsd, read_xyz, signed_chiral_volume,
    write_extxyz, write_xyz,
};

/// Maximum out-of-plane distance [Å] of `pts` from their SVD best-fit plane.
fn max_out_of_plane_ang(pts: &[[f64; 3]]) -> f64 {
    let n = pts.len() as f64;
    let mut mean = [0.0_f64; 3];
    for p in pts {
        mean[0] += p[0];
        mean[1] += p[1];
        mean[2] += p[2];
    }
    mean[0] /= n;
    mean[1] /= n;
    mean[2] /= n;
    let centered: Vec<Vec<f64>> = pts
        .iter()
        .map(|p| vec![p[0] - mean[0], p[1] - mean[1], p[2] - mean[2]])
        .collect();
    let res = svd(&centered, DecompOptions::default()).expect("svd plane");
    // Normal vector is the right singular vector for the smallest singular value (row 2 of V^T).
    let normal = [res.vt[2][0], res.vt[2][1], res.vt[2][2]];
    let nn = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
    pts.iter()
        .map(|p| {
            ((p[0] - mean[0]) * normal[0]
                + (p[1] - mean[1]) * normal[1]
                + (p[2] - mean[2]) * normal[2])
                .abs()
                / nn
        })
        .fold(0.0_f64, f64::max)
}

/// Build an arbitrary proper SO(3) rotation matrix via Rodrigues' formula.
fn rodrigues_rotation(axis: [f64; 3], angle_rad: f64) -> [[f64; 3]; 3] {
    let norm = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    let (kx, ky, kz) = (axis[0] / norm, axis[1] / norm, axis[2] / norm);
    let c = angle_rad.cos();
    let s = angle_rad.sin();
    let t = 1.0 - c;
    [
        [t * kx * kx + c, t * kx * ky - s * kz, t * kx * kz + s * ky],
        [t * kx * ky + s * kz, t * ky * ky + c, t * ky * kz - s * kx],
        [t * kx * kz - s * ky, t * ky * kz + s * kx, t * kz * kz + c],
    ]
}

fn apply_se3(pts: &[[f64; 3]], r: [[f64; 3]; 3], trans: [f64; 3]) -> Vec<[f64; 3]> {
    pts.iter()
        .map(|p| {
            [
                r[0][0] * p[0] + r[0][1] * p[1] + r[0][2] * p[2] + trans[0],
                r[1][0] * p[0] + r[1][1] * p[1] + r[1][2] * p[2] + trans[1],
                r[2][0] * p[0] + r[2][1] * p[1] + r[2][2] * p[2] + trans[2],
            ]
        })
        .collect()
}

#[test]
fn embed_20_benchmark_molecules_and_roundtrip_xyz() {
    let benchmarks: [(&str, &str); 20] = [
        ("H2", "[H][H]"),
        ("H2O", "O"),
        ("NH3", "N"),
        ("CH4", "C"),
        ("C2H4", "C=C"),
        ("C2H2", "C#C"),
        ("HCOOH", "O=CO"),
        ("HCN", "C#N"),
        ("CH3Cl", "CCl"),
        ("C6H6", "c1ccccc1"),
        ("cyclohexane", "C1CCCCC1"),
        ("ethanol", "CCO"),
        ("glycine", "NCC(=O)O"),
        ("urea", "NC(=O)N"),
        ("methyl_carbamate", "COC(=O)N"),
        ("epoxide", "C1CO1"),
        ("cyclopropane", "C1CC1"),
        ("butane", "CCCC"),
        ("formaldehyde", "C=O"),
        ("CO2", "O=C=O"),
    ];

    let cfg = EmbedConfig {
        seed: 0x5402_2026_1207_0001,
        strict_stereo: true,
        max_conformers: 1,
        num_trials: 8,
        rmsd_threshold_ang: 0.25,
        max_lbfgs_iter: 300,
    };

    let mut global_max_bond_err = 0.0_f64;
    let mut global_min_nonbonded = f64::INFINITY;
    let mut rows_json = Vec::with_capacity(benchmarks.len());

    for (name, smiles) in benchmarks {
        let mol = read_smiles(smiles).unwrap_or_else(|e| panic!("{name} ({smiles}): {e}"));
        let exp = expand_molecule(&mol, true).unwrap_or_else(|e| panic!("{name}: expand {e}"));
        let geom = embed_smiles(smiles, cfg).unwrap_or_else(|e| panic!("{name}: embed {e}"));
        assert_eq!(geom.epistemic, EpistemicColor::Estimated);
        assert!(!geom.is_qm_minimum);
        assert_eq!(geom.atomic_numbers.len(), exp.n_atoms());
        assert!(
            geom.coords_bohr
                .iter()
                .all(|c| c.iter().all(|v| v.is_finite())),
            "{name}: non-finite coordinates"
        );

        // 1-2 bond-length check: all within ±0.12 Å of ideal Pyykko/Cordero length.
        let mut bonded = vec![vec![false; exp.n_atoms()]; exp.n_atoms()];
        let mut max_bond_err = 0.0_f64;
        for b in &exp.bonds {
            bonded[b.a][b.b] = true;
            bonded[b.b][b.a] = true;
            let ideal = ideal_bond_length_ang(
                exp.atomic_numbers[b.a],
                exp.atomic_numbers[b.b],
                b.order,
                exp.hybridization[b.a],
                exp.hybridization[b.b],
            )
            .expect("valid Z");
            let got = geom.distance_ang(b.a, b.b);
            let err = (got - ideal).abs();
            max_bond_err = max_bond_err.max(err);
            assert!(
                err <= 0.12,
                "{name} bond ({},{}) got={got:.4} Å ideal={ideal:.4} Å err={err:.4} Å > 0.12",
                b.a,
                b.b
            );
        }
        global_max_bond_err = global_max_bond_err.max(max_bond_err);

        // Zero nonbonded clashes: d_ij > 1.2 Å for every non-bonded pair.
        let mut min_nb = f64::INFINITY;
        for (i, row) in bonded.iter().enumerate() {
            for (j, &is_bonded) in row.iter().enumerate().skip(i + 1) {
                if !is_bonded {
                    let d = geom.distance_ang(i, j);
                    min_nb = min_nb.min(d);
                    assert!(
                        d > 1.2,
                        "{name} nonbonded clash ({},{})={d:.4} Å <= 1.2 Å",
                        i,
                        j
                    );
                }
            }
        }
        if min_nb.is_finite() {
            global_min_nonbonded = global_min_nonbonded.min(min_nb);
        }

        // Molecule-specific geometric invariants.
        let coords_ang = geom.coords_angstrom();
        let mut oop_ang = 0.0_f64;
        match name {
            "C6H6" => {
                oop_ang = max_out_of_plane_ang(&coords_ang);
                assert!(
                    oop_ang < 0.02,
                    "benzene out-of-plane {oop_ang:.5} Å >= 0.02 Å"
                );
            }
            "CH4" => {
                for a in 1..5 {
                    for b in (a + 1)..5 {
                        let ang = geom.angle_deg(a, 0, b);
                        assert!(
                            (ang - 109.4712).abs() <= 3.0,
                            "methane H-C-H angle ({a},0,{b})={ang:.2}° outside 109.5 ± 3°"
                        );
                    }
                }
            }
            "cyclohexane" => {
                let ring_pts: Vec<[f64; 3]> = coords_ang[0..6].to_vec();
                oop_ang = max_out_of_plane_ang(&ring_pts);
                assert!(
                    oop_ang > 0.12,
                    "cyclohexane ring is unexpectedly flat (oop={oop_ang:.4} Å)"
                );
            }
            "CO2" => {
                let ang = geom.angle_deg(0, 1, 2);
                assert!((ang - 180.0).abs() <= 3.0, "CO2 angle={ang:.2}°");
            }
            "HCN" => {
                let ang = geom.angle_deg(2, 0, 1);
                assert!((ang - 180.0).abs() <= 3.0, "HCN angle={ang:.2}°");
            }
            "cyclopropane" => {
                for k in 0..3 {
                    let ang = geom.angle_deg((k + 2) % 3, k, (k + 1) % 3);
                    assert!((ang - 60.0).abs() <= 2.5, "cyclopropane angle={ang:.2}°");
                }
            }
            "epoxide" => {
                let ang_c = geom.angle_deg(1, 0, 2);
                assert!((ang_c - 60.0).abs() <= 6.0, "epoxide ring angle={ang_c:.2}°");
            }
            _ => {}
        }

        // Strict XYZ & extXYZ round-trip in BOTH Bohr and Angstrom.
        for unit in [LengthUnit::Bohr, LengthUnit::Angstrom] {
            let xyz_txt = write_xyz(&geom, unit);
            let parsed = read_xyz(&xyz_txt, None).expect("roundtrip xyz");
            assert_eq!(parsed.atomic_numbers, geom.atomic_numbers);
            assert_eq!(parsed.charge, geom.charge);
            assert_eq!(parsed.spin_2s, geom.spin_2s);
            for (p, g) in parsed.coords_bohr.iter().zip(geom.coords_bohr.iter()) {
                for axis in 0..3 {
                    assert!(
                        (p[axis] - g[axis]).abs() < 1e-10,
                        "{name} xyz {unit:?} roundtrip drift"
                    );
                }
            }
            let ext_txt = write_extxyz(&geom, unit);
            let parsed_ext = read_xyz(&ext_txt, Some(unit)).expect("roundtrip extxyz");
            for (p, g) in parsed_ext.coords_bohr.iter().zip(geom.coords_bohr.iter()) {
                for axis in 0..3 {
                    assert!((p[axis] - g[axis]).abs() < 1e-10);
                }
            }
        }

        let min_nb_str = if min_nb.is_finite() {
            format!("{min_nb:.4}")
        } else {
            "null".to_owned()
        };
        eprintln!(
            "[fw54/geom3d] {name:<17} n_atoms={:<2} max_bond_err={max_bond_err:.4} Å min_nb={min_nb_str} oop={oop_ang:.5} Å pen={:.3e}",
            exp.n_atoms(),
            geom.penalty
        );
        rows_json.push(format!(
            "{{\"name\":\"{name}\",\"smiles\":\"{smiles}\",\"n_atoms\":{},\"max_bond_err_ang\":{max_bond_err:.6},\"min_nonbonded_ang\":{min_nb_str},\"oop_ang\":{oop_ang:.6},\"penalty\":{:.6e}}}",
            exp.n_atoms(),
            geom.penalty
        ));
    }

    eprintln!(
        "[fw54/geom3d] SUMMARY 20/20 PASS: global_max_bond_err={global_max_bond_err:.4} Å (<=0.12), global_min_nonbonded={global_min_nonbonded:.4} Å (>1.2)"
    );
    eprintln!(
        "<<<ARTIFACT:geom3d_benchmark.json>>>\n{{\"schema\":\"fchem.fw54.geom3d_benchmark.v1\",\"bead\":\"FW-54.02\",\"epistemic\":{{\"color\":\"Estimated\",\"is_qm_minimum\":false,\"admitted\":false,\"writes_to_chemdb\":false}},\"count\":20,\"global_max_bond_err_ang\":{global_max_bond_err:.6},\"global_min_nonbonded_ang\":{global_min_nonbonded:.6},\"molecules\":[{}]}}\n<<<END:geom3d_benchmark.json>>>",
        rows_json.join(",")
    );
}

#[test]
fn chirality_opposite_signed_volumes_and_so3_non_collapse() {
    let cfg = EmbedConfig {
        seed: 0x5402_C41A_0000_0007,
        strict_stereo: true,
        max_conformers: 1,
        num_trials: 10,
        rmsd_threshold_ang: 0.25,
        max_lbfgs_iter: 300,
    };

    let pairs = [
        ("alanine", "C[C@H](N)C(=O)O", "C[C@@H](N)C(=O)O"),
        ("1-chloro-1-fluoroethane", "C[C@H](F)Cl", "C[C@@H](F)Cl"),
    ];

    for (label, smi_ccw, smi_cw) in pairs {
        let m_ccw = read_smiles(smi_ccw).expect("ccw smiles");
        let m_cw = read_smiles(smi_cw).expect("cw smiles");
        let e_ccw = expand_molecule(&m_ccw, true).expect("expand ccw");
        let e_cw = expand_molecule(&m_cw, true).expect("expand cw");
        assert_eq!(e_ccw.tetrahedrals.len(), 1);
        assert_eq!(e_cw.tetrahedrals.len(), 1);

        let g_ccw = embed_smiles(smi_ccw, cfg).expect("embed ccw");
        let g_cw = embed_smiles(smi_cw, cfg).expect("embed cw");
        let t_ccw = e_ccw.tetrahedrals[0];
        let t_cw = e_cw.tetrahedrals[0];
        let c_ccw = g_ccw.coords_angstrom();
        let c_cw = g_cw.coords_angstrom();
        let v_ccw = signed_chiral_volume(
            c_ccw[t_ccw.ligands[0]],
            c_ccw[t_ccw.ligands[1]],
            c_ccw[t_ccw.ligands[2]],
            c_ccw[t_ccw.ligands[3]],
        );
        let v_cw = signed_chiral_volume(
            c_cw[t_cw.ligands[0]],
            c_cw[t_cw.ligands[1]],
            c_cw[t_cw.ligands[2]],
            c_cw[t_cw.ligands[3]],
        );
        eprintln!("[fw54/geom3d] chiral {label}: V(@)={v_ccw:+.4} Å^3, V(@@)={v_cw:+.4} Å^3");
        assert!(v_ccw < -0.5, "{label}: expected V(@) < -0.5, got {v_ccw}");
        assert!(v_cw > 0.5, "{label}: expected V(@@) > +0.5, got {v_cw}");
        assert!(v_ccw * v_cw < 0.0, "{label}: enantiomers must have opposite sign");

        // Proper SO(3) Kabsch must NOT reflect enantiomers onto each other.
        let (enantiomer_rmsd, _) = kabsch_rmsd(&c_ccw, &c_cw).expect("kabsch");
        assert!(
            enantiomer_rmsd > 0.15,
            "{label}: enantiomer SO(3) RMSD too small ({enantiomer_rmsd:.4} Å)"
        );
    }
}

#[test]
fn kabsch_se3_invariance_determinism_conformers_and_explicit_radicals() {
    let cfg = EmbedConfig {
        seed: 0x1234_5678_9ABC_DEF0,
        strict_stereo: true,
        max_conformers: 1,
        num_trials: 6,
        rmsd_threshold_ang: 0.25,
        max_lbfgs_iter: 250,
    };
    let g1 = embed_smiles("NCC(=O)O", cfg).expect("glycine run 1");
    let g2 = embed_smiles("NCC(=O)O", cfg).expect("glycine run 2");
    // Bitwise identical seeded embedding across repeated runs.
    for (a, b) in g1.coords_bohr.iter().zip(g2.coords_bohr.iter()) {
        for axis in 0..3 {
            assert_eq!(a[axis].to_bits(), b[axis].to_bits(), "embedding not bitwise deterministic");
        }
    }

    // Kabsch RMSD < 1e-12 under arbitrary rigid proper rotations + translations.
    let pts = g1.coords_angstrom();
    let transforms = [
        ([1.0, 2.0, 3.0], 1.23456, [10.5, -4.2, 7.8]),
        ([-0.5, 1.0, -0.25], PI * 0.77, [-100.0, 55.3, 0.12]),
        ([0.0, 0.0, 1.0], PI, [3.25, -2.5, 1.75]),
    ];
    for (axis, angle, trans) in transforms {
        let r = rodrigues_rotation(axis, angle);
        let moved = apply_se3(&pts, r, trans);
        let (rmsd, _) = kabsch_rmsd(&moved, &pts).expect("kabsch");
        assert!(rmsd < 1e-12, "Kabsch SE(3) RMSD={rmsd:.3e} >= 1e-12");
    }

    // Conformer ensemble generation with heavy-atom RMSD pruning (0.25 Å default).
    let butane = read_smiles("CCCC").expect("butane");
    let conf_cfg = EmbedConfig {
        seed: 42,
        strict_stereo: true,
        max_conformers: 6,
        num_trials: 16,
        rmsd_threshold_ang: 0.25,
        max_lbfgs_iter: 200,
    };
    let confs_a = embed_conformers(&butane, conf_cfg).expect("confs a");
    let confs_b = embed_conformers(&butane, conf_cfg).expect("confs b");
    assert!(!confs_a.is_empty() && confs_a.len() <= 6);
    assert_eq!(confs_a.len(), confs_b.len());
    for i in 0..confs_a.len() {
        assert_eq!(confs_a[i].coords_bohr, confs_b[i].coords_bohr);
        let hi: Vec<[f64; 3]> = confs_a[i].coords_angstrom()[0..4].to_vec();
        for (j, conf_j) in confs_a.iter().enumerate().skip(i + 1) {
            let hj: Vec<[f64; 3]> = conf_j.coords_angstrom()[0..4].to_vec();
            let (r, _) = kabsch_rmsd(&hi, &hj).expect("pair rmsd");
            assert!(r >= 0.25 - 1e-9, "unpruned duplicate conformers ({i},{j}) rmsd={r:.4}");
        }
    }

    // Direct explicit open-shell atomic radicals H(2S), C(3P), N(4S), O(3P), F(2P), Cl(2P)
    // (which fchem-molgraph's closed-shell valence table rightly refuses with FCHEM-IO-SMILES-VALENCE).
    let bare_c_err = embed_smiles("[C]", cfg).expect_err("bare neutral C atom refused by SMILES valence");
    assert_eq!(bare_c_err.code, "FCHEM-IO-SMILES-VALENCE");
    for (z, spin_2s, sym) in [(1, 1, "H"), (6, 2, "C"), (7, 3, "N"), (8, 2, "O"), (9, 1, "F"), (17, 1, "Cl")] {
        let atom = Geometry3d::from_explicit(&[(z, [0.0, 0.0, 0.0])], LengthUnit::Bohr, 0, spin_2s, sym)
            .expect("explicit radical atom");
        assert_eq!(atom.symbols, vec![sym]);
        assert_eq!(atom.spin_2s, spin_2s);
        assert_eq!(atom.epistemic, EpistemicColor::Estimated);
        assert!(!atom.is_qm_minimum);
    }
}

#[test]
fn planted_negatives_refuse_with_exact_codes() {
    // Planted negative 1: XYZ without explicit length unit -> FCHEM-IO-XYZ-UNIT-AMBIG.
    let no_unit_xyz = "2\nwater fragment without unit declaration\nH 0.0 0.0 0.0\nH 0.0 0.0 0.74\n";
    let err1 = read_xyz(no_unit_xyz, None).expect_err("must refuse missing unit");
    assert_eq!(err1.code, "FCHEM-IO-XYZ-UNIT-AMBIG");

    // Also conflicting unit header vs CLI override -> FCHEM-IO-XYZ-UNIT-AMBIG.
    let conflict_xyz = "2\nunit=angstrom\nH 0.0 0.0 0.0\nH 0.0 0.0 0.74\n";
    let err1b = read_xyz(conflict_xyz, Some(LengthUnit::Bohr)).expect_err("must refuse conflicting unit");
    assert_eq!(err1b.code, "FCHEM-IO-XYZ-UNIT-AMBIG");

    // Planted negative 2: CC(O)F unspecified stereocenter in strict_stereo mode -> FCHEM-IO-SMILES-STEREO-AMBIG.
    let strict_cfg = EmbedConfig {
        strict_stereo: true,
        ..EmbedConfig::default()
    };
    let err2 = embed_smiles("CC(O)F", strict_cfg).expect_err("must refuse ambiguous stereocenter");
    assert_eq!(err2.code, "FCHEM-IO-SMILES-STEREO-AMBIG");

    // Non-strict mode allows explicit unannotated inspection when caller opts in.
    let relaxed_cfg = EmbedConfig {
        strict_stereo: false,
        num_trials: 2,
        max_lbfgs_iter: 120,
        ..EmbedConfig::default()
    };
    let g_rel = embed_smiles("CC(O)F", relaxed_cfg).expect("non-strict allows embedding");
    assert_eq!(g_rel.atomic_numbers.len(), 9);

    // Planted negative 3: impossible triangle-inequality bounds (L_ij > U_ij) -> FCHEM-GEOM-BOUNDS-INCONSISTENT, zero NaN.
    let mut direct_bad = DistanceBounds::new(3, 10.0);
    direct_bad.set_pair(0, 1, 2.5, 1.5, 10.0);
    let err3a = direct_bad.smooth_triangle_inequality().expect_err("direct L > U");
    assert_eq!(err3a.code, "FCHEM-GEOM-BOUNDS-INCONSISTENT");

    let mut tri_bad = DistanceBounds::new(3, 10.0);
    tri_bad.set_pair(0, 1, 1.0, 1.0, 10.0);
    tri_bad.set_pair(1, 2, 1.0, 1.0, 10.0);
    tri_bad.set_pair(0, 2, 3.0, 4.0, 10.0); // violates U(0,2) <= U(0,1) + U(1,2) = 2.0!
    let err3b = tri_bad.smooth_triangle_inequality().expect_err("transitive triangle violation");
    assert_eq!(err3b.code, "FCHEM-GEOM-BOUNDS-INCONSISTENT");

    // Unsupported element Z = 35 (Br) refused cleanly.
    let err_br = embed_smiles("CBr", strict_cfg).expect_err("Br outside H..Ar");
    assert_eq!(err_br.code, "FCHEM-RUNG-SOURCE-UNRESOLVED");

    // Pass-1 audit regressions: fail closed on malformed/conflicting XYZ charge/spin/parity & huge n_atoms.
    let bad_charge = "1\nunit=bohr charge=abc\nH 0.0 0.0 0.0\n";
    assert_eq!(read_xyz(bad_charge, None).unwrap_err().code, "FCHEM-IO-XYZ-SYNTAX");
    let bad_mult = "1\nunit=bohr multiplicity=0\nH 0.0 0.0 0.0\n";
    assert_eq!(read_xyz(bad_mult, None).unwrap_err().code, "FCHEM-IO-XYZ-SYNTAX");
    let conflict_spin = "1\nunit=bohr spin_2s=1 multiplicity=1\nH 0.0 0.0 0.0\n";
    assert_eq!(read_xyz(conflict_spin, None).unwrap_err().code, "FCHEM-IO-XYZ-SYNTAX");
    let neg_elec = "1\nunit=bohr charge=2 spin_2s=0\nH 0.0 0.0 0.0\n";
    assert_eq!(read_xyz(neg_elec, None).unwrap_err().code, "FCHEM-IO-XYZ-SYNTAX");
    let bad_parity = "3\nunit=bohr charge=0 spin_2s=1\nO 0.0 0.0 0.0\nH 1.4 1.1 0.0\nH -1.4 1.1 0.0\n";
    assert_eq!(read_xyz(bad_parity, None).unwrap_err().code, "FCHEM-IO-XYZ-SYNTAX");
    let huge_n = "999999999\nunit=bohr\nH 0.0 0.0 0.0\n";
    assert_eq!(read_xyz(huge_n, None).unwrap_err().code, "FCHEM-IO-XYZ-SYNTAX");
    let bad_cfg = EmbedConfig {
        rmsd_threshold_ang: -0.1,
        ..strict_cfg
    };
    assert_eq!(
        embed_smiles("C", bad_cfg).unwrap_err().code,
        "FCHEM-GEOM-INVALID-CONFIG"
    );

    // Pass-1 audit regressions: hypervalent S/P hybridization & endocyclic ring double bonds.
    let so2 = embed_smiles("O=S=O", strict_cfg).expect("bent SO2 must embed");
    let oso_deg = so2.angle_deg(0, 1, 2);
    assert!(
        (108.0..=132.0).contains(&oso_deg),
        "SO2 must be bent sp2 (~119°), got {oso_deg:.2}°"
    );
    let sulfone = embed_smiles("CS(=O)(=O)C", strict_cfg).expect("tetrahedral dimethyl sulfone");
    let csc_deg = sulfone.angle_deg(0, 1, 4);
    assert!(
        (95.0..=125.0).contains(&csc_deg),
        "CS(=O)(=O)C must be tetrahedral (~109.5°), got {csc_deg:.2}°"
    );
    let h3po4 = embed_smiles("OP(=O)(O)O", strict_cfg).expect("tetrahedral H3PO4");
    assert!(h3po4.penalty < 1e-3, "H3PO4 penalty too large: {}", h3po4.penalty);
    let dmso = embed_smiles("CS(=O)C", strict_cfg).expect("pyramidal DMSO");
    assert!(dmso.penalty < 1e-3, "DMSO penalty too large: {}", dmso.penalty);
    let cyclohexene = embed_smiles("C1=CCCCC1", strict_cfg).expect("cyclohexene");
    assert!(
        cyclohexene.penalty < 1e-2,
        "cyclohexene endocyclic double bond penalty={}",
        cyclohexene.penalty
    );
    let cyclopentene = embed_smiles("C1=CCCC1", strict_cfg).expect("cyclopentene");
    assert!(
        cyclopentene.penalty < 1e-2,
        "cyclopentene endocyclic double bond penalty={}",
        cyclopentene.penalty
    );
}
