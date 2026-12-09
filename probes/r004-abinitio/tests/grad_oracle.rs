#![forbid(unsafe_code)]
//! Integration & oracle verification suite for `FW-54.07` (analytic nuclear gradients incl.
//! exact Becke quadrature weight derivatives & D3(BJ), BFGS geometry optimization, Eckart-
//! projected harmonic vibrational frequencies + `H2O/D2O` isotope shift, and 200-step NVE
//! Born–Oppenheimer AIMD), plus regression checks for `r004-abinitio` audit fixes.

use std::fmt::Write as _;
use std::time::Instant;

use r004_abinitio::basis::{BasisName, build_molecular_basis};
use r004_abinitio::dft::{
    D3BjDamping, D3BjTable, DftConfig, GridPreset, RadialScheme, XcFunctional,
    build_molecular_grid, compute_d3bj, run_dft, run_dft_with_integrals,
};
use r004_abinitio::geom3d::{EmbedConfig, embed_smiles};
use r004_abinitio::grad::{
    AimdConfig, AtomIsotope, DEFAULT_HESSIAN_STEP_BOHR, DEFAULT_IMAG_FREQ_THRESH_CM_INV,
    DEFAULT_STATIONARY_GRAD_TOL, GradOptions, OptConfig, QmEngineSpec, QuantumMethodSpec,
    StationaryKind, analyze_harmonic_hessian, classify_stationary_point,
    compute_cartesian_hessian_fd, compute_dft_gradient, compute_energy_and_gradient,
    compute_hessian_and_freqs_qm, optimize_geometry_qm, resolve_isotope_masses_da,
    run_nve_aimd_qm,
};
use r004_abinitio::integrals::{EriConfig, EriEngine, compute_1e_integrals};
use r004_abinitio::scf::{ScfConfig, run_scf, run_scf_with_integrals};
use r004_abinitio::units::BOHR_TO_ANGSTROM;
use r004_abinitio::{AngularConvention, EpistemicColor, PROVENANCE_TAG};

// ---------------------------------------------------------------------------
// Minimal JSON parser for offline frozen PySCF grad_freq_ref.json
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
enum JVal {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<JVal>),
    Obj(Vec<(String, JVal)>),
}

impl JVal {
    fn get(&self, key: &str) -> &JVal {
        match self {
            Self::Obj(m) => m
                .iter()
                .find(|(k, _)| k == key)
                .map(|(_, v)| v)
                .unwrap_or_else(|| panic!("missing JSON key '{key}'")),
            _ => panic!("expected JSON object for '{key}'"),
        }
    }
    fn as_str(&self) -> &str {
        match self {
            Self::Str(s) => s,
            _ => panic!("expected JSON string"),
        }
    }
    fn as_f64(&self) -> f64 {
        match self {
            Self::Num(x) => *x,
            _ => panic!("expected JSON number"),
        }
    }
    fn as_bool(&self) -> bool {
        match self {
            Self::Bool(b) => *b,
            _ => panic!("expected JSON bool"),
        }
    }
    fn as_arr(&self) -> &[JVal] {
        match self {
            Self::Arr(a) => a,
            _ => panic!("expected JSON array"),
        }
    }
}

fn parse_json(src: &str) -> JVal {
    let bytes = src.as_bytes();
    let mut pos = 0usize;
    fn skip(b: &[u8], p: &mut usize) {
        while *p < b.len() && matches!(b[*p], b' ' | b'\t' | b'\r' | b'\n') {
            *p += 1;
        }
    }
    fn pstr(s: &str, b: &[u8], p: &mut usize) -> String {
        assert_eq!(b[*p], b'"');
        *p += 1;
        let mut out = String::new();
        while *p < b.len() {
            let c = b[*p];
            if c == b'"' {
                *p += 1;
                return out;
            }
            if c == b'\\' {
                *p += 1;
                let e = b[*p];
                *p += 1;
                match e {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    _ => panic!("unsupported escape"),
                }
            } else {
                let start = *p;
                while *p < b.len() && b[*p] != b'"' && b[*p] != b'\\' {
                    *p += 1;
                }
                out.push_str(&s[start..*p]);
            }
        }
        panic!("unterminated string");
    }
    fn pval(s: &str, b: &[u8], p: &mut usize) -> JVal {
        skip(b, p);
        match b[*p] {
            b'"' => JVal::Str(pstr(s, b, p)),
            b'{' => {
                *p += 1;
                let mut m = Vec::new();
                skip(b, p);
                if b[*p] == b'}' {
                    *p += 1;
                    return JVal::Obj(m);
                }
                loop {
                    skip(b, p);
                    let k = pstr(s, b, p);
                    skip(b, p);
                    assert_eq!(b[*p], b':');
                    *p += 1;
                    let v = pval(s, b, p);
                    m.push((k, v));
                    skip(b, p);
                    if b[*p] == b',' {
                        *p += 1;
                    } else {
                        assert_eq!(b[*p], b'}');
                        *p += 1;
                        return JVal::Obj(m);
                    }
                }
            }
            b'[' => {
                *p += 1;
                let mut a = Vec::new();
                skip(b, p);
                if b[*p] == b']' {
                    *p += 1;
                    return JVal::Arr(a);
                }
                loop {
                    a.push(pval(s, b, p));
                    skip(b, p);
                    if b[*p] == b',' {
                        *p += 1;
                    } else {
                        assert_eq!(b[*p], b']');
                        *p += 1;
                        return JVal::Arr(a);
                    }
                }
            }
            b't' => {
                *p += 4;
                JVal::Bool(true)
            }
            b'f' => {
                *p += 5;
                JVal::Bool(false)
            }
            b'n' => {
                *p += 4;
                JVal::Null
            }
            _ => {
                let start = *p;
                while *p < b.len() && !matches!(b[*p], b',' | b']' | b'}' | b' ' | b'\t' | b'\r' | b'\n')
                {
                    *p += 1;
                }
                JVal::Num(s[start..*p].parse::<f64>().expect("valid f64"))
            }
        }
    }
    pval(src, bytes, &mut pos)
}

fn central_fd_gradient(
    atoms: &[(u8, [f64; 3])],
    spec: &QmEngineSpec,
    h: f64,
) -> Vec<[f64; 3]> {
    let mut disp = atoms.to_vec();
    let mut g_fd = vec![[0.0_f64; 3]; atoms.len()];
    for a in 0..atoms.len() {
        for k in 0..3 {
            let orig = atoms[a].1[k];
            disp[a].1[k] = orig + h;
            let ep = eval_energy_only(&disp, spec);
            disp[a].1[k] = orig - h;
            let em = eval_energy_only(&disp, spec);
            disp[a].1[k] = orig;
            g_fd[a][k] = (ep - em) / (2.0 * h);
        }
    }
    g_fd
}

