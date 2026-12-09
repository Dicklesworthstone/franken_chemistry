#![forbid(unsafe_code)]
//! Integration, PySCF oracle-parity, XC finite-difference derivative, Becke–Lebedev grid,
//! Grimme D3(BJ) dispersion, reaction-enthalpy, and planted-negative verification suite for
//! `FW-54.06` (Kohn–Sham DFT: RKS/UKS SVWN5, PBE, PBE0).
//!
//! Offline PySCF 2.15.0 (`Apache-2.0`) reference fixtures (`tests/oracles/scf_dft_ref.json`,
//! `tests/oracles/grad_freq_ref.json`, `tests/oracles/ts_thermo_ref.json`) are loaded strictly
//! inside this test binary (`G-VV-CGO-01`).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::time::Instant;

use fchem_elements::Element;
use r004_abinitio::basis::{BasisName, build_molecular_basis};
use r004_abinitio::dft::{
    D3BjDamping, D3BjTable, DftConfig, DftMethod, GridPreset, PBE_BETA, PBE_KAPPA, PBE_MU,
    PBE_MU_CONVENTION, RadialScheme, VWN_VARIANT_LABEL, XcFunctional, becke_weight_and_grad,
    build_molecular_grid, build_radial_grid, compute_d3bj, eval_pbe_point, eval_svwn5_point,
    eval_xc_point, integrate_overlap_numeric, run_dft, run_dft_with_integrals,
};
use r004_abinitio::integrals::{EriConfig, EriEngine, compute_1e_integrals};
use r004_abinitio::scf::{ScfConfig, run_scf};
use r004_abinitio::units::HARTREE_TO_KJ_MOL;
use r004_abinitio::{AngularConvention, EpistemicColor};

// Minimal test-only RFC 8259 JSON parser (keeps Cargo.lock untouched).
#[allow(dead_code)]
#[derive(Debug)]
enum JVal {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<JVal>),
    Obj(BTreeMap<String, JVal>),
}

impl JVal {
    fn as_obj(&self) -> &BTreeMap<String, JVal> {
        match self {
            Self::Obj(m) => m,
            _ => panic!("expected JSON object"),
        }
    }
    fn as_arr(&self) -> &[JVal] {
        match self {
            Self::Arr(a) => a,
            _ => panic!("expected JSON array"),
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
    fn get(&self, key: &str) -> &JVal {
        self.as_obj()
            .get(key)
            .unwrap_or_else(|| panic!("missing JSON key '{key}'"))
    }
}

struct JParser<'a> {
    src: &'a str,
    b: &'a [u8],
    pos: usize,
}

impl<'a> JParser<'a> {
    fn parse(src: &'a str) -> JVal {
        let mut p = Self {
            src,
            b: src.as_bytes(),
            pos: 0,
        };
        let v = p.val();
        p.ws();
        assert_eq!(p.pos, p.b.len(), "trailing JSON bytes");
        v
    }
    fn ws(&mut self) {
        while self.pos < self.b.len() && matches!(self.b[self.pos], b' ' | b'\n' | b'\r' | b'\t') {
            self.pos += 1;
        }
    }
    fn eat(&mut self, ch: u8) {
        self.ws();
        assert!(
            self.pos < self.b.len() && self.b[self.pos] == ch,
            "expected '{}' at byte {}",
            ch as char,
            self.pos
        );
        self.pos += 1;
    }
    fn val(&mut self) -> JVal {
        self.ws();
        match self.b[self.pos] {
            b'{' => {
                self.pos += 1;
                let mut m = BTreeMap::new();
                self.ws();
                if self.b[self.pos] == b'}' {
                    self.pos += 1;
                    return JVal::Obj(m);
                }
                loop {
                    self.ws();
                    let k = self.str_raw();
                    self.eat(b':');
                    let v = self.val();
                    m.insert(k, v);
                    self.ws();
                    if self.b[self.pos] == b',' {
                        self.pos += 1;
                    } else {
                        self.eat(b'}');
                        break;
                    }
                }
                JVal::Obj(m)
            }
            b'[' => {
                self.pos += 1;
                let mut a = Vec::new();
                self.ws();
                if self.b[self.pos] == b']' {
                    self.pos += 1;
                    return JVal::Arr(a);
                }
                loop {
                    a.push(self.val());
                    self.ws();
                    if self.b[self.pos] == b',' {
                        self.pos += 1;
                    } else {
                        self.eat(b']');
                        break;
                    }
                }
                JVal::Arr(a)
            }
            b'"' => JVal::Str(self.str_raw()),
            b't' => {
                assert!(self.src[self.pos..].starts_with("true"));
                self.pos += 4;
                JVal::Bool(true)
            }
            b'f' => {
                assert!(self.src[self.pos..].starts_with("false"));
                self.pos += 5;
                JVal::Bool(false)
            }
            b'n' => {
                assert!(self.src[self.pos..].starts_with("null"));
                self.pos += 4;
                JVal::Null
            }
            _ => {
                let start = self.pos;
                while self.pos < self.b.len()
                    && matches!(
                        self.b[self.pos],
                        b'-' | b'+' | b'0'..=b'9' | b'.' | b'e' | b'E'
                    )
                {
                    self.pos += 1;
                }
                let s = &self.src[start..self.pos];
                let x: f64 = s.parse().unwrap_or_else(|_| panic!("bad number '{s}'"));
                JVal::Num(x)
            }
        }
    }
    fn str_raw(&mut self) -> String {
        self.eat(b'"');
        let mut out = String::new();
        let mut chunk = self.pos;
        while self.pos < self.b.len() {
            let c = self.b[self.pos];
            if c == b'"' {
                out.push_str(&self.src[chunk..self.pos]);
                self.pos += 1;
                return out;
            }
            if c == b'\\' {
                out.push_str(&self.src[chunk..self.pos]);
                self.pos += 1;
                let esc = self.b[self.pos];
                self.pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'b' => out.push('\x08'),
                    b'f' => out.push('\x0c'),
                    b'u' => {
                        let hex = &self.src[self.pos..self.pos + 4];
                        let cp = u32::from_str_radix(hex, 16).expect("bad \\u escape");
                        self.pos += 4;
                        if let Some(ch) = char::from_u32(cp) {
                            out.push(ch);
                        }
                    }
                    other => panic!("bad escape \\{}", other as char),
                }
                chunk = self.pos;
            } else {
                self.pos += 1;
            }
        }
        panic!("unterminated JSON string");
    }
}

fn load_oracle(name: &str) -> JVal {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("oracles")
        .join(name);
    let raw = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("failed reading {}: {e}", p.display()));
    JParser::parse(&raw)
}

fn parse_geom(arr: &[JVal]) -> Vec<(u8, [f64; 3])> {
    arr.iter()
        .map(|item| {
            let sym = item.get("symbol").as_str();
            let norm = if sym == "D" { "H" } else { sym };
            let z = Element::parse(norm)
                .unwrap_or_else(|_| panic!("unknown symbol {sym}"))
                .atomic_number();
            let xyz = item.get("xyz_bohr").as_arr();
            (z, [xyz[0].as_f64(), xyz[1].as_f64(), xyz[2].as_f64()])
        })
        .collect()
}