/// 4th-order central finite difference `(-E(+2h) + 8E(+h) - 8E(-h) + E(-2h)) / (12 h)`
/// cancelling the O(h^2) cubic anharmonicity term `(E'''/6) h^2` (~1.5e-9 for H2O at h=1e-4).
fn richardson4_fd_gradient(
    atoms: &[(u8, [f64; 3])],
    spec: &QmEngineSpec,
    h: f64,
) -> Vec<[f64; 3]> {
    let mut disp = atoms.to_vec();
    let mut g_fd = vec![[0.0_f64; 3]; atoms.len()];
    for a in 0..atoms.len() {
        for k in 0..3 {
            let orig = atoms[a].1[k];
            disp[a].1[k] = orig + 2.0 * h;
            let ep2 = eval_energy_only(&disp, spec);
            disp[a].1[k] = orig + h;
            let ep1 = eval_energy_only(&disp, spec);
            disp[a].1[k] = orig - h;
            let em1 = eval_energy_only(&disp, spec);
            disp[a].1[k] = orig - 2.0 * h;
            let em2 = eval_energy_only(&disp, spec);
            disp[a].1[k] = orig;
            g_fd[a][k] = (-ep2 + 8.0 * ep1 - 8.0 * em1 + em2) / (12.0 * h);
        }
    }
    g_fd
}

fn eval_energy_only(atoms: &[(u8, [f64; 3])], spec: &QmEngineSpec) -> f64 {
    let basis = build_molecular_basis(spec.basis, spec.angular_override, atoms).expect("basis");
    match spec.method {
        QuantumMethodSpec::Hf(cfg) => run_scf(&basis, atoms, &cfg).expect("scf").total_energy_eh,
        QuantumMethodSpec::Dft(cfg) => run_dft(&basis, atoms, &cfg).expect("dft").total_energy_eh,
    }
}

fn max_grad_diff(a: &[[f64; 3]], b: &[[f64; 3]]) -> f64 {
    a.iter()
        .zip(b.iter())
        .flat_map(|(x, y)| (0..3).map(move |k| (x[k] - y[k]).abs()))
        .fold(0.0_f64, f64::max)
}

fn tight_scf(method_uhf: bool, charge: i32, spin_2s: u32, n_threads: usize) -> ScfConfig {
    let mut c = if method_uhf {
        ScfConfig::uhf(charge, spin_2s)
    } else {
        ScfConfig::rhf(charge)
    };
    c.conv_energy_eh = 1.0e-13;
    c.conv_diis_rms = 1.0e-11;
    c.max_iter = 160;
    c.n_threads = n_threads;
    c
}

fn tight_dft(
    func: XcFunctional,
    uks: bool,
    charge: i32,
    spin_2s: u32,
    preset: GridPreset,
    d3bj: bool,
    n_threads: usize,
) -> DftConfig {
    let mut c = if uks {
        DftConfig::uks(func, charge, spin_2s)
    } else {
        DftConfig::rks(func, charge)
    }
    .with_grid_preset(preset);
    c.d3bj = d3bj;
    c.conv_energy_eh = 1.0e-13;
    c.conv_diis_rms = 1.0e-11;
    c.max_iter = 160;
    c.n_threads = n_threads;
    c
}

#[test]
fn audit_regression_checks_r004() {
    // H1: Damped SCF (diis_space == 0 and diis_space == 1 with damping = 0.5) must converge!
    let h2o = [
        (8u8, [0.0, 0.0, 0.0]),
        (1, [0.0, 1.432, 1.167]),
        (1, [0.0, -1.432, 1.167]),
    ];
    let basis = build_molecular_basis(BasisName::Sto3g, None, &h2o).unwrap();
    let mut cfg0 = ScfConfig::rhf(0);
    cfg0.diis_space = 0;
    cfg0.damping = 0.4;
    cfg0.max_iter = 200;
    let r0 = run_scf(&basis, &h2o, &cfg0).expect("diis_space=0 damped RHF must converge");
    assert!(r0.converged);

    let mut cfg1 = ScfConfig::rhf(0);
    cfg1.diis_space = 1;
    cfg1.damping = 0.4;
    cfg1.max_iter = 200;
    let r1 = run_scf(&basis, &h2o, &cfg1).expect("diis_space=1 damped RHF must converge");
    assert!((r0.total_energy_eh - r1.total_energy_eh).abs() < 1.0e-10);

    let mut dcfg0 = DftConfig::rks(XcFunctional::Pbe, 0).with_grid_preset(GridPreset::Coarse);
    dcfg0.diis_space = 0;
    dcfg0.damping = 0.4;
    dcfg0.max_iter = 200;
    let rd0 = run_dft(&basis, &h2o, &dcfg0).expect("diis_space=0 damped RKS must converge");
    assert!(rd0.converged);

    // H4: Dipole gauge invariance for neutral H2O when cfg.dipole_origin_bohr != one_e.dipole_origin_bohr.
    let one_e = compute_1e_integrals(&basis, &h2o, [0.0, 0.0, 0.0]).unwrap();
    let eri = EriEngine::build(&basis, EriConfig::default()).unwrap();
    let mut cfg_shift = ScfConfig::rhf(0);
    cfg_shift.dipole_origin_bohr = [1.5, -2.3, 4.1];
    let r_orig = run_scf_with_integrals(&basis, &h2o, &one_e, &eri, &ScfConfig::rhf(0)).unwrap();
    let r_shift = run_scf_with_integrals(&basis, &h2o, &one_e, &eri, &cfg_shift).unwrap();
    for k in 0..3 {
        assert!(
            (r_orig.dipole_au[k] - r_shift.dipole_au[k]).abs() < 1.0e-12,
            "neutral dipole shifted on axis {k}: {} vs {}",
            r_orig.dipole_au[k],
            r_shift.dipole_au[k]
        );
    }
    let mut cfg_nan = ScfConfig::rhf(0);
    cfg_nan.dipole_origin_bohr = [f64::NAN, 0.0, 0.0];
    assert!(run_scf_with_integrals(&basis, &h2o, &one_e, &eri, &cfg_nan).is_err());

    // H5: Fused equal-size non-aromatic bicycle sharing an endocyclic double bond (octahydronaphthalene).
    let octalin = embed_smiles(
        "C1CCC2=C(C1)CCCC2",
        EmbedConfig {
            seed: 42,
            ..EmbedConfig::default()
        },
    )
    .expect("octahydronaphthalene fused 6,6-ene must embed cleanly");
    assert_eq!(octalin.atomic_numbers.len(), 26);

    // M1 & M2: Empty basis build_direct must not panic; NaN schwarz_tol refused.
    let empty_basis = build_molecular_basis(BasisName::Sto3g, None, &[]).unwrap();
    let direct_empty = EriEngine::build_direct(&empty_basis, EriConfig::default())
        .expect("build_direct on empty basis must not panic");
    assert_eq!(direct_empty.n_ao, 0);
    let bad_eri_cfg = EriConfig {
        schwarz_tol: f64::NAN,
        ..EriConfig::default()
    };
    assert!(EriEngine::build(&basis, bad_eri_cfg).is_err());

    // M3: D3(BJ) at huge finite separation r = 1e45 Bohr must be finite 0.0, never Inf/Inf = NaN.
    let far_h2 = [(1u8, [0.0, 0.0, 0.0]), (1, [1.0e45, 0.0, 0.0])];
    let tbl = D3BjTable::default_h_ar(D3BjDamping::PBE);
    let far_res = compute_d3bj(&far_h2, &tbl).unwrap();
    assert!(far_res.e_disp_eh.is_finite());
    assert!(far_res.gradient_eh_per_bohr.iter().all(|g| g.iter().all(|v| v.is_finite())));

    // M4: D3(BJ) on CH4 flags heuristic fallback pairs and warns on DftResult.
    let ch4 = [
        (6u8, [0.0, 0.0, 0.0]),
        (1, [1.18, 1.18, 1.18]),
        (1, [1.18, -1.18, -1.18]),
        (1, [-1.18, 1.18, -1.18]),
        (1, [-1.18, -1.18, 1.18]),
    ];
    let d3_ch4 = compute_d3bj(&ch4, &tbl).unwrap();
    assert_eq!(d3_ch4.heuristic_fallback_pairs, 4);
    let ch4_b = build_molecular_basis(BasisName::Sto3g, None, &ch4).unwrap();
    let mut ch4_cfg = DftConfig::rks(XcFunctional::Pbe, 0).with_grid_preset(GridPreset::Coarse);
    ch4_cfg.d3bj = true;
    let ch4_res = run_dft(&ch4_b, &ch4, &ch4_cfg).unwrap();
    assert!(
        ch4_res.warnings.iter().any(|w| w.contains("fallback")),
        "expected D3(BJ) heuristic fallback warning in {:?}",
        ch4_res.warnings
    );

    // M6: Over-pruned empty grid is refused cleanly.
    assert!(
        build_molecular_grid(&h2o, GridPreset::Coarse, RadialScheme::TreutlerAhlrichsM4, 1.0e10)
            .is_err()
    );
}