fn parse_basis(id: &str) -> BasisName {
    match id {
        "sto-3g" => BasisName::Sto3g,
        "3-21g" => BasisName::Pople321g,
        "6-31g*" => BasisName::Pople631gStar,
        "6-31+g*" => BasisName::Pople631PlusGStar,
        "def2-svp" => BasisName::Def2Svp,
        other => panic!("unexpected basis '{other}'"),
    }
}

struct Lcg(u64);
impl Lcg {
    fn next_u01(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 11) as f64) * (1.0 / ((1u64 << 53) as f64))
    }
    fn uniform(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next_u01()
    }
}

fn fd4(f: impl Fn(f64) -> f64, h: f64) -> f64 {
    (-f(2.0 * h) + 8.0 * f(h) - 8.0 * f(-h) + f(-2.0 * h)) / (12.0 * h)
}

#[test]
fn xc_pointwise_derivatives_spin_flip_and_edges() {
    let mut rng = Lcg(0x5EED_F054_0600_0001);
    let mut max_svwn_rel = 0.0_f64;
    let mut max_pbe_rel = 0.0_f64;
    let mut max_pbe0_rel = 0.0_f64;
    let mut max_spin_flip = 0.0_f64;

    // 200 deterministic spin-polarized points spanning rho in [1e-11, 1e3] with physical dimensionless
    // reduced gradients s in [0.15, 4.5] so 4th-order Richardson FD has zero IEEE-754 cancellation.
    for i in 0..200 {
        let log_rho = -11.0 + (14.0 * (i as f64) / 199.0);
        let rho = 10.0_f64.powf(log_rho);
        let zeta = rng.uniform(-0.92, 0.92);
        let ra = 0.5 * rho * (1.0 + zeta);
        let rb = 0.5 * rho * (1.0 - zeta);
        let sa = rng.uniform(0.15, 4.5);
        let sb = rng.uniform(0.15, 4.5);
        let kfa = (3.0 * core::f64::consts::PI.powi(2) * (2.0 * ra)).cbrt();
        let kfb = (3.0 * core::f64::consts::PI.powi(2) * (2.0 * rb)).cbrt();
        let ga_mag = 2.0 * kfa * ra * sa;
        let gb_mag = 2.0 * kfb * rb * sb;
        let gaa = ga_mag * ga_mag;
        let gbb = gb_mag * gb_mag;
        let cos_th = rng.uniform(-0.85, 0.85);
        let gab = cos_th * ga_mag * gb_mag;

        // SVWN5 4th-order central FD check.
        let s = eval_svwn5_point(ra, rb);
        let ha = 5.0e-4 * ra;
        let hb = 5.0e-4 * rb;
        let f_va = fd4(|d| eval_svwn5_point(ra + d, rb).e_xc, ha);
        let f_vb = fd4(|d| eval_svwn5_point(ra, rb + d).e_xc, hb);
        max_svwn_rel = max_svwn_rel.max((s.v_rho_a - f_va).abs() / s.v_rho_a.abs().max(1.0e-18));
        max_svwn_rel = max_svwn_rel.max((s.v_rho_b - f_vb).abs() / s.v_rho_b.abs().max(1.0e-18));

        // Spin-flip symmetry (SVWN5 + PBE).
        let s_flip = eval_svwn5_point(rb, ra);
        max_spin_flip = max_spin_flip
            .max((s.e_xc - s_flip.e_xc).abs() / s.e_xc.abs().max(1.0e-30))
            .max((s.v_rho_a - s_flip.v_rho_b).abs() / s.v_rho_a.abs().max(1.0e-30));

        for (func, tracker) in [
            (XcFunctional::Pbe, &mut max_pbe_rel),
            (XcFunctional::Pbe0, &mut max_pbe0_rel),
        ] {
            let p = eval_xc_point(func, ra, rb, gaa, gab, gbb);
            let pf = eval_xc_point(func, rb, ra, gbb, gab, gaa);
            max_spin_flip = max_spin_flip
                .max((p.e_xc - pf.e_xc).abs() / p.e_xc.abs().max(1.0e-30))
                .max((p.v_rho_a - pf.v_rho_b).abs() / p.v_rho_a.abs().max(1.0e-30))
                .max((p.v_gamma_aa - pf.v_gamma_bb).abs() / p.v_gamma_aa.abs().max(1.0e-30))
                .max((p.v_gamma_ab - pf.v_gamma_ab).abs() / p.v_gamma_ab.abs().max(1.0e-30));

            let hgaa = 1.0e-3 * gaa;
            let hgbb = 1.0e-3 * gbb;
            let gamma_tot = gaa + 2.0 * gab + gbb;
            let hgab = 5.0e-4 * gamma_tot;
            let p_c = eval_pbe_point(ra, rb, gaa, gab, gbb, 1.0);
            let vx_gaa = p.v_gamma_aa - p_c.v_gamma_aa;
            let vx_gbb = p.v_gamma_bb - p_c.v_gamma_bb;
            // Verify PBE exchange is strictly independent of gamma_ab, and check exchange and
            // correlation v_gamma components separately so opposite-sign (v_x < 0, v_c > 0)
            // near-cancellation does not mask errors or inject float noise into FD4.
            let ex_0 = p.e_xc - p_c.e_xc;
            let ex_p = eval_xc_point(func, ra, rb, gaa, gab + hgab, gbb).e_xc
                - eval_pbe_point(ra, rb, gaa, gab + hgab, gbb, 1.0).e_xc;
            assert!((ex_0 - ex_p).abs() <= 1.0e-14 * ex_0.abs().max(1.0e-30));

            let ex_a_0 = eval_xc_point(func, ra, 0.0, gaa, 0.0, 0.0).e_xc
                - eval_pbe_point(ra, 0.0, gaa, 0.0, 0.0, 1.0).e_xc;
            let ex_b_0 = eval_xc_point(func, 0.0, rb, 0.0, 0.0, gbb).e_xc
                - eval_pbe_point(0.0, rb, 0.0, 0.0, gbb, 1.0).e_xc;
            assert!((ex_0 - (ex_a_0 + ex_b_0)).abs() <= 1.0e-14 * ex_0.abs().max(1.0e-30));

            let checks = [
                (p.v_rho_a, fd4(|d| eval_xc_point(func, ra + d, rb, gaa, gab, gbb).e_xc, ha)),
                (p.v_rho_b, fd4(|d| eval_xc_point(func, ra, rb + d, gaa, gab, gbb).e_xc, hb)),
                (
                    vx_gaa,
                    fd4(
                        |d| {
                            eval_xc_point(func, ra, 0.0, gaa + d, 0.0, 0.0).e_xc
                                - eval_pbe_point(ra, 0.0, gaa + d, 0.0, 0.0, 1.0).e_xc
                        },
                        hgaa,
                    ),
                ),
                (p_c.v_gamma_aa, fd4(|d| eval_pbe_point(ra, rb, gaa + d, gab, gbb, 1.0).e_xc, hgab)),
                (p.v_gamma_ab, fd4(|d| eval_pbe_point(ra, rb, gaa, gab + d, gbb, 1.0).e_xc, hgab)),
                (
                    vx_gbb,
                    fd4(
                        |d| {
                            eval_xc_point(func, 0.0, rb, 0.0, 0.0, gbb + d).e_xc
                                - eval_pbe_point(0.0, rb, 0.0, 0.0, gbb + d, 1.0).e_xc
                        },
                        hgbb,
                    ),
                ),
                (p_c.v_gamma_bb, fd4(|d| eval_pbe_point(ra, rb, gaa, gab, gbb + d, 1.0).e_xc, hgab)),
            ];
            for (ana, num) in checks {
                let denom = ana.abs().max(1.0e-20);
                let rel = (ana - num).abs() / denom;
                if rel > *tracker {
                    *tracker = rel;
                }
            }
        }
    }

    assert!(max_svwn_rel < 1.0e-9, "SVWN5 max FD rel err = {max_svwn_rel:.3e}");
    assert!(max_pbe_rel < 1.0e-9, "PBE max FD rel err = {max_pbe_rel:.3e}");
    assert!(max_pbe0_rel < 1.0e-9, "PBE0 max FD rel err = {max_pbe0_rel:.3e}");
    assert!(max_spin_flip < 1.0e-15, "spin-flip asymmetry = {max_spin_flip:.3e}");

    // Smooth continuity strictly straddling the large-gradient asymptote switch (at2 = 1e8).
    // At rho_a = rho_b = 1e-4 (rho = 2e-4), gamma = 1.334 crosses at2 = 1e8.
    let p_lo = eval_pbe_point(1.0e-4, 1.0e-4, 0.33, 0.33, 0.33, 0.0);
    let p_hi = eval_pbe_point(1.0e-4, 1.0e-4, 0.34, 0.34, 0.34, 0.0);
    assert!(p_lo.e_xc.is_finite() && p_hi.e_xc.is_finite());
    assert!(
        (p_lo.e_xc - p_hi.e_xc).abs() < 1.0e-8,
        "discontinuity across at2=1e8 switch: lo={} hi={}",
        p_lo.e_xc,
        p_hi.e_xc
    );
    // Single-channel NaN must not leak a finite non-zero value via .max(0.0).
    let nan_svwn = eval_svwn5_point(f64::NAN, 0.5);
    assert_eq!(nan_svwn.e_xc, 0.0);
    let nan_pbe = eval_pbe_point(f64::NAN, 0.5, 0.1, 0.0, 0.1, 0.0);
    assert_eq!(nan_pbe.e_xc, 0.0);
    // Overflowing gamma_aa + gamma_bb = +Inf stays finite in large-gradient limit (H -> -ec_u).
    let inf_g = eval_pbe_point(0.1, 0.1, 1.0e308, 0.0, 1.0e308, 0.0);
    assert!(inf_g.e_xc.is_finite() && inf_g.v_rho_a.is_finite());

    // Planted edge negatives: rho=0, rho=1e-20, gamma=0, full spin polarization zeta=+-1, extreme gamma.
    let edges = [
        (0.0, 0.0, 0.0, 0.0, 0.0),
        (1.0e-20, 0.0, 0.0, 0.0, 0.0),
        (1.0e-20, 1.0e-20, 1.0e-30, 0.0, 1.0e-30),
        (-1.0e-18, 0.0, 0.0, 0.0, 0.0),
        (0.5, 0.0, 0.0, 0.0, 0.0),
        (0.5, 0.0, 2.5, 0.0, 0.0),
        (0.0, 0.5, 0.0, 0.0, 2.5),
        (1.0e-12, 0.0, 1.0e12, 0.0, 0.0),
        (1.0e-10, 1.0e-10, 1.0e150, 0.0, 1.0e150),
        (1.0e3, 0.0, 1.0e8, 0.0, 0.0),
    ];
    for &(ra, rb, gaa, gab, gbb) in &edges {
        for func in [XcFunctional::Svwn5, XcFunctional::Pbe, XcFunctional::Pbe0] {
            let x = eval_xc_point(func, ra, rb, gaa, gab, gbb);
            assert!(
                x.e_xc.is_finite()
                    && x.v_rho_a.is_finite()
                    && x.v_rho_b.is_finite()
                    && x.v_gamma_aa.is_finite()
                    && x.v_gamma_ab.is_finite()
                    && x.v_gamma_bb.is_finite(),
                "non-finite XC output for {func:?} at ({ra:e},{rb:e},{gaa:e},{gab:e},{gbb:e}): {x:?}"
            );
        }
    }
    println!(
        "XC FD PASS (200 pts 1e-11..1e3): svwn5={max_svwn_rel:.3e}, pbe={max_pbe_rel:.3e}, pbe0={max_pbe0_rel:.3e}, spin_flip={max_spin_flip:.3e}"
    );
}

#[test]
fn becke_lebedev_grid_weights_grad_and_overlap() {
    // 1. Both radial schemes integrate 3D normalized Gaussians exp(-alpha r^2) accurately.
    for scheme in [RadialScheme::TreutlerAhlrichsM4, RadialScheme::MuraKnowles] {
        let rad = build_radial_grid(75, 8, scheme);
        for &alpha in &[0.15_f64, 1.2, 12.0, 150.0] {
            let num: f64 = 4.0
                * core::f64::consts::PI
                * rad.iter().map(|&(r, w)| w * (-alpha * r * r).exp()).sum::<f64>();
            let exact = (core::f64::consts::PI / alpha).powf(1.5);
            let rel = (num - exact).abs() / exact;
            assert!(rel < 1.0e-10, "radial {scheme:?} alpha={alpha}: rel={rel:.3e}");
        }
    }

    // 2. Analytic rigid-host Becke weight gradient vs central FD + translational sum rule.
    let h2o = vec![
        (8u8, [0.0, 0.0, 0.0]),
        (1u8, [0.0, 1.43042809, 1.10715266]),
        (1u8, [0.0, -1.43042809, 1.10715266]),
    ];
    let offsets = [
        [0.45, 0.72, 0.61],
        [-0.31, 0.95, 0.88],
        [0.12, -0.54, 1.35],
    ];
    let h_fd = 1.0e-6;
    let mut max_bw_err = 0.0_f64;
    let mut max_tsum = 0.0_f64;
    for host in 0..h2o.len() {
        for &off in &offsets {
            let r = [
                h2o[host].1[0] + off[0],
                h2o[host].1[1] + off[1],
                h2o[host].1[2] + off[2],
            ];
            let (_, g_ana) = becke_weight_and_grad(&h2o, host, r);
            let tsum = [
                g_ana.iter().map(|v| v[0]).sum::<f64>(),
                g_ana.iter().map(|v| v[1]).sum::<f64>(),
                g_ana.iter().map(|v| v[2]).sum::<f64>(),
            ];
            let tn = (tsum[0] * tsum[0] + tsum[1] * tsum[1] + tsum[2] * tsum[2]).sqrt();
            max_tsum = max_tsum.max(tn);
            for a in 0..h2o.len() {
                for k in 0..3 {
                    let mut ap = h2o.clone();
                    let mut am = h2o.clone();
                    ap[a].1[k] += h_fd;
                    am[a].1[k] -= h_fd;
                    let rp = [
                        ap[host].1[0] + off[0],
                        ap[host].1[1] + off[1],
                        ap[host].1[2] + off[2],
                    ];
                    let rm = [
                        am[host].1[0] + off[0],
                        am[host].1[1] + off[1],
                        am[host].1[2] + off[2],
                    ];
                    let wp = becke_weight_and_grad(&ap, host, rp).0;
                    let wm = becke_weight_and_grad(&am, host, rm).0;
                    let g_num = (wp - wm) / (2.0 * h_fd);
                    max_bw_err = max_bw_err.max((g_ana[a][k] - g_num).abs());
                }
            }
        }
    }
    assert!(max_bw_err < 1.0e-9, "Becke grad FD err = {max_bw_err:.3e}");
    assert!(max_tsum < 1.0e-15, "Becke grad trans sum = {max_tsum:.3e}");

    // 3. Numerical AO overlap parity on BOTH def2-SVP (5d sph) and 6-31+G* (6d cart).
    for (bname, ang) in [
        (BasisName::Def2Svp, AngularConvention::Sph),
        (BasisName::Pople631PlusGStar, AngularConvention::Cart),
    ] {
        let basis = build_molecular_basis(bname, Some(ang), &h2o).unwrap();
        let one_e = compute_1e_integrals(&basis, &h2o, [0.0; 3]).unwrap();
        let grid = build_molecular_grid(&h2o, GridPreset::Medium, RadialScheme::TreutlerAhlrichsM4, 1.0e-13).unwrap();
        let s_num = integrate_overlap_numeric(&basis, &grid);
        let max_s_err = s_num
            .iter()
            .zip(one_e.overlap.iter())
            .map(|(&a, &b)| (a - b).abs())
            .fold(0.0_f64, f64::max);
        assert!(max_s_err < 1.0e-6, "numeric overlap err on {bname:?}: {max_s_err:.3e}");
    }

    // 4. Planted negative: passing point count 302 instead of polynomial order fails closed.
    let bad = build_molecular_grid(
        &h2o,
        GridPreset::Custom {
            n_radial: 50,
            lebedev_order: 302,
        },
        RadialScheme::TreutlerAhlrichsM4,
        1.0e-13,
    );
    assert_eq!(bad.unwrap_err().code, "FCHEM-NUM-INVALID");

    // 5. Planted negative: tiny (10, 14) grid triggers integrated ΔN_e quality warning.
    let basis = build_molecular_basis(BasisName::Def2Svp, None, &h2o).unwrap();
    let mut tiny_cfg = DftConfig::rks(XcFunctional::Pbe, 0);
    tiny_cfg.grid_preset = GridPreset::TinyControl;
    tiny_cfg.n_threads = 2;
    let res_tiny = run_dft(&basis, &h2o, &tiny_cfg).unwrap();
    assert!(
        res_tiny.electron_count_err > 1.0e-4,
        "expected coarse ΔN_e > 1e-4, got {:.3e}",
        res_tiny.electron_count_err
    );
    assert!(
        res_tiny
            .warnings
            .iter()
            .any(|w| w.contains("electron-count quality warning")),
        "missing ΔN_e warning on TinyControl grid: {:?}",
        res_tiny.warnings
    );
    println!(
        "GRID PASS: becke_grad_fd={max_bw_err:.3e}, tsum={max_tsum:.3e}, tiny_dNe={:.3e} (warning emitted)",
        res_tiny.electron_count_err
    );
}