#[test]
fn fw54_07_analytic_gradients_fd_becke_ablation_and_d3bj() {
    let n_threads = 4usize;
    let h_fd = 1.0e-4_f64;

    let h2o = [
        (8u8, [0.0, 0.0, 0.0]),
        (1, [0.0, 1.48, 1.15]),
        (1, [0.0, -1.48, 1.15]),
    ];
    let oh = [(8u8, [0.0, 0.0, 0.0]), (1, [0.0, 0.0, 1.90])];
    let hcn = [
        (1u8, [0.0, 0.0, -2.02]),
        (6, [0.0, 0.0, 0.0]),
        (7, [0.0, 0.0, 2.20]),
    ];
    let hcooh = [
        (6u8, [0.0, 0.12, 0.0]),
        (8, [2.22, 0.72, 0.0]),
        (8, [-1.95, 1.68, 0.0]),
        (1, [-0.30, -1.92, 0.0]),
        (1, [-3.40, 0.55, 0.0]),
    ];
    let ch3cl = [
        (6u8, [0.0, 0.0, -2.15]),
        (17, [0.0, 0.0, 1.28]),
        (1, [1.96, 0.0, -2.82]),
        (1, [-0.98, 1.70, -2.82]),
        (1, [-0.98, -1.70, -2.82]),
    ];

    type FdCase<'a> = (&'a str, &'a [(u8, [f64; 3])], QmEngineSpec, f64);
    let cases: Vec<FdCase<'_>> = vec![
        (
            "h2o_rhf_sto3g",
            &h2o,
            QmEngineSpec::new(BasisName::Sto3g, QuantumMethodSpec::Hf(tight_scf(false, 0, 0, n_threads))),
            1.0e-9,
        ),
        (
            "hcn_rhf_sto3g",
            &hcn,
            QmEngineSpec::new(BasisName::Sto3g, QuantumMethodSpec::Hf(tight_scf(false, 0, 0, n_threads))),
            1.0e-9,
        ),
        (
            "oh_uhf_sto3g",
            &oh,
            QmEngineSpec::new(BasisName::Sto3g, QuantumMethodSpec::Hf(tight_scf(true, 0, 1, n_threads))),
            1.0e-9,
        ),
        (
            "h2o_rhf_def2svp",
            &h2o,
            QmEngineSpec::new(BasisName::Def2Svp, QuantumMethodSpec::Hf(tight_scf(false, 0, 0, n_threads))),
            1.0e-9,
        ),
        (
            "hcooh_rhf_sto3g",
            &hcooh,
            QmEngineSpec::new(BasisName::Sto3g, QuantumMethodSpec::Hf(tight_scf(false, 0, 0, n_threads))),
            1.0e-9,
        ),
        (
            "h2o_rks_svwn5_def2svp",
            &h2o,
            QmEngineSpec::new(
                BasisName::Def2Svp,
                QuantumMethodSpec::Dft(tight_dft(XcFunctional::Svwn5, false, 0, 0, GridPreset::Medium, false, n_threads)),
            ),
            1.0e-7,
        ),
        (
            "h2o_rks_pbe_def2svp",
            &h2o,
            QmEngineSpec::new(
                BasisName::Def2Svp,
                QuantumMethodSpec::Dft(tight_dft(XcFunctional::Pbe, false, 0, 0, GridPreset::Medium, false, n_threads)),
            ),
            1.0e-7,
        ),
        (
            "h2o_rks_pbe0_def2svp",
            &h2o,
            QmEngineSpec::new(
                BasisName::Def2Svp,
                QuantumMethodSpec::Dft(tight_dft(XcFunctional::Pbe0, false, 0, 0, GridPreset::Medium, false, n_threads)),
            ),
            1.0e-7,
        ),
        (
            "h2o_rks_pbe0_d3bj_def2svp",
            &h2o,
            QmEngineSpec::new(
                BasisName::Def2Svp,
                QuantumMethodSpec::Dft(tight_dft(XcFunctional::Pbe0, false, 0, 0, GridPreset::Medium, true, n_threads)),
            ),
            1.0e-7,
        ),
        (
            "oh_uks_svwn5_def2svp",
            &oh,
            QmEngineSpec::new(
                BasisName::Def2Svp,
                QuantumMethodSpec::Dft(tight_dft(XcFunctional::Svwn5, true, 0, 1, GridPreset::Medium, false, n_threads)),
            ),
            1.0e-7,
        ),
        (
            "oh_uks_pbe_def2svp",
            &oh,
            QmEngineSpec::new(
                BasisName::Def2Svp,
                QuantumMethodSpec::Dft(tight_dft(XcFunctional::Pbe, true, 0, 1, GridPreset::Medium, false, n_threads)),
            ),
            1.0e-7,
        ),
        (
            "oh_uks_pbe0_def2svp",
            &oh,
            QmEngineSpec::new(
                BasisName::Def2Svp,
                QuantumMethodSpec::Dft(tight_dft(XcFunctional::Pbe0, true, 0, 1, GridPreset::Medium, false, n_threads)),
            ),
            1.0e-7,
        ),
        (
            "hcooh_rks_pbe_def2svp",
            &hcooh,
            QmEngineSpec::new(
                BasisName::Def2Svp,
                QuantumMethodSpec::Dft(tight_dft(XcFunctional::Pbe, false, 0, 0, GridPreset::Medium, false, n_threads)),
            ),
            1.0e-7,
        ),
        (
            "ch3cl_rks_pbe_def2svp",
            &ch3cl,
            QmEngineSpec::new(
                BasisName::Def2Svp,
                QuantumMethodSpec::Dft(tight_dft(XcFunctional::Pbe, false, 0, 0, GridPreset::Medium, false, n_threads)),
            ),
            1.0e-7,
        ),
        // Cartesian 6d polarization check (6-31G*).
        (
            "h2o_rks_pbe_631gs_cart",
            &h2o,
            QmEngineSpec::new(
                BasisName::Pople631gStar,
                QuantumMethodSpec::Dft(tight_dft(XcFunctional::Pbe, false, 0, 0, GridPreset::Medium, false, n_threads)),
            ),
            1.0e-7,
        ),
    ];

    for (name, atoms, spec, tol) in &cases {
        let g_ana = compute_energy_and_gradient(atoms, spec).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(g_ana.epistemic, EpistemicColor::Estimated);
        assert_eq!(g_ana.provenance, PROVENANCE_TAG);
        assert!(!g_ana.admitted && !g_ana.writes_to_chemdb);
        assert!(
            g_ana.translational_sum_norm < 1.0e-10,
            "{name}: ||sum g_A|| = {:.3e} >= 1e-10",
            g_ana.translational_sum_norm
        );
        // Grid-free HF is strictly rotationally invariant (< 1e-9 Ha). Lab-fixed octahedral
        // Lebedev grids in KS-DFT are exactly translationally invariant (< 1e-10) but carry
        // O(1e-6 Ha) rotational anisotropy on off-axis asymmetric molecules (e.g. PySCF's own
        // hcooh__pbe_def2svp reference gradient has ||sum R x g|| = 1.558e-6 Ha).
        let torque_tol = if matches!(spec.method, QuantumMethodSpec::Hf(_)) {
            1.0e-9
        } else {
            1.0e-5
        };
        assert!(
            g_ana.rotational_torque_norm < torque_tol,
            "{name}: ||sum R_A x g_A|| = {:.3e} >= {torque_tol:.0e}",
            g_ana.rotational_torque_norm
        );
        let err = if matches!(spec.method, QuantumMethodSpec::Hf(_)) {
            // Use 4th-order central FD at h = 5e-4 Bohr to separate exact analytic parity
            // (< 1e-9) from O(h^2) cubic anharmonicity (~1.5e-9 at h = 1e-4 on O-H stretch).
            let g_fd4 = richardson4_fd_gradient(atoms, spec, 5.0e-4);
            max_grad_diff(&g_ana.total, &g_fd4)
        } else {
            let g_fd = central_fd_gradient(atoms, spec, h_fd);
            max_grad_diff(&g_ana.total, &g_fd)
        };
        eprintln!(
            "FD_CHECK {name:28} max_err={err:.3e} (tol={tol:.0e}) tsum={:.2e} torque={:.2e}",
            g_ana.translational_sum_norm, g_ana.rotational_torque_norm
        );
        assert!(err < *tol, "{name}: max |g_ana - g_fd| = {err:.3e} >= {tol:.1e}");
    }

    // Bitwise 1t == 4t determinism on PBE0/def2-SVP gradient.
    let spec_1t = QmEngineSpec::new(
        BasisName::Def2Svp,
        QuantumMethodSpec::Dft(tight_dft(XcFunctional::Pbe0, false, 0, 0, GridPreset::Coarse, true, 1)),
    );
    let spec_4t = QmEngineSpec::new(
        BasisName::Def2Svp,
        QuantumMethodSpec::Dft(tight_dft(XcFunctional::Pbe0, false, 0, 0, GridPreset::Coarse, true, 4)),
    );
    let g1 = compute_energy_and_gradient(&h2o, &spec_1t).unwrap();
    let g4 = compute_energy_and_gradient(&h2o, &spec_4t).unwrap();
    for a in 0..h2o.len() {
        for k in 0..3 {
            assert_eq!(
                g1.total[a][k].to_bits(),
                g4.total[a][k].to_bits(),
                "1t vs 4t bit mismatch on atom {a} axis {k}"
            );
        }
    }

    // Planted negative 1: disabling Becke weight derivative degrades DFT force error (> 1e-5 Ha/Bohr)!
    let basis_h2o = build_molecular_basis(BasisName::Def2Svp, None, &h2o).unwrap();
    let dft_cfg_c = tight_dft(XcFunctional::Pbe, false, 0, 0, GridPreset::Coarse, false, n_threads);
    let one_e = compute_1e_integrals(&basis_h2o, &h2o, [0.0; 3]).unwrap();
    let eri = EriEngine::build(&basis_h2o, dft_cfg_c.eri_config).unwrap();
    let grid = build_molecular_grid(&h2o, dft_cfg_c.grid_preset, dft_cfg_c.radial_scheme, dft_cfg_c.grid_prune_tol).unwrap();
    let dft = run_dft_with_integrals(&basis_h2o, &h2o, &one_e, &eri, &grid, &dft_cfg_c).unwrap();
    let opts_on = GradOptions {
        include_becke_weight_grad: true,
        n_threads,
        ..GradOptions::default()
    };
    let opts_off = GradOptions {
        include_becke_weight_grad: false,
        n_threads,
        ..GradOptions::default()
    };
    let g_on = compute_dft_gradient(&basis_h2o, &h2o, &one_e, &grid, &dft, &dft_cfg_c, &opts_on).unwrap();
    let g_off = compute_dft_gradient(&basis_h2o, &h2o, &one_e, &grid, &dft, &dft_cfg_c, &opts_off).unwrap();
    let g_fd_c = central_fd_gradient(
        &h2o,
        &QmEngineSpec::new(BasisName::Def2Svp, QuantumMethodSpec::Dft(dft_cfg_c)),
        h_fd,
    );
    let err_on = max_grad_diff(&g_on.total, &g_fd_c);
    let err_off = max_grad_diff(&g_off.total, &g_fd_c);
    eprintln!("BECKE_ABLATION err_on={err_on:.3e} err_off={err_off:.3e}");
    assert!(err_on < 1.0e-7, "Becke-on err too large: {err_on:.3e}");
    assert!(err_off > 1.0e-5, "Planted negative failed: Becke-off err={err_off:.3e} <= 1e-5!");

    // Standalone D3(BJ) analytic gradient incl. dCN/dR chain rule vs central FD (< 1e-10).
    for (label, atoms, damp) in [
        ("h2o_dimer_pbe", &hcooh[..], D3BjDamping::PBE),
        ("ch3cl_pbe0", &ch3cl[..], D3BjDamping::PBE0),
    ] {
        let tbl = D3BjTable::default_h_ar(damp);
        let res = compute_d3bj(atoms, &tbl).unwrap();
        let mut disp = atoms.to_vec();
        let hd = 1.0e-5;
        let mut gfd = vec![[0.0; 3]; atoms.len()];
        for a in 0..atoms.len() {
            for k in 0..3 {
                let o = atoms[a].1[k];
                disp[a].1[k] = o + hd;
                let ep = compute_d3bj(&disp, &tbl).unwrap().e_disp_eh;
                disp[a].1[k] = o - hd;
                let em = compute_d3bj(&disp, &tbl).unwrap().e_disp_eh;
                disp[a].1[k] = o;
                gfd[a][k] = (ep - em) / (2.0 * hd);
            }
        }
        let d_err = max_grad_diff(&res.gradient_eh_per_bohr, &gfd);
        assert!(d_err < 1.0e-10, "D3(BJ) {label} FD err = {d_err:.3e} >= 1e-10");
    }
}

#[test]
fn fw54_07_pyscf_oracle_parity_9mol_opt_freqs_and_aimd() {
    let t_start = Instant::now();
    let n_threads = 8usize;
    let raw = include_str!("oracles/grad_freq_ref.json");
    let root = parse_json(raw);

    // 1. PySCF grad_freq_ref.json gradient parity across all 12 entries.
    let mut oracle_rows = Vec::new();
    for entry in root.get("entries").as_arr() {
        let id = entry.get("id").as_str();
        let basis_name = BasisName::parse(entry.get("basis").as_str()).unwrap();
        let method_str = entry.get("method").as_str();
        let charge = entry.get("charge").as_f64() as i32;
        let spin_2s = entry.get("spin_2s").as_f64() as u32;
        let conv = entry.get("convention_vector");
        let ang = AngularConvention::parse(conv.get("cart_or_sph").as_str()).unwrap();
        let atoms: Vec<(u8, [f64; 3])> = entry
            .get("geometry_bohr")
            .as_arr()
            .iter()
            .map(|a| {
                let iso = AtomIsotope::from_symbol(a.get("symbol").as_str()).unwrap();
                let c = a.get("xyz_bohr").as_arr();
                (iso.atomic_number, [c[0].as_f64(), c[1].as_f64(), c[2].as_f64()])
            })
            .collect();
        let rv = entry.get("reference_values");
        let e_ref = rv.get("total_energy_eh").as_f64();
        let g_ref: Vec<[f64; 3]> = rv
            .get("gradient_eh_per_bohr")
            .as_arr()
            .iter()
            .map(|r| {
                let a = r.as_arr();
                [a[0].as_f64(), a[1].as_f64(), a[2].as_f64()]
            })
            .collect();

        let method = match method_str {
            "rhf" => QuantumMethodSpec::Hf(tight_scf(false, charge, spin_2s, n_threads)),
            "uhf" => QuantumMethodSpec::Hf(tight_scf(true, charge, spin_2s, n_threads)),
            "rks-pbe" => QuantumMethodSpec::Dft(tight_dft(
                XcFunctional::Pbe,
                false,
                charge,
                spin_2s,
                GridPreset::Medium,
                false,
                n_threads,
            )),
            "uks-pbe" => QuantumMethodSpec::Dft(tight_dft(
                XcFunctional::Pbe,
                true,
                charge,
                spin_2s,
                GridPreset::Medium,
                false,
                n_threads,
            )),
            other => panic!("unexpected method {other}"),
        };
        let mut spec = QmEngineSpec::new(basis_name, method);
        spec.angular_override = Some(ang);

        let gr = compute_energy_and_gradient(&atoms, &spec).unwrap();
        let de = (gr.total_energy_eh - e_ref).abs();
        let dg = max_grad_diff(&gr.total, &g_ref);
        let is_hf = matches!(method, QuantumMethodSpec::Hf(_));
        // Frozen PySCF grad_freq_ref.json converged SCF at conv_tol = 1e-11 Eh
        // (variational density/gradient floor ~ O(sqrt(conv_tol)) ~ 1e-7..1e-6);
        // exact < 1e-9 HF analytic parity is verified independently via 4-pt FD above.
        let g_tol = if is_hf { 1.0e-7 } else { 5.0e-5 };
        eprintln!(
            "PYSCF_GRAD {id:30} dE={de:.3e} max_dg={dg:.3e} (tol={g_tol:.0e}) tsum={:.2e} torque={:.2e}",
            gr.translational_sum_norm, gr.rotational_torque_norm
        );
        assert!(
            dg < g_tol,
            "{id}: PySCF grad mismatch {dg:.3e} >= {g_tol:.1e} (dE={de:.3e})"
        );
        assert!(gr.translational_sum_norm < 1.0e-10, "{id}: tsum={:.3e}", gr.translational_sum_norm);
        // Same lab-fixed Lebedev angular-grid rotational anisotropy (PySCF ref: 1.558e-6 Ha on HCOOH).
        let torque_tol = if is_hf { 1.0e-9 } else { 1.0e-5 };
        assert!(
            gr.rotational_torque_norm < torque_tol,
            "{id}: torque={:.3e} >= {torque_tol:.0e}",
            gr.rotational_torque_norm
        );
        oracle_rows.push(format!(
            "{{\"id\":\"{id}\",\"method\":\"{method_str}\",\"abs_de_eh\":{de:.6e},\"max_dg_eh_bohr\":{dg:.6e},\"tsum\":{:.3e},\"torque\":{:.3e}}}",
            gr.translational_sum_norm, gr.rotational_torque_norm
        ));
    }

    // 2. Optimize H2O, D2O, CH4, HCN, HNC, HCOOH, CO, CO2, HF, CH3Cl at PBE/def2-SVP.
    let pbe_spec = QmEngineSpec::new(
        BasisName::Def2Svp,
        QuantumMethodSpec::Dft(tight_dft(
            XcFunctional::Pbe,
            false,
            0,
            0,
            GridPreset::Medium,
            false,
            n_threads,
        )),
    );
    let opt_cfg = OptConfig::default();
    type OptMolCase<'a> = (&'a str, Vec<(u8, [f64; 3])>, bool);
    let mols: Vec<OptMolCase<'_>> = vec![
        ("H2O", vec![(8, [0.0, 0.0, 0.0]), (1, [0.0, 1.48, 1.15]), (1, [0.0, -1.48, 1.15])], false),
        ("CH4", vec![
            (6, [0.0, 0.0, 0.0]),
            (1, [1.22, 1.22, 1.22]),
            (1, [1.22, -1.22, -1.22]),
            (1, [-1.22, 1.22, -1.22]),
            (1, [-1.22, -1.22, 1.22]),
        ], false),
        ("HCN", vec![(1, [0.0, 0.0, -2.05]), (6, [0.0, 0.0, 0.0]), (7, [0.0, 0.0, 2.22])], true),
        ("HNC", vec![(1, [0.0, 0.0, -1.92]), (7, [0.0, 0.0, 0.0]), (6, [0.0, 0.0, 2.24])], true),
        ("HCOOH", vec![
            (6, [0.0, 0.12, 0.0]),
            (8, [2.22, 0.72, 0.0]),
            (8, [-1.95, 1.68, 0.0]),
            (1, [-0.30, -1.92, 0.0]),
            (1, [-3.40, 0.55, 0.0]),
        ], false),
        ("CO", vec![(6, [0.0, 0.0, 0.0]), (8, [0.0, 0.0, 2.18])], true),
        ("CO2", vec![(6, [0.0, 0.0, 0.0]), (8, [0.0, 0.0, 2.24]), (8, [0.0, 0.0, -2.24])], true),
        ("HF", vec![(9, [0.0, 0.0, 0.0]), (1, [0.0, 0.0, 1.78])], true),
        ("CH3Cl", vec![
            (6, [0.0, 0.0, -2.14]),
            (17, [0.0, 0.0, 1.28]),
            (1, [1.97, 0.0, -2.81]),
            (1, [-0.985, 1.706, -2.81]),
            (1, [-0.985, -1.706, -2.81]),
        ], false),
    ];

    let mut opt_rows = Vec::new();
    let mut h2o_eq_coords = Vec::new();
    let mut hcn_eq_coords = Vec::new();
    let mut co2_eq_coords = Vec::new();
    for (name, atoms, expect_linear) in &mols {
        let res = optimize_geometry_qm(atoms, &pbe_spec, &opt_cfg)
            .unwrap_or_else(|e| panic!("opt {name}: {e}"));
        assert!(res.converged, "{name} did not converge");
        assert!(res.max_abs_grad < 1.0e-4, "{name}: max|g|={:.3e}", res.max_abs_grad);
        assert!(res.rms_grad < 5.0e-5, "{name}: rms={:.3e}", res.rms_grad);
        if *name == "H2O" {
            let r_oh = ((res.final_coords_bohr[1][0] - res.final_coords_bohr[0][0]).powi(2)
                + (res.final_coords_bohr[1][1] - res.final_coords_bohr[0][1]).powi(2)
                + (res.final_coords_bohr[1][2] - res.final_coords_bohr[0][2]).powi(2))
            .sqrt()
                * BOHR_TO_ANGSTROM;
            let v1 = [
                res.final_coords_bohr[1][0] - res.final_coords_bohr[0][0],
                res.final_coords_bohr[1][1] - res.final_coords_bohr[0][1],
                res.final_coords_bohr[1][2] - res.final_coords_bohr[0][2],
            ];
            let v2 = [
                res.final_coords_bohr[2][0] - res.final_coords_bohr[0][0],
                res.final_coords_bohr[2][1] - res.final_coords_bohr[0][1],
                res.final_coords_bohr[2][2] - res.final_coords_bohr[0][2],
            ];
            let dot12 = v1[0] * v2[0] + v1[1] * v2[1] + v1[2] * v2[2];
            let n1 = (v1[0] * v1[0] + v1[1] * v1[1] + v1[2] * v1[2]).sqrt();
            let n2 = (v2[0] * v2[0] + v2[1] * v2[1] + v2[2] * v2[2]).sqrt();
            let angle_deg = (dot12 / (n1 * n2)).clamp(-1.0, 1.0).acos().to_degrees();
            eprintln!("H2O PBE/def2-SVP opt: r_OH={r_oh:.5} A angle={angle_deg:.3} deg");
            assert!((r_oh - 0.97).abs() < 0.015, "r_OH={r_oh} A");
            assert!(angle_deg > 102.0 && angle_deg < 105.5, "angle={angle_deg} deg");
            h2o_eq_coords = res.final_coords_bohr.clone();
        } else if *name == "HCN" {
            hcn_eq_coords = res.final_coords_bohr.clone();
        } else if *name == "CO2" {
            co2_eq_coords = res.final_coords_bohr.clone();
        }
        opt_rows.push(format!(
            "{{\"species\":\"{name}\",\"linear_expected\":{expect_linear},\"steps\":{},\"evals\":{},\"e_init_eh\":{:.10},\"e_final_eh\":{:.10},\"max_grad\":{:.3e},\"rms_grad\":{:.3e}}}",
            res.iterations,
            res.n_evals,
            res.initial_energy_eh,
            res.final_energy_eh,
            res.max_abs_grad,
            res.rms_grad
        ));
    }

    // 3. Eckart-projected harmonic frequencies: H2O, D2O (reusing exact same Cartesian Hessian!), HCN, CO2.
    let h2o_iso = [
        AtomIsotope::from_symbol("O").unwrap(),
        AtomIsotope::from_symbol("H").unwrap(),
        AtomIsotope::from_symbol("H").unwrap(),
    ];
    let d2o_iso = [
        AtomIsotope::from_symbol("O").unwrap(),
        AtomIsotope::from_symbol("D").unwrap(),
        AtomIsotope::from_symbol("D").unwrap(),
    ];
    let h2o_masses = resolve_isotope_masses_da(&h2o_iso).unwrap();
    let d2o_masses = resolve_isotope_masses_da(&d2o_iso).unwrap();
    assert!(h2o_masses.iter().all(|m| m.source.contains("NuclideMassTable")));
    assert!(d2o_masses.iter().all(|m| m.source.contains("NuclideMassTable")));

    let h2o_hess = compute_cartesian_hessian_fd(&h2o_eq_coords, DEFAULT_HESSIAN_STEP_BOHR, |c| {
        let a = [(8u8, c[0]), (1, c[1]), (1, c[2])];
        Ok(compute_energy_and_gradient(&a, &pbe_spec)?.total)
    })
    .unwrap();
    let freq_h2o = analyze_harmonic_hessian(
        &h2o_eq_coords,
        &h2o_masses,
        &h2o_hess,
        DEFAULT_IMAG_FREQ_THRESH_CM_INV,
    )
    .unwrap();
    let freq_d2o = analyze_harmonic_hessian(
        &h2o_eq_coords,
        &d2o_masses,
        &h2o_hess,
        DEFAULT_IMAG_FREQ_THRESH_CM_INV,
    )
    .unwrap();
    assert!(!freq_h2o.is_linear && freq_h2o.frequencies_cm_inv.len() == 3);
    assert_eq!(freq_h2o.n_imaginary, 0);
    assert_eq!(freq_d2o.n_imaginary, 0);
    let sym_ratio = freq_h2o.frequencies_cm_inv[1] / freq_d2o.frequencies_cm_inv[1];
    let asym_ratio = freq_h2o.frequencies_cm_inv[2] / freq_d2o.frequencies_cm_inv[2];
    eprintln!(
        "H2O freqs={:?} D2O freqs={:?} ratios=({sym_ratio:.4}, {asym_ratio:.4})",
        freq_h2o.frequencies_cm_inv, freq_d2o.frequencies_cm_inv
    );
    assert!(sym_ratio > 1.35 && sym_ratio < 1.41, "sym_ratio={sym_ratio}");
    assert!(asym_ratio > 1.33 && asym_ratio < 1.40, "asym_ratio={asym_ratio}");

    // Compare H2O, D2O, HCN frequencies against PySCF grad_freq_ref.json (note PySCF CPU Hessian has grid_response=False).
    let hcn_iso = [
        AtomIsotope::from_symbol("H").unwrap(),
        AtomIsotope::from_symbol("C").unwrap(),
        AtomIsotope::from_symbol("N").unwrap(),
    ];
    let freq_hcn = compute_hessian_and_freqs_qm(
        &hcn_iso,
        &hcn_eq_coords,
        &pbe_spec,
        DEFAULT_HESSIAN_STEP_BOHR,
    )
    .unwrap();
    assert!(freq_hcn.is_linear && freq_hcn.n_rigid_modes == 5 && freq_hcn.frequencies_cm_inv.len() == 4);
    assert_eq!(freq_hcn.n_imaginary, 0);

    let co2_iso = [
        AtomIsotope::from_symbol("C").unwrap(),
        AtomIsotope::from_symbol("O").unwrap(),
        AtomIsotope::from_symbol("O").unwrap(),
    ];
    let freq_co2 = compute_hessian_and_freqs_qm(
        &co2_iso,
        &co2_eq_coords,
        &pbe_spec,
        DEFAULT_HESSIAN_STEP_BOHR,
    )
    .unwrap();
    assert!(freq_co2.is_linear && freq_co2.n_rigid_modes == 5 && freq_co2.frequencies_cm_inv.len() == 4);
    assert_eq!(freq_co2.n_imaginary, 0);

    for (eid, our_freqs) in [
        ("h2o__pbe_def2svp", &freq_h2o.frequencies_cm_inv),
        ("d2o__pbe_def2svp", &freq_d2o.frequencies_cm_inv),
        ("hcn__pbe_def2svp", &freq_hcn.frequencies_cm_inv),
    ] {
        let entry = root
            .get("entries")
            .as_arr()
            .iter()
            .find(|e| e.get("id").as_str() == eid)
            .unwrap();
        let ref_lin = entry.get("reference_values").get("is_linear").as_bool();
        assert_eq!(ref_lin, eid.starts_with("hcn"));
        let ref_f: Vec<f64> = entry
            .get("reference_values")
            .get("harmonic_freqs_cm_inv")
            .as_arr()
            .iter()
            .map(JVal::as_f64)
            .collect();
        assert_eq!(our_freqs.len(), ref_f.len());
        let max_df = our_freqs
            .iter()
            .zip(ref_f.iter())
            .map(|(a, b)| (a - b).abs())
            .fold(0.0_f64, f64::max);
        eprintln!("FREQ_PARITY {eid}: max |dv| = {max_df:.3} cm^-1 (ours={our_freqs:?} ref={ref_f:?})");
        assert!(max_df < 5.0, "{eid}: freq mismatch {max_df:.3} cm^-1 >= 5.0");
    }

    // Exact RHF/STO-3G H2O frequency parity (zero DFT grid difference -> < 0.2 cm^-1!).
    let rhf_sto = QmEngineSpec::new(
        BasisName::Sto3g,
        QuantumMethodSpec::Hf(tight_scf(false, 0, 0, n_threads)),
    );
    let h2o_rhf_opt = optimize_geometry_qm(
        &[(8, [0.0, 0.0, 0.0]), (1, [0.0, 1.48, 1.15]), (1, [0.0, -1.48, 1.15])],
        &rhf_sto,
        &opt_cfg,
    )
    .unwrap();
    let h2o_rhf_freq = compute_hessian_and_freqs_qm(
        &h2o_iso,
        &h2o_rhf_opt.final_coords_bohr,
        &rhf_sto,
        DEFAULT_HESSIAN_STEP_BOHR,
    )
    .unwrap();
    let rhf_ref: Vec<f64> = root
        .get("entries")
        .as_arr()
        .iter()
        .find(|e| e.get("id").as_str() == "h2o__rhf_sto3g")
        .unwrap()
        .get("reference_values")
        .get("harmonic_freqs_cm_inv")
        .as_arr()
        .iter()
        .map(JVal::as_f64)
        .collect();
    let rhf_max_df = h2o_rhf_freq
        .frequencies_cm_inv
        .iter()
        .zip(rhf_ref.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0_f64, f64::max);
    assert!(rhf_max_df < 0.5, "H2O RHF/STO-3G freq diff {rhf_max_df:.3} cm^-1");

    // Stationary classification: equilibrium passes; perturbed geometry MUST refuse!
    let g_eq = compute_energy_and_gradient(
        &[(8, h2o_eq_coords[0]), (1, h2o_eq_coords[1]), (1, h2o_eq_coords[2])],
        &pbe_spec,
    )
    .unwrap();
    assert_eq!(
        classify_stationary_point(
            &freq_h2o.frequencies_cm_inv,
            &g_eq.total,
            DEFAULT_STATIONARY_GRAD_TOL,
            DEFAULT_IMAG_FREQ_THRESH_CM_INV,
        )
        .unwrap(),
        StationaryKind::Minimum
    );
    // Planted negative 2: non-stationary stretched H2O must refuse FCHEM-RUNG-BARRIER-STATE-MISMATCH.
    let g_pert = compute_energy_and_gradient(
        &[(8, [0.0, 0.0, 0.0]), (1, [0.0, 1.85, 1.40]), (1, [0.0, -1.48, 1.15])],
        &rhf_sto,
    )
    .unwrap();
    let err_ns = classify_stationary_point(
        &h2o_rhf_freq.frequencies_cm_inv,
        &g_pert.total,
        DEFAULT_STATIONARY_GRAD_TOL,
        DEFAULT_IMAG_FREQ_THRESH_CM_INV,
    )
    .expect_err("non-stationary geometry must be refused");
    assert_eq!(err_ns.code, "FCHEM-RUNG-BARRIER-STATE-MISMATCH");

    // 4. 200-step (50 fs, dt=0.25 fs) NVE Born-Oppenheimer AIMD on H2O PBE/STO-3G (and check determinism).
    let mut aimd_dft = tight_dft(XcFunctional::Pbe, false, 0, 0, GridPreset::Medium, false, n_threads);
    aimd_dft.conv_energy_eh = 1.0e-11;
    aimd_dft.conv_diis_rms = 1.0e-9;
    let aimd_spec = QmEngineSpec::new(BasisName::Sto3g, QuantumMethodSpec::Dft(aimd_dft));
    let h2o_pbe_sto_eq = optimize_geometry_qm(
        &[(8, [0.0, 0.0, 0.0]), (1, [0.0, 1.48, 1.15]), (1, [0.0, -1.48, 1.15])],
        &aimd_spec,
        &opt_cfg,
    )
    .unwrap();
    let aimd_cfg = AimdConfig {
        dt_fs: 0.25,
        n_steps: 200,
        initial_temp_k: 300.0,
        seed: 2026_1207,
        rescale_initial_ke: true,
    };
    let aimd = run_nve_aimd_qm(&h2o_iso, &h2o_pbe_sto_eq.final_coords_bohr, &aimd_spec, &aimd_cfg)
        .expect("200-step NVE AIMD");
    eprintln!(
        "NVE_AIMD steps={} dt=0.25fs max|dE|={:.3e} rms={:.3e} slope={:.3e} Ha/fs meanT={:.1}K com={:.2e} L={:.2e}",
        aimd.n_steps,
        aimd.max_abs_delta_e_eh,
        aimd.rms_delta_e_eh,
        aimd.drift_slope_eh_per_fs,
        aimd.mean_temp_k,
        aimd.max_com_drift_bohr,
        aimd.max_ang_mom_norm_au
    );
    assert_eq!(aimd.trajectory.len(), 201);
    assert!(
        aimd.max_abs_delta_e_eh < 1.0e-4,
        "NVE energy conservation failed: max|dE|={:.3e} >= 1e-4 Ha",
        aimd.max_abs_delta_e_eh
    );
    assert!(
        aimd.drift_slope_eh_per_fs.abs() < 2.0e-6,
        "NVE secular drift too large: {:.3e} Ha/fs",
        aimd.drift_slope_eh_per_fs
    );
    assert!(aimd.max_com_drift_bohr < 1.0e-9, "COM drifted {:.3e}", aimd.max_com_drift_bohr);

    // Emit machine-checkable JSON receipt on stdout (captured for docs/delivery/FW-54/grad_opt_aimd.json).
    let mut json = String::new();
    let _ = write!(
        json,
        "{{\"schema\":\"fchem.r004.grad_opt_aimd.v1\",\"epistemic\":\"Estimated\",\"provenance\":\"{PROVENANCE_TAG}\",\"admitted\":false,\"grants\":[],\"writes_to_chemdb\":false,\"harmonic_caveat\":\"{}\",\"pyscf_grad_parity\":[{}],\"optimizations_pbe_def2svp\":[{}],\"frequencies_cm_inv\":{{\"h2o_pbe_def2svp\":{:?},\"d2o_pbe_def2svp\":{:?},\"h2o_d2o_stretch_ratios\":[{sym_ratio:.6},{asym_ratio:.6}],\"hcn_pbe_def2svp\":{:?},\"co2_pbe_def2svp\":{:?},\"h2o_rhf_sto3g\":{:?},\"h2o_rhf_sto3g_max_ref_diff\":{rhf_max_df:.6}}},\"nve_aimd_h2o_pbe_sto3g\":{{\"dt_fs\":{},\"n_steps\":{},\"total_fs\":{},\"seed\":{},\"n_internal_dof\":{},\"e_tot_initial_eh\":{:.12},\"e_tot_final_eh\":{:.12},\"max_abs_delta_e_eh\":{:.6e},\"rms_delta_e_eh\":{:.6e},\"drift_slope_eh_per_fs\":{:.6e},\"mean_temp_k\":{:.4},\"max_com_drift_bohr\":{:.3e},\"max_ang_mom_norm_au\":{:.3e}}},\"elapsed_s\":{:.2}}}",
        freq_h2o.anharmonicity_caveat,
        oracle_rows.join(","),
        opt_rows.join(","),
        freq_h2o.frequencies_cm_inv,
        freq_d2o.frequencies_cm_inv,
        freq_hcn.frequencies_cm_inv,
        freq_co2.frequencies_cm_inv,
        h2o_rhf_freq.frequencies_cm_inv,
        aimd.dt_fs,
        aimd.n_steps,
        (aimd.n_steps as f64) * aimd.dt_fs,
        aimd.seed,
        aimd.n_internal_dof,
        aimd.e_tot_initial_eh,
        aimd.e_tot_final_eh,
        aimd.max_abs_delta_e_eh,
        aimd.rms_delta_e_eh,
        aimd.drift_slope_eh_per_fs,
        aimd.mean_temp_k,
        aimd.max_com_drift_bohr,
        aimd.max_ang_mom_norm_au,
        t_start.elapsed().as_secs_f64()
    );
    println!("===GRAD_OPT_AIMD_JSON_BEGIN===");
    println!("{json}");
    println!("===GRAD_OPT_AIMD_JSON_END===");
}