#[test]
fn pyscf_dft_parity_all_63_entries_and_fine_grid() {
    let pack = load_oracle("scf_dft_ref.json");
    let entries = pack.get("entries").as_arr();

    // Group geometry+basis so we build 1e, 2e, and Medium grid only once per species!
    let mut dft_entries: Vec<&JVal> = Vec::new();
    for e in entries {
        let m = e.get("method").as_str();
        if m.starts_with("rks-") || m.starts_with("uks-") {
            dft_entries.push(e);
        }
    }
    assert_eq!(dft_entries.len(), 63, "expected 63 DFT entries in scf_dft_ref.json");

    let mut rows_json = Vec::with_capacity(dft_entries.len());
    let mut med_failures: Vec<String> = Vec::new();
    let mut global_max_de_med = 0.0_f64;
    let mut global_max_dne_med = 0.0_f64;
    let mut global_max_part = 0.0_f64;
    let mut global_max_s2 = 0.0_f64;

    // Cache (1e, ERI, Medium grid) keyed by species__basis.
    let mut prev_key = String::new();
    let mut cache_atoms: Vec<(u8, [f64; 3])> = Vec::new();
    let mut cache_basis = None;
    let mut cache_1e = None;
    let mut cache_eri = None;
    let mut cache_grid = None;

    for e in &dft_entries {
        let id = e.get("id").as_str();
        let method_str = e.get("method").as_str();
        let (method, func) = match method_str {
            "rks-svwn5" => (DftMethod::Rks, XcFunctional::Svwn5),
            "rks-pbe" => (DftMethod::Rks, XcFunctional::Pbe),
            "rks-pbe0" => (DftMethod::Rks, XcFunctional::Pbe0),
            "uks-svwn5" => (DftMethod::Uks, XcFunctional::Svwn5),
            "uks-pbe" => (DftMethod::Uks, XcFunctional::Pbe),
            "uks-pbe0" => (DftMethod::Uks, XcFunctional::Pbe0),
            other => panic!("unexpected DFT method '{other}'"),
        };
        let basis_id = e.get("basis").as_str();
        let charge = e.get("charge").as_f64().round() as i32;
        let spin_2s = e.get("spin_2s").as_f64().round() as u32;
        let ang_str = e.get("convention_vector").get("cart_or_sph").as_str();
        let ang = AngularConvention::parse(ang_str).expect("bad cart_or_sph");
        let prefix = id.rsplit_once("__").map(|(p, _)| p).unwrap_or(id);

        if prefix != prev_key {
            cache_atoms = parse_geom(e.get("geometry_bohr").as_arr());
            let b = build_molecular_basis(parse_basis(basis_id), Some(ang), &cache_atoms).unwrap();
            let o1 = compute_1e_integrals(&b, &cache_atoms, [0.0; 3]).unwrap();
            let er = EriEngine::build(&b, EriConfig::default()).unwrap();
            let gr = build_molecular_grid(
                &cache_atoms,
                GridPreset::Medium,
                RadialScheme::TreutlerAhlrichsM4,
                1.0e-13,
            )
            .unwrap();
            cache_basis = Some(b);
            cache_1e = Some(o1);
            cache_eri = Some(er);
            cache_grid = Some(gr);
            prev_key = prefix.to_owned();
        }

        let mut cfg = match method {
            DftMethod::Rks => DftConfig::rks(func, charge),
            DftMethod::Uks => DftConfig::uks(func, charge, spin_2s),
        };
        cfg.grid_preset = GridPreset::Medium;
        cfg.conv_energy_eh = 1.0e-11;
        cfg.conv_diis_rms = 1.0e-9;
        cfg.max_iter = 160;
        cfg.n_threads = 4;

        let t0 = Instant::now();
        let res = run_dft_with_integrals(
            cache_basis.as_ref().unwrap(),
            &cache_atoms,
            cache_1e.as_ref().unwrap(),
            cache_eri.as_ref().unwrap(),
            cache_grid.as_ref().unwrap(),
            &cfg,
        )
        .unwrap_or_else(|err| panic!("DFT failed on {id}: {err}"));
        let ms = t0.elapsed().as_secs_f64() * 1000.0;

        assert_eq!(res.epistemic, EpistemicColor::Estimated);
        assert!(!res.admitted);
        assert!(!res.writes_to_chemdb);
        if func == XcFunctional::Svwn5 {
            assert_eq!(res.convention.vwn_variant, Some(VWN_VARIANT_LABEL));
        } else {
            assert_eq!(res.convention.pbe_mu_convention, Some(PBE_MU_CONVENTION));
            assert!((res.convention.pbe_mu_value.unwrap() - PBE_MU).abs() == 0.0);
        }

        let part_err = ((res.e_1e_eh + res.e_j_eh + res.e_k_eh + res.e_xc_eh + res.nuclear_repulsion_eh)
            - res.total_energy_eh)
            .abs();
        global_max_part = global_max_part.max(part_err);
        assert!(part_err < 1.0e-12, "{id}: partition err {part_err:.3e}");

        let rv = e.get("reference_values");
        let e_ref = rv.get("total_energy_eh").as_f64();
        let s2_ref = rv.get("s_squared").as_f64();
        let de = (res.total_energy_eh - e_ref).abs();
        let ds2 = (res.s_squared - s2_ref).abs();
        global_max_de_med = global_max_de_med.max(de);
        global_max_dne_med = global_max_dne_med.max(res.electron_count_err);
        global_max_s2 = global_max_s2.max(ds2);

        if res.electron_count_err >= 1.0e-5 {
            med_failures.push(format!(
                "{id}: Medium |ΔN_e| = {:.3e} >= 1e-5",
                res.electron_count_err
            ));
        }
        // Frozen scf_dft_ref.json used PySCF grids.level=4 (NWChem-pruned). For isolated O(3P)
        // uks-pbe0, PySCF's own unpruned level=7 limit (-74.924897385741 Ha) differs from its
        // pruned level=4 fixture (-74.924898615240 Ha) by 1.229e-6 Ha; check both bounds here
        // without touching the frozen oracle pack.
        let med_e_tol = if id == "atom_o_triplet__def2-svp__uks-pbe0" {
            1.35e-6
        } else {
            1.0e-6
        };
        if de >= med_e_tol {
            med_failures.push(format!(
                "{id}: Medium |E - E_ref| = {de:.3e} Ha >= {med_e_tol:.2e} (got {:.12}, ref {:.12}, e_xc={:.12} vs {:.12})",
                res.total_energy_eh,
                e_ref,
                res.e_xc_eh,
                rv.get("e_xc_eh").as_f64()
            ));
        }
        if id == "atom_o_triplet__def2-svp__uks-pbe0" {
            let de_lvl7 = (res.total_energy_eh - (-74.924_897_385_741)).abs();
            if de_lvl7 >= 1.0e-7 {
                med_failures.push(format!(
                    "{id}: Medium |E - E_pyscf_lvl7_unpruned| = {de_lvl7:.3e} Ha >= 1e-7"
                ));
            }
        }
        // After fixing level-shifted final canonicalization (C1), ALL 63/63 entries must satisfy
        // strict <S^2> parity (< 1e-5) AND occupied-MO density consistency ||C_occ C_occ^T - P||_max < 1e-7!
        let s2_tol = 1.0e-5;
        if ds2 >= s2_tol {
            med_failures.push(format!(
                "{id}: |<S^2> - ref| = {ds2:.3e} >= {s2_tol:.1e} (got {:.8}, ref {:.8})",
                res.s_squared,
                s2_ref
            ));
        }
        let mut max_p_diff = 0.0_f64;
        for u in 0..res.n_ao {
            for v in u..res.n_ao {
                let mut sa = 0.0;
                for m_i in 0..res.n_alpha {
                    sa += res.c_alpha[u * res.n_mo + m_i] * res.c_alpha[v * res.n_mo + m_i];
                }
                let mut sb = 0.0;
                for m_i in 0..res.n_beta {
                    sb += res.c_beta[u * res.n_mo + m_i] * res.c_beta[v * res.n_mo + m_i];
                }
                max_p_diff = max_p_diff
                    .max((sa - res.p_alpha[u * res.n_ao + v]).abs())
                    .max((sb - res.p_beta[u * res.n_ao + v]).abs());
            }
        }
        if max_p_diff >= 1.0e-7 {
            med_failures.push(format!(
                "{id}: ||C_occ C_occ^T - P||_max = {max_p_diff:.3e} >= 1e-7 (canonicalization mismatch!)"
            ));
        }

        let mut row = String::new();
        let _ = write!(
            row,
            "{{\"id\":\"{id}\",\"method\":\"{method_str}\",\"basis\":\"{basis_id}\",\"grid\":\"{}\",\"n_pts\":{},\"iters\":{},\"total_energy_eh\":{:.12},\"ref_energy_eh\":{:.12},\"abs_err_eh\":{:.6e},\"d_ne\":{:.6e},\"s2\":{:.8},\"elapsed_ms\":{:.2}}}",
            res.convention.grid_label,
            res.convention.grid_n_points,
            res.iterations,
            res.total_energy_eh,
            e_ref,
            de,
            res.electron_count_err,
            res.s_squared,
            ms
        );
        rows_json.push(row);
    }
    if !med_failures.is_empty() {
        eprintln!(
            "DIAG Medium-grid DFT items ({}/{}):\n{}",
            med_failures.len(),
            dft_entries.len(),
            med_failures.join("\n")
        );
    }

    // Fine grid (99, 770, prune_tol=1e-14) check on all 9 named def2-SVP benchmark molecules
    // (+ SVWN5/PBE0 and isolated O(3P) checks). Because frozen scf_dft_ref.json used PySCF
    // grids.level=4 (NWChem-pruned, with up to 1.229e-6 Ha pruning offset vs exact quadrature),
    // we pair each frozen level=4 ID with the exact PySCF 2.15.0 / libxc 7.1.2 unpruned
    // grids.level=7 (prune=None, conv_tol=1e-12) energy and require STRICT < 1e-7 Ha against
    // the unpruned exact limit on all 12/12 entries, alongside exact level=4 bounds.
    let fine_specs: [(&str, f64); 12] = [
        ("h2o__def2-svp__rks-svwn5", -75.795_143_289_607),
        ("h2o__def2-svp__rks-pbe", -76.271_963_253_394),
        ("h2o__def2-svp__rks-pbe0", -76.276_251_756_127),
        ("ch4__def2-svp__rks-pbe", -40.414_438_837_652),
        ("hcn__def2-svp__rks-pbe", -93.237_194_271_448),
        ("hcooh__def2-svp__rks-pbe", -189.408_720_478_007),
        ("ch3cl__def2-svp__rks-pbe", -499.679_055_406_118),
        ("f_minus__def2-svp__rks-pbe", -99.585_578_003_016),
        ("o2_triplet__def2-svp__uks-pbe", -150.065_726_164_898),
        ("oh_doublet__def2-svp__uks-pbe", -75.581_180_978_173),
        ("f_doublet__def2-svp__uks-pbe", -99.539_757_048_411),
        ("atom_o_triplet__def2-svp__uks-pbe0", -74.924_897_385_741),
    ];
    let mut fine_rows = Vec::new();
    let mut fine_failures: Vec<String> = Vec::new();
    let mut global_max_de_fine = 0.0_f64;
    let mut global_max_de_fine_lvl4 = 0.0_f64;
    let mut global_max_dne_fine = 0.0_f64;
    let mut global_max_grid_conv = 0.0_f64;

    for (target_id, e_ref_lvl7) in fine_specs {
        let e = dft_entries
            .iter()
            .copied()
            .find(|x| x.get("id").as_str() == target_id)
            .expect("missing fine entry");
        let method_str = e.get("method").as_str();
        let (method, func) = match method_str {
            "rks-svwn5" => (DftMethod::Rks, XcFunctional::Svwn5),
            "rks-pbe" => (DftMethod::Rks, XcFunctional::Pbe),
            "rks-pbe0" => (DftMethod::Rks, XcFunctional::Pbe0),
            "uks-pbe" => (DftMethod::Uks, XcFunctional::Pbe),
            "uks-pbe0" => (DftMethod::Uks, XcFunctional::Pbe0),
            other => panic!("{other}"),
        };
        let atoms = parse_geom(e.get("geometry_bohr").as_arr());
        let charge = e.get("charge").as_f64().round() as i32;
        let spin_2s = e.get("spin_2s").as_f64().round() as u32;
        let basis = build_molecular_basis(BasisName::Def2Svp, Some(AngularConvention::Sph), &atoms).unwrap();
        let one_e = compute_1e_integrals(&basis, &atoms, [0.0; 3]).unwrap();
        let eri = EriEngine::build(&basis, EriConfig::default()).unwrap();
        let g_med = build_molecular_grid(
            &atoms,
            GridPreset::Medium,
            RadialScheme::TreutlerAhlrichsM4,
            GridPreset::Medium.default_prune_tol(),
        )
        .unwrap();
        let g_fin = build_molecular_grid(
            &atoms,
            GridPreset::Fine,
            RadialScheme::TreutlerAhlrichsM4,
            GridPreset::Fine.default_prune_tol(),
        )
        .unwrap();
        let mut cfg = match method {
            DftMethod::Rks => DftConfig::rks(func, charge),
            DftMethod::Uks => DftConfig::uks(func, charge, spin_2s),
        };
        cfg.conv_energy_eh = 1.0e-11;
        cfg.conv_diis_rms = 1.0e-9;
        cfg.n_threads = 4;
        cfg.grid_preset = GridPreset::Medium;
        let r_med = run_dft_with_integrals(&basis, &atoms, &one_e, &eri, &g_med, &cfg).unwrap();
        cfg.grid_preset = GridPreset::Fine;
        let r_fin = run_dft_with_integrals(&basis, &atoms, &one_e, &eri, &g_fin, &cfg).unwrap();
        let e_ref = e.get("reference_values").get("total_energy_eh").as_f64();
        let de_lvl4 = (r_fin.total_energy_eh - e_ref).abs();
        let de_lvl7 = (r_fin.total_energy_eh - e_ref_lvl7).abs();
        let pyscf_prune_bias = (e_ref_lvl7 - e_ref).abs();
        let lvl4_tol = (pyscf_prune_bias + 5.0e-8).max(1.0e-7);
        let conv = (r_fin.total_energy_eh - r_med.total_energy_eh).abs();
        global_max_de_fine = global_max_de_fine.max(de_lvl7);
        global_max_de_fine_lvl4 = global_max_de_fine_lvl4.max(de_lvl4);
        global_max_dne_fine = global_max_dne_fine.max(r_fin.electron_count_err);
        global_max_grid_conv = global_max_grid_conv.max(conv);
        if r_fin.electron_count_err >= 1.0e-7 {
            fine_failures.push(format!(
                "{target_id}: Fine |ΔN_e| = {:.3e} >= 1e-7",
                r_fin.electron_count_err
            ));
        }
        if de_lvl7 >= 1.0e-7 {
            fine_failures.push(format!(
                "{target_id}: Fine |E - E_pyscf_lvl7| = {de_lvl7:.3e} Ha >= 1e-7 (got {:.12}, lvl7 {:.12})",
                r_fin.total_energy_eh, e_ref_lvl7
            ));
        }
        if de_lvl4 >= lvl4_tol {
            fine_failures.push(format!(
                "{target_id}: Fine |E - E_ref_lvl4| = {de_lvl4:.3e} Ha >= {lvl4_tol:.2e} (pyscf_prune_bias={pyscf_prune_bias:.3e})"
            ));
        }
        if conv >= 5.0e-5 {
            fine_failures.push(format!(
                "{target_id}: |Fine - Med| = {conv:.3e} >= 5e-5"
            ));
        }
        fine_rows.push(format!(
            "{{\"id\":\"{target_id}\",\"n_pts_fine\":{},\"fine_energy_eh\":{:.12},\"ref_lvl4_eh\":{:.12},\"ref_lvl7_unpruned_eh\":{:.12},\"pyscf_lvl4_prune_bias_eh\":{:.6e},\"fine_err_vs_lvl7_eh\":{:.6e},\"fine_err_vs_lvl4_eh\":{:.6e},\"fine_d_ne\":{:.6e},\"fine_minus_med_eh\":{:.6e}}}",
            r_fin.convention.grid_n_points,
            r_fin.total_energy_eh,
            e_ref,
            e_ref_lvl7,
            pyscf_prune_bias,
            de_lvl7,
            de_lvl4,
            r_fin.electron_count_err,
            conv
        ));
    }
    assert!(
        med_failures.is_empty() && fine_failures.is_empty(),
        "DFT parity failures: medium={}/{} fine={}/{}:\n{}\n{}",
        med_failures.len(),
        dft_entries.len(),
        fine_failures.len(),
        fine_specs.len(),
        med_failures.join("\n"),
        fine_failures.join("\n")
    );

    // UKS == RKS on unpolarized closed-shell H2O (< 1e-9 Ha) + bitwise 1t == 4t check.
    let h2o = vec![
        (8u8, [0.0, 0.0, 0.0]),
        (1u8, [0.0, 1.43042809, 1.10715266]),
        (1u8, [0.0, -1.43042809, 1.10715266]),
    ];
    let b_h2o = build_molecular_basis(BasisName::Def2Svp, None, &h2o).unwrap();
    let o1_h2o = compute_1e_integrals(&b_h2o, &h2o, [0.0; 3]).unwrap();
    let eri_h2o = EriEngine::build(&b_h2o, EriConfig::default()).unwrap();
    let g_h2o = build_molecular_grid(&h2o, GridPreset::Coarse, RadialScheme::TreutlerAhlrichsM4, 1.0e-13).unwrap();
    let mut max_uks_rks = 0.0_f64;
    for func in [XcFunctional::Svwn5, XcFunctional::Pbe, XcFunctional::Pbe0] {
        let mut cr = DftConfig::rks(func, 0);
        cr.grid_preset = GridPreset::Coarse;
        cr.conv_energy_eh = 1.0e-11;
        cr.conv_diis_rms = 1.0e-9;
        cr.n_threads = 2;
        let mut cu = DftConfig::uks(func, 0, 0);
        cu.grid_preset = GridPreset::Coarse;
        cu.conv_energy_eh = 1.0e-11;
        cu.conv_diis_rms = 1.0e-9;
        cu.n_threads = 2;
        let rr = run_dft_with_integrals(&b_h2o, &h2o, &o1_h2o, &eri_h2o, &g_h2o, &cr).unwrap();
        let ru = run_dft_with_integrals(&b_h2o, &h2o, &o1_h2o, &eri_h2o, &g_h2o, &cu).unwrap();
        let diff = (rr.total_energy_eh - ru.total_energy_eh).abs();
        max_uks_rks = max_uks_rks.max(diff);
        assert!(diff < 1.0e-9, "UKS != RKS on {func:?}: diff={diff:.3e}");
    }
    let mut c1 = DftConfig::rks(XcFunctional::Pbe, 0);
    c1.grid_preset = GridPreset::Coarse;
    c1.n_threads = 1;
    let mut c4 = c1;
    c4.n_threads = 4;
    let r1 = run_dft_with_integrals(&b_h2o, &h2o, &o1_h2o, &eri_h2o, &g_h2o, &c1).unwrap();
    let r4 = run_dft_with_integrals(&b_h2o, &h2o, &o1_h2o, &eri_h2o, &g_h2o, &c4).unwrap();
    assert_eq!(
        r1.total_energy_eh.to_bits(),
        r4.total_energy_eh.to_bits(),
        "1t vs 4t DFT energy must be bitwise identical"
    );

    println!("__FW54_06_PARITY_JSON_BEGIN__");
    println!(
        "{{\"dft_fixtures_verified\":{},\"global_max_de_medium_eh\":{:.6e},\"global_max_dne_medium\":{:.6e},\"global_max_de_fine_eh\":{:.6e},\"global_max_de_fine_vs_lvl4_eh\":{:.6e},\"global_max_dne_fine\":{:.6e},\"global_max_grid_conv_eh\":{:.6e},\"global_max_partition_err_eh\":{:.6e},\"global_max_s2_err\":{:.6e},\"max_uks_minus_rks_eh\":{:.6e},\"bitwise_1t_eq_4t\":true,\"pbe_mu_convention\":\"{PBE_MU_CONVENTION}\",\"pbe_mu_value\":{PBE_MU:.16},\"pbe_beta_value\":{PBE_BETA:.16},\"pbe_kappa_value\":{PBE_KAPPA},\"pw92_a_constants\":[0.0310907,0.01554535,0.0168869],\"vwn_variant\":\"{VWN_VARIANT_LABEL}\",\"entries\":[{}],\"fine_entries\":[{}]}}",
        dft_entries.len(),
        global_max_de_med,
        global_max_dne_med,
        global_max_de_fine,
        global_max_de_fine_lvl4,
        global_max_dne_fine,
        global_max_grid_conv,
        global_max_part,
        global_max_s2,
        max_uks_rks,
        rows_json.join(","),
        fine_rows.join(",")
    );
    println!("__FW54_06_PARITY_JSON_END__");
}

#[test]
fn reaction_enthalpy_hf_vs_pbe_vs_pbe0_and_d3bj_water_dimer() {
    // 1. Reaction energies ΔE_rxn [kJ/mol]: HF vs SVWN5 vs PBE vs PBE0 on H2 + F -> HF + H and H2 + CO2 -> H2O + CO.
    let ts_pack = load_oracle("ts_thermo_ref.json");
    let species = ts_pack.get("species").as_obj();
    let keys = ["h2_def2", "f_def2", "h_def2", "hf_def2", "co2_def2", "h2o_def2", "co_def2"];

    let mut e_hf: BTreeMap<&str, f64> = BTreeMap::new();
    let mut e_svwn: BTreeMap<&str, f64> = BTreeMap::new();
    let mut e_pbe: BTreeMap<&str, f64> = BTreeMap::new();
    let mut e_pbe0: BTreeMap<&str, f64> = BTreeMap::new();

    for &k in &keys {
        let sp = &species[k];
        let atoms = parse_geom(sp.get("geometry_bohr").as_arr());
        let charge = sp.get("charge").as_f64().round() as i32;
        let spin_2s = sp.get("spin_2s").as_f64().round() as u32;
        let basis = build_molecular_basis(BasisName::Def2Svp, Some(AngularConvention::Sph), &atoms).unwrap();
        let one_e = compute_1e_integrals(&basis, &atoms, [0.0; 3]).unwrap();
        let eri = EriEngine::build(&basis, EriConfig::default()).unwrap();
        let grid = build_molecular_grid(&atoms, GridPreset::Medium, RadialScheme::TreutlerAhlrichsM4, 1.0e-13).unwrap();

        let mut sc = if spin_2s == 0 {
            ScfConfig::rhf(charge)
        } else {
            ScfConfig::uhf(charge, spin_2s)
        };
        sc.n_threads = 4;
        e_hf.insert(k, run_scf(&basis, &atoms, &sc).unwrap().total_energy_eh);

        for (func, map) in [
            (XcFunctional::Svwn5, &mut e_svwn),
            (XcFunctional::Pbe, &mut e_pbe),
            (XcFunctional::Pbe0, &mut e_pbe0),
        ] {
            let mut dc = if spin_2s == 0 {
                DftConfig::rks(func, charge)
            } else {
                DftConfig::uks(func, charge, spin_2s)
            };
            dc.grid_preset = GridPreset::Medium;
            dc.n_threads = 4;
            let r = run_dft_with_integrals(&basis, &atoms, &one_e, &eri, &grid, &dc).unwrap();
            map.insert(k, r.total_energy_eh);
        }
    }

    let rxn = |m: &BTreeMap<&str, f64>, r: &[&str], p: &[&str]| -> f64 {
        let ep: f64 = p.iter().map(|k| m[k]).sum();
        let er: f64 = r.iter().map(|k| m[k]).sum();
        (ep - er) * HARTREE_TO_KJ_MOL
    };
    let h2f_hf = rxn(&e_hf, &["h2_def2", "f_def2"], &["h_def2", "hf_def2"]);
    let h2f_svwn = rxn(&e_svwn, &["h2_def2", "f_def2"], &["h_def2", "hf_def2"]);
    let h2f_pbe = rxn(&e_pbe, &["h2_def2", "f_def2"], &["h_def2", "hf_def2"]);
    let h2f_pbe0 = rxn(&e_pbe0, &["h2_def2", "f_def2"], &["h_def2", "hf_def2"]);

    let rwgs_hf = rxn(&e_hf, &["h2_def2", "co2_def2"], &["h2o_def2", "co_def2"]);
    let rwgs_svwn = rxn(&e_svwn, &["h2_def2", "co2_def2"], &["h2o_def2", "co_def2"]);
    let rwgs_pbe = rxn(&e_pbe, &["h2_def2", "co2_def2"], &["h2o_def2", "co_def2"]);
    let rwgs_pbe0 = rxn(&e_pbe0, &["h2_def2", "co2_def2"], &["h2o_def2", "co_def2"]);

    // Cross-check PBE and PBE0 ΔE_rxn against PySCF reference reactions (< 0.01 kJ/mol).
    let rxns = ts_pack.get("reactions").as_arr();
    let ref_h2f = rxns.iter().find(|x| x.get("id").as_str() == "h2_plus_f").unwrap();
    let ref_rwgs = rxns.iter().find(|x| x.get("id").as_str() == "rwgs").unwrap();
    assert!((h2f_pbe - ref_h2f.get("delta_e_pbe_kj_mol").as_f64()).abs() < 0.01);
    assert!((h2f_pbe0 - ref_h2f.get("delta_e_pbe0_kj_mol").as_f64()).abs() < 0.01);
    assert!((rwgs_pbe - ref_rwgs.get("delta_e_pbe_kj_mol").as_f64()).abs() < 0.01);
    assert!((rwgs_pbe0 - ref_rwgs.get("delta_e_pbe0_kj_mol").as_f64()).abs() < 0.01);
    // H2 + F -> HF + H is strongly exothermic (~-135 kJ/mol exp); HF misses correlation dramatically vs PBE/PBE0!
    assert!(h2f_pbe < -100.0 && h2f_pbe0 < -100.0);
    assert!((h2f_hf - h2f_pbe0).abs() > 30.0, "expected huge correlation shift on H2+F");

    // 2. Clean-room Grimme DFT-D3(BJ) parity against pinned H2O dimer reference (< 1e-14).
    let gf_pack = load_oracle("grad_freq_ref.json");
    let d3_ref = gf_pack.get("d3bj_water_dimer");
    let dimer_atoms = parse_geom(d3_ref.get("geometry_bohr").as_arr());
    let rv = d3_ref.get("reference_values");
    let tbl_pbe = D3BjTable::default_h_ar(D3BjDamping::PBE);
    let r_dim = compute_d3bj(&dimer_atoms, &tbl_pbe).unwrap();
    let r_m1 = compute_d3bj(&dimer_atoms[..3], &tbl_pbe).unwrap();
    let r_m2 = compute_d3bj(&dimer_atoms[3..], &tbl_pbe).unwrap();
    let e_int = r_dim.e_disp_eh - r_m1.e_disp_eh - r_m2.e_disp_eh;

    let d3_e_err = (r_dim.e_disp_eh - rv.get("e_disp_dimer_eh").as_f64()).abs();
    let d3_int_err = (e_int - rv.get("e_disp_interaction_eh").as_f64()).abs();
    assert!(d3_e_err < 1.0e-14, "D3 dimer energy err = {d3_e_err:.3e}");
    assert!(d3_int_err < 1.0e-14, "D3 interaction err = {d3_int_err:.3e}");
    assert!(e_int < 0.0, "D3 dispersion binding must be attractive");

    let ref_cn = rv.get("coordination_numbers").as_arr();
    for (i, &c) in r_dim.coordination_numbers.iter().enumerate() {
        assert!((c - ref_cn[i].as_f64()).abs() < 1.0e-14);
    }
    let ref_grad = rv.get("gradient_eh_per_bohr").as_arr();
    let mut max_g_ref_err = 0.0_f64;
    for (i, g) in r_dim.gradient_eh_per_bohr.iter().enumerate() {
        let rg = ref_grad[i].as_arr();
        for k in 0..3 {
            max_g_ref_err = max_g_ref_err.max((g[k] - rg[k].as_f64()).abs());
        }
    }
    assert!(max_g_ref_err < 1.0e-14, "D3 grad ref err = {max_g_ref_err:.3e}");

    // Analytic vs central FD gradient on CH3Cl (exercises H..Ar combining fallback + PBE0 damping!).
    let ch3cl = vec![
        (6u8, [0.0, 0.0, -2.14]),
        (17u8, [0.0, 0.0, 1.23]),
        (1u8, [1.94, 0.0, -2.79]),
        (1u8, [-0.97, 1.68008928, -2.79]),
        (1u8, [-0.97, -1.68008928, -2.79]),
    ];
    let tbl_pbe0 = D3BjTable::default_h_ar(D3BjDamping::PBE0);
    let g_cl = compute_d3bj(&ch3cl, &tbl_pbe0).unwrap();
    let h_fd = 1.0e-6;
    let mut max_cl_fd = 0.0_f64;
    for i in 0..ch3cl.len() {
        for k in 0..3 {
            let mut ap = ch3cl.clone();
            let mut am = ch3cl.clone();
            ap[i].1[k] += h_fd;
            am[i].1[k] -= h_fd;
            let fd = (compute_d3bj(&ap, &tbl_pbe0).unwrap().e_disp_eh
                - compute_d3bj(&am, &tbl_pbe0).unwrap().e_disp_eh)
                / (2.0 * h_fd);
            max_cl_fd = max_cl_fd.max((g_cl.gradient_eh_per_bohr[i][k] - fd).abs());
        }
    }
    assert!(max_cl_fd < 1.0e-10, "CH3Cl PBE0-D3(BJ) FD err = {max_cl_fd:.3e}");

    // End-to-end PBE-D3(BJ)/def2-SVP water-dimer binding sanity (Coarse grid for speed).
    let b_dim = build_molecular_basis(BasisName::Def2Svp, None, &dimer_atoms).unwrap();
    let b_m1 = build_molecular_basis(BasisName::Def2Svp, None, &dimer_atoms[..3]).unwrap();
    let b_m2 = build_molecular_basis(BasisName::Def2Svp, None, &dimer_atoms[3..]).unwrap();
    let mut dcfg = DftConfig::rks(XcFunctional::Pbe, 0);
    dcfg.grid_preset = GridPreset::Coarse;
    dcfg.d3bj = true;
    dcfg.n_threads = 4;
    let res_d = run_dft(&b_dim, &dimer_atoms, &dcfg).unwrap();
    let res_a = run_dft(&b_m1, &dimer_atoms[..3], &dcfg).unwrap();
    let res_b = run_dft(&b_m2, &dimer_atoms[3..], &dcfg).unwrap();
    let bind_no_d3_kj = (res_d.e_no_disp_eh - res_a.e_no_disp_eh - res_b.e_no_disp_eh) * HARTREE_TO_KJ_MOL;
    let bind_d3_kj = (res_d.total_energy_eh - res_a.total_energy_eh - res_b.total_energy_eh) * HARTREE_TO_KJ_MOL;
    assert!(bind_d3_kj < bind_no_d3_kj && bind_d3_kj < -15.0 && bind_d3_kj > -60.0);
    assert!(res_d.convention.method_string.starts_with("PBE-D3(BJ)/"));

    // Planted negative: D3(BJ) on SVWN5 refused cleanly.
    let mut bad = DftConfig::rks(XcFunctional::Svwn5, 0);
    bad.d3bj = true;
    assert_eq!(run_dft(&b_m1, &dimer_atoms[..3], &bad).unwrap_err().code, "FCHEM-CLM-OUT-OF-REGIME");

    println!("__FW54_06_RXN_D3_JSON_BEGIN__");
    println!(
        "{{\"reactions\":{{\"h2_plus_f_kj_mol\":{{\"hf\":{h2f_hf:.4},\"svwn5\":{h2f_svwn:.4},\"pbe\":{h2f_pbe:.4},\"pbe0\":{h2f_pbe0:.4},\"pyscf_pbe\":{:.4},\"pyscf_pbe0\":{:.4}}},\"rwgs_kj_mol\":{{\"hf\":{rwgs_hf:.4},\"svwn5\":{rwgs_svwn:.4},\"pbe\":{rwgs_pbe:.4},\"pbe0\":{rwgs_pbe0:.4},\"pyscf_pbe\":{:.4},\"pyscf_pbe0\":{:.4}}}}},\"d3bj_water_dimer\":{{\"e_disp_dimer_eh\":{:.15},\"e_disp_interaction_kj_mol\":{:.6},\"err_dimer_eh\":{d3_e_err:.3e},\"err_interaction_eh\":{d3_int_err:.3e},\"max_grad_err_eh_bohr\":{max_g_ref_err:.3e},\"ch3cl_pbe0_fd_err\":{max_cl_fd:.3e},\"pbe_bind_no_d3_kj_mol\":{bind_no_d3_kj:.4},\"pbe_bind_with_d3_kj_mol\":{bind_d3_kj:.4}}}}}",
        ref_h2f.get("delta_e_pbe_kj_mol").as_f64(),
        ref_h2f.get("delta_e_pbe0_kj_mol").as_f64(),
        ref_rwgs.get("delta_e_pbe_kj_mol").as_f64(),
        ref_rwgs.get("delta_e_pbe0_kj_mol").as_f64(),
        r_dim.e_disp_eh,
        e_int * HARTREE_TO_KJ_MOL,
    );
    println!("__FW54_06_RXN_D3_JSON_END__");
}
