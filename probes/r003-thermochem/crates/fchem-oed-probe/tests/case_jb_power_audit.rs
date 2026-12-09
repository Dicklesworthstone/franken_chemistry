#![forbid(unsafe_code)]
//! `FW-53.04` Case Study A: Flagship J-B soft-touch electronics coating stickiness mechanism
//! discrimination (3 competing mechanisms + 300-trial synthetic Monte-Carlo power audit).
//!
//! EPISTEMIC NOTICE: Strictly **SYNTHETIC** power study (`claim_class = "Estimated"`,
//! `admitted = false`, `writes_to_chemdb = false`, `synthetic_data = true`). Anchored to
//! `10.3390/polym13081255` `L2` baseline coating constants (`E'r = 2.0 MPa`, `T_alpha = 7 C`,
//! `GC = 96%`). Never presented as measured field durability evidence; multi-year service-life
//! claims remain refused via `FCHEM-DUR-SERVICE-LIFE`.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use fchem_oed_probe::eig::{
    BatchConfig, CrnQmcBank, DesignMechanism, DiscreteCandidate, NullBaselineConfig,
    ObservabilityThresholds, compute_eig, select_discrete_experiment, select_greedy_batch,
};
use fchem_oed_probe::{
    ALL_MODELS_MISSPECIFIED_FLAG, CandidateMechanism, ClaimClass, EvidenceMethod, NoiseChannel,
    NoiseFamily, Observation, OedRefusal, PROVENANCE_TAG, ParameterPrior, PriorKind,
    ReplicateBlock, SequentialBayesState, SplitMix64, StoppingRule, Verdict,
    build_prior_quadrature_grid, compare_mechanisms, compute_proper_scores,
};

/// Ideal gas constant [kJ / (mol * K)].
const R_KJ_MOL_K: f64 = 8.314_462_618e-3;
/// Reference accelerated-aging temperature `60 C` [K].
const T_REF_K: f64 = 333.15;

/// `L2` baseline soft-touch coating parameters (`10.3390/polym13081255`, `Estimated` anchor).
const L2_E_PRIME_0_MPA: f64 = 2.0;
const L2_GEL_CONTENT_0_PCT: f64 = 96.0;

/// Realistic laboratory repeatability standard deviations (NEVER artificially shrunk!):
/// - DMA `E'(32 C)`: ±5% of 2.0 MPa = 0.10 MPa
/// - Solvent-extracted gel content `GC%`: ±1.0 percentage point
/// - Surface-wipe / gravimetric mass loss `Δm%`: ±0.2 percentage point
const SIGMA_DMA_MPA: f64 = 0.10;
const SIGMA_GEL_PCT: f64 = 1.0;
const SIGMA_MASS_PCT: f64 = 0.20;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Assay {
    DmaEPrimeMpa,
    GelContentPct,
    MassLossPct,
}

impl Assay {
    const fn sigma(self) -> f64 {
        match self {
            Self::DmaEPrimeMpa => SIGMA_DMA_MPA,
            Self::GelContentPct => SIGMA_GEL_PCT,
            Self::MassLossPct => SIGMA_MASS_PCT,
        }
    }

    const fn unit(self) -> &'static str {
        match self {
            Self::DmaEPrimeMpa => "MPa",
            Self::GelContentPct | Self::MassLossPct => "%",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::DmaEPrimeMpa => "E_prime_32C",
            Self::GelContentPct => "GC_pct",
            Self::MassLossPct => "dm_pct",
        }
    }

    const fn code(self) -> f64 {
        match self {
            Self::DmaEPrimeMpa => 0.0,
            Self::GelContentPct => 1.0,
            Self::MassLossPct => 2.0,
        }
    }

    fn from_code(c: f64) -> Self {
        match c.round() as i32 {
            0 => Self::DmaEPrimeMpa,
            1 => Self::GelContentPct,
            _ => Self::MassLossPct,
        }
    }
}

#[derive(Clone, Debug)]
struct JbProtocol {
    id: String,
    temp_c: f64,
    rh_frac: f64,
    uv_norm: f64,
    t_days: f64,
    assay: Assay,
    cost: f64,
}

impl JbProtocol {
    fn is_dark(&self) -> bool {
        self.uv_norm == 0.0
    }

    fn design_vec(&self) -> Vec<f64> {
        vec![
            self.temp_c,
            self.rh_frac,
            self.uv_norm,
            self.t_days,
            self.assay.code(),
        ]
    }
}

const MECH_IDS: [&str; 3] = ["M_hyd", "M_mig", "M_uv"];

/// Mechanistic forward prediction `y(mech, k, [T_C, RH, UV, t_days, assay_code])`.
fn predict_jb(mech_id: &str, k: f64, d: &[f64]) -> f64 {
    let temp_k = d[0] + 273.15;
    let rh = d[1].clamp(0.0, 1.0);
    let uv = d[2].max(0.0);
    let t_days = d[3].max(0.0);
    let assay = Assay::from_code(d[4]);
    let inv_dt = (1.0 / temp_k) - (1.0 / T_REF_K);

    match mech_id {
        // M_hyd: RH-activated Arrhenius random ester hydrolysis scission.
        // Dry control is flat (rh == 0 -> xi == 0). GC% drops via Charlesby-Pinner scaling.
        "M_hyd" => {
            let ea = 68.0;
            let rh_fac = if rh > 0.0 {
                (rh / 0.85).powf(1.3)
            } else {
                0.0
            };
            let xi = k * (-ea / R_KJ_MOL_K * inv_dt).exp() * rh_fac * (t_days / 28.0);
            match assay {
                Assay::DmaEPrimeMpa => L2_E_PRIME_0_MPA * (-0.90 * xi).exp(),
                Assay::GelContentPct => L2_GEL_CONTENT_0_PCT / (1.0 + 0.55 * xi).powf(0.85),
                Assay::MassLossPct => 0.10 * xi,
            }
        }
        // M_mig: Fickian sqrt(t) plasticizer/oligomer exudation & surface bloom.
        // Proceeds even dry & dark; covalent network intact (GC% stays constant at 96%!).
        "M_mig" => {
            let ea = 42.0;
            let xi =
                k * (-ea / R_KJ_MOL_K * inv_dt).exp() * (1.0 + 0.12 * rh) * (t_days / 28.0).sqrt();
            match assay {
                Assay::DmaEPrimeMpa => L2_E_PRIME_0_MPA * (-0.90 * xi).exp(),
                Assay::GelContentPct => L2_GEL_CONTENT_0_PCT,
                Assay::MassLossPct => 3.20 * xi,
            }
        }
        // M_uv: Photo-oxidative UV chain scission. Dark control is flat (uv == 0 -> xi == 0).
        "M_uv" => {
            let ea = 28.0;
            let xi = k
                * uv
                * (-ea / R_KJ_MOL_K * inv_dt).exp()
                * (1.0 + 0.10 * rh)
                * (t_days / 28.0).powf(1.20);
            match assay {
                Assay::DmaEPrimeMpa => L2_E_PRIME_0_MPA * (-0.90 * xi).exp(),
                Assay::GelContentPct => L2_GEL_CONTENT_0_PCT / (1.0 + 0.50 * xi).powf(0.85),
                Assay::MassLossPct => 0.90 * xi,
            }
        }
        other => panic!("unknown J-B mechanism '{other}'"),
    }
}

fn jb_rate_prior() -> ParameterPrior {
    ParameterPrior::new(
        "k_eff",
        "1",
        PriorKind::LogUniform {
            low: 0.35,
            high: 0.95,
        },
    )
}

fn build_jb_protocol_pool() -> Vec<JbProtocol> {
    let conditions = [
        ("dry_dark_60C_28d", 60.0, 0.0, 0.0, 28.0, 1.0),
        ("humid_dark_60C_28d", 60.0, 0.85, 0.0, 28.0, 1.0),
        ("dry_uv_60C_28d", 60.0, 0.0, 1.0, 28.0, 1.0),
        ("humid_uv_60C_28d", 60.0, 0.85, 1.0, 28.0, 1.15),
        ("humid_dark_40C_14d", 40.0, 0.70, 0.0, 14.0, 0.95),
        ("ambient_dark_25C_7d", 25.0, 0.30, 0.0, 7.0, 0.90),
    ];
    let assays = [Assay::DmaEPrimeMpa, Assay::GelContentPct, Assay::MassLossPct];
    let mut pool = Vec::new();
    for (cname, tc, rh, uv, days, cost) in conditions {
        for assay in assays {
            pool.push(JbProtocol {
                id: format!("{cname}__{}", assay.label()),
                temp_c: tc,
                rh_frac: rh,
                uv_norm: uv,
                t_days: days,
                assay,
                cost,
            });
        }
    }
    pool
}

/// Guard flagging design spaces that omit every dark control (`FCHEM-DUR-NO-DARK-CONTROL`).
fn check_dark_control_present(pool: &[JbProtocol]) -> Result<(), OedRefusal> {
    if pool.iter().any(JbProtocol::is_dark) {
        Ok(())
    } else {
        Err(OedRefusal::new(
            "FCHEM-DUR-NO-DARK-CONTROL",
            "J-B degradation design space omits all dark controls (UV == 0)",
            "Include at least one dark control protocol to isolate photo-oxidative UV scission from thermal/hydrolytic aging.",
            None,
        ))
    }
}

/// Guard refusing multi-year field service-life claims (`FCHEM-DUR-SERVICE-LIFE`).
fn check_service_life_scope(horizon_years: f64) -> Result<(), OedRefusal> {
    if horizon_years > 0.25 {
        Err(OedRefusal::new(
            "FCHEM-DUR-SERVICE-LIFE",
            format!("requested {horizon_years:.2}-year service-life extrapolation exceeds accelerated-aging synthetic mechanism audit scope"),
            "Run independent anchored multi-year field correlation packs before claiming service life.",
            None,
        ))
    } else {
        Ok(())
    }
}

/// Compute paired normal z-statistic `(mean(a - b)) / (sd(a - b) / sqrt(n))` (`b` lower = better).
fn paired_z_stat(worse_scores: &[f64], better_scores: &[f64]) -> f64 {
    let n = worse_scores.len() as f64;
    let diffs: Vec<f64> = worse_scores
        .iter()
        .zip(better_scores.iter())
        .map(|(&w, &b)| w - b)
        .collect();
    let mean = diffs.iter().sum::<f64>() / n;
    let var = diffs.iter().map(|&d| (d - mean) * (d - mean)).sum::<f64>() / (n - 1.0);
    mean / (var.sqrt() / n.sqrt()).max(1.0e-15)
}

#[test]
fn fw53_04_jb_mechanisms_forward_signatures_and_planted_foils() {
    let k = 0.60;
    // 1. Distinct forward signatures across (RH, UV) axes on (E', GC%, Δm%).
    let d_dry_dark_gc = [60.0, 0.0, 0.0, 28.0, Assay::GelContentPct.code()];
    let d_hum_dark_gc = [60.0, 0.85, 0.0, 28.0, Assay::GelContentPct.code()];
    let d_dry_uv_gc = [60.0, 0.0, 1.0, 28.0, Assay::GelContentPct.code()];
    let d_dry_dark_dm = [60.0, 0.0, 0.0, 28.0, Assay::MassLossPct.code()];

    // Hydrolysis: flat dry-dark, large GC% drop under humid-dark, flat dry-UV.
    assert!((predict_jb("M_hyd", k, &d_dry_dark_gc) - L2_GEL_CONTENT_0_PCT).abs() < 1e-12);
    assert!(L2_GEL_CONTENT_0_PCT - predict_jb("M_hyd", k, &d_hum_dark_gc) > 15.0);
    assert!((predict_jb("M_hyd", k, &d_dry_uv_gc) - L2_GEL_CONTENT_0_PCT).abs() < 1e-12);

    // Migration: GC% strictly constant everywhere, large Δm% wipe loss even dry-dark!
    assert!((predict_jb("M_mig", k, &d_hum_dark_gc) - L2_GEL_CONTENT_0_PCT).abs() < 1e-12);
    assert!((predict_jb("M_mig", k, &d_dry_uv_gc) - L2_GEL_CONTENT_0_PCT).abs() < 1e-12);
    assert!(predict_jb("M_mig", k, &d_dry_dark_dm) > 1.5);

    // UV oxidation: flat in ALL dark controls, large GC% drop under UV!
    assert!((predict_jb("M_uv", k, &d_hum_dark_gc) - L2_GEL_CONTENT_0_PCT).abs() < 1e-12);
    assert!(L2_GEL_CONTENT_0_PCT - predict_jb("M_uv", k, &d_dry_uv_gc) > 14.0);

    // 2. Dark-control emergence in greedy q=3 batch selection over full protocol pool.
    let pool = build_jb_protocol_pool();
    assert!(check_dark_control_present(&pool).is_ok());
    let uv_only: Vec<JbProtocol> = pool.iter().filter(|p| !p.is_dark()).cloned().collect();
    assert_eq!(
        check_dark_control_present(&uv_only).unwrap_err().code,
        "FCHEM-DUR-NO-DARK-CONTROL"
    );
    assert_eq!(
        check_service_life_scope(5.0).unwrap_err().code,
        "FCHEM-DUR-SERVICE-LIFE"
    );

    let p_grid = build_prior_quadrature_grid(&[jb_rate_prior()], 9).unwrap();
    let d_mechs: Vec<DesignMechanism<'_>> = MECH_IDS
        .iter()
        .map(|&id| {
            DesignMechanism::from_grid(id, 1.0 / 3.0, p_grid.clone(), move |th, d| {
                Ok(vec![predict_jb(id, th[0], d)])
            })
            .unwrap()
        })
        .collect();
    let cands: Vec<DiscreteCandidate> = pool
        .iter()
        .map(|p| DiscreteCandidate {
            id: p.id.clone(),
            design: p.design_vec(),
            cost: p.cost,
            obs_sigma: vec![p.assay.sigma()],
            loq: None,
        })
        .collect();
    let bank = CrnQmcBank::new(5304, 1, 64, 24).unwrap();
    let batch = select_greedy_batch(
        &d_mechs,
        &cands,
        BatchConfig {
            q_batch: 3,
            n_fantasies: 64,
            seed: 5304,
        },
        &bank,
        Some(&NullBaselineConfig::default()),
        ObservabilityThresholds::default(),
    )
    .expect("J-B q=3 batch selection");
    let chosen_protos: Vec<&JbProtocol> = batch
        .steps
        .iter()
        .map(|s| pool.iter().find(|p| p.id == s.candidate_id).unwrap())
        .collect();
    let has_dark = chosen_protos.iter().any(|p| p.is_dark());
    let has_rh_or_uv_contrast = chosen_protos.iter().any(|p| p.rh_frac > 0.5)
        && chosen_protos.iter().any(|p| p.uv_norm > 0.5 || p.rh_frac == 0.0);
    assert!(
        has_dark && has_rh_or_uv_contrast,
        "expected dark control + RH/UV contrast in q=3 batch, got {:?}",
        chosen_protos.iter().map(|p| p.id.as_str()).collect::<Vec<_>>()
    );

    // 3. Planted foil 1 (G-DUR-01 / equal-G' single-assay foil):
    //    At (60 C, 85% RH, UV=1, 28 d) E'(32 C) alone with matched effective dose (all 3 predict
    //    identical E' softening!), selector MUST return FCHEM-GYM-UNOBSERVABLE!
    let foil_mechs = vec![
        DesignMechanism::point_mass("M_hyd", 1.0 / 3.0, |_| {
            Ok(vec![L2_E_PRIME_0_MPA * (-0.54_f64).exp()])
        }),
        DesignMechanism::point_mass("M_mig", 1.0 / 3.0, |_| {
            Ok(vec![L2_E_PRIME_0_MPA * (-0.54_f64).exp()])
        }),
        DesignMechanism::point_mass("M_uv", 1.0 / 3.0, |_| {
            Ok(vec![L2_E_PRIME_0_MPA * (-0.54_f64).exp()])
        }),
    ];
    let single_e_prime = vec![DiscreteCandidate {
        id: "single_point_E_prime_32C".to_owned(),
        design: vec![60.0, 0.85, 1.0, 28.0, Assay::DmaEPrimeMpa.code()],
        cost: 1.0,
        obs_sigma: vec![SIGMA_DMA_MPA],
        loq: None,
    }];
    let foil1_err = select_discrete_experiment(
        &foil_mechs,
        &single_e_prime,
        &bank,
        Some(&NullBaselineConfig::default()),
        ObservabilityThresholds::default(),
        None,
        5304,
    )
    .expect_err("equal-E' single-point foil must refuse FCHEM-GYM-UNOBSERVABLE");
    assert_eq!(foil1_err.code, "FCHEM-GYM-UNOBSERVABLE");

    // 4. Planted foil 2: 4th unmodeled mixed-mechanism trajectory (50% M_hyd + 50% M_uv):
    //    Produces LARGE GC% drop under BOTH humid-dark AND dry-UV simultaneously -> NO single
    //    candidate mechanism can explain both -> PPC flags FCHEM-DUR-MECHANISM-CHANGE!
    let foil_designs = vec![
        vec![60.0, 0.85, 0.0, 28.0, Assay::GelContentPct.code()],
        vec![60.0, 0.0, 1.0, 28.0, Assay::GelContentPct.code()],
        vec![60.0, 0.0, 0.0, 28.0, Assay::MassLossPct.code()],
    ];
    let y_mixed: Vec<f64> = foil_designs
        .iter()
        .map(|d| 0.5 * predict_jb("M_hyd", 0.80, d) + 0.5 * predict_jb("M_uv", 0.80, d))
        .collect();
    let channels = vec![
        NoiseChannel {
            observable: "GC_pct".to_owned(),
            unit: "%".to_owned(),
            family: NoiseFamily::Gaussian,
            sigma_abs: SIGMA_GEL_PCT,
            sigma_rel: 0.0,
        },
        NoiseChannel {
            observable: "dm_pct".to_owned(),
            unit: "%".to_owned(),
            family: NoiseFamily::Gaussian,
            sigma_abs: SIGMA_MASS_PCT,
            sigma_rel: 0.0,
        },
    ];
    let blocks = vec![
        ReplicateBlock {
            block_id: "blk_hd".to_owned(),
            specimen_lot_id: "lot_hd".to_owned(),
            n_technical_replicates: 1,
            independent: true,
        },
        ReplicateBlock {
            block_id: "blk_duv".to_owned(),
            specimen_lot_id: "lot_duv".to_owned(),
            n_technical_replicates: 1,
            independent: true,
        },
        ReplicateBlock {
            block_id: "blk_dd".to_owned(),
            specimen_lot_id: "lot_dd".to_owned(),
            n_technical_replicates: 1,
            independent: true,
        },
    ];
    let obs = vec![
        Observation::uncensored(0, "blk_hd", y_mixed[0]),
        Observation::uncensored(0, "blk_duv", y_mixed[1]),
        Observation::uncensored(1, "blk_dd", y_mixed[2]),
    ];
    let mut cmp_mechs: Vec<CandidateMechanism<'_>> = MECH_IDS
        .iter()
        .map(|&id| {
            let fd = foil_designs.clone();
            CandidateMechanism {
                id: id.to_owned(),
                prior_weight: 1.0 / 3.0,
                priors: vec![jb_rate_prior()],
                method: EvidenceMethod::GaussLegendre { nodes_per_dim: 24 },
                predict: Box::new(move |th| {
                    Ok(fd.iter().map(|d| predict_jb(id, th[0], d)).collect())
                }),
            }
        })
        .collect();
    let rec = compare_mechanisms(&mut cmp_mechs, &channels, &blocks, &obs, StoppingRule::default(), 5304)
        .expect("mixed-mechanism PPC evaluation");
    assert!(rec.all_models_misspecified);
    assert!(rec.anomaly_flags.iter().any(|f| f == ALL_MODELS_MISSPECIFIED_FLAG));
    assert_eq!(rec.verdict, Verdict::Refused);
    assert_eq!(
        rec.refusal.as_ref().map(|r| r.code),
        Some("FCHEM-DUR-MECHANISM-CHANGE")
    );
    println!(
        "JB_FOILS_PASS batch_q3={:?} ({:.4} bits) foil1={} foil2={} (max_z={:.2})",
        chosen_protos.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(),
        batch.cumulative_eig_bits,
        foil1_err.code,
        rec.refusal.as_ref().unwrap().code,
        rec.hypotheses
            .values()
            .map(|h| h.ppc.max_abs_z)
            .fold(f64::INFINITY, f64::min),
    );
}

#[test]
fn fw53_04_jb_300_trial_power_audit_vs_null0_and_null1() {
    let pool = build_jb_protocol_pool();
    let n_pool = pool.len();
    let n_per_mech = 100usize;
    let total_trials = n_per_mech * MECH_IDS.len();
    let budget = 3usize;
    let bf_thresh = 10.0_f64;

    let prior = [jb_rate_prior()];
    let gh_bank = CrnQmcBank::new(530_401, 1, 32, 16).unwrap();

    // NULL-1 fixed single-T humid-aging heuristic (only monitors DMA E' under humid/ambient aging!).
    let null1_indices: Vec<usize> = [
        "humid_dark_60C_28d__E_prime_32C",
        "humid_dark_40C_14d__E_prime_32C",
        "ambient_dark_25C_7d__E_prime_32C",
    ]
    .iter()
    .map(|name| pool.iter().position(|p| p.id == *name).unwrap())
    .collect();

    let spec = [
        ("M_hyd", 1.0 / 3.0, prior.as_slice(), 12usize),
        ("M_mig", 1.0 / 3.0, prior.as_slice(), 12usize),
        ("M_uv", 1.0 / 3.0, prior.as_slice(), 12usize),
    ];

    let base_state = SequentialBayesState::from_priors(&spec).unwrap();

    let mut rng = SplitMix64::new(20_265_304);
    let mut conf_eig = [[0usize; 4]; 3]; // cols: M_hyd, M_mig, M_uv, Indeterminate
    let mut conf_n0 = [[0usize; 4]; 3];
    let mut conf_n1 = [[0usize; 4]; 3];
    let mut log_eig = Vec::with_capacity(total_trials);
    let mut log_n0 = Vec::with_capacity(total_trials);
    let mut log_n1 = Vec::with_capacity(total_trials);
    let mut brier_eig = Vec::with_capacity(total_trials);
    let mut brier_n0 = Vec::with_capacity(total_trials);
    let mut brier_n1 = Vec::with_capacity(total_trials);
    let mut proto_freq: BTreeMap<String, usize> = BTreeMap::new();
    let mut dark_included_count = 0usize;
    let mut contrast_included_count = 0usize;
    let mut dark_omitted_while_undecided = 0usize;

    let classify_bf = |pw: &BTreeMap<String, f64>| -> usize {
        let mut pairs: Vec<(usize, f64)> = MECH_IDS
            .iter()
            .enumerate()
            .map(|(i, &id)| (i, pw[id]))
            .collect();
        pairs.sort_by(|a, b| b.1.total_cmp(&a.1));
        if pairs[1].1 <= 0.0 || (pairs[0].1 / pairs[1].1) >= bf_thresh {
            pairs[0].0
        } else {
            3 // Indeterminate
        }
    };

    let update_one = |st: &mut SequentialBayesState, proto_idx: usize, y_obs: f64| {
        let sig = pool[proto_idx].assay.sigma();
        let ch = NoiseChannel {
            observable: pool[proto_idx].assay.label().to_owned(),
            unit: pool[proto_idx].assay.unit().to_owned(),
            family: NoiseFamily::Gaussian,
            sigma_abs: sig,
            sigma_rel: 0.0,
        };
        let obs = Observation::uncensored(0, "b", y_obs);
        let d = pool[proto_idx].design_vec();
        st.update_batch(|mid, th| ch.log_likelihood(&obs, predict_jb(mid, th[0], &d)))
            .unwrap();
    };

    for (true_mi, &true_id) in MECH_IDS.iter().enumerate() {
        for _rep in 0..n_per_mech {
            // Sample true rate parameter k_true ~ LogUniform(0.35, 0.95).
            let lo = 0.35_f64.ln();
            let hi = 0.95_f64.ln();
            let k_true = (lo + (hi - lo) * rng.next_open01()).exp();

            // Pre-draw independent Gaussian noise for every protocol so all 3 strategies see the
            // exact same synthetic world (CRN paired comparison!).
            let y_world: Vec<f64> = pool
                .iter()
                .map(|p| predict_jb(true_id, k_true, &p.design_vec()) + p.assay.sigma() * rng.next_normal())
                .collect();

            // --- Strategy 1: Sequential EIG ---
            let mut st_eig = base_state.clone();
            let mut picked_eig = Vec::with_capacity(budget);
            for _step in 0..budget {
                let pw = st_eig.posterior_weights();
                let mut cur_mechs = Vec::with_capacity(3);
                for &mid in &MECH_IDS {
                    let g = st_eig.grids[mid].clone();
                    cur_mechs.push(
                        DesignMechanism::from_grid(mid, pw[mid].max(1.0e-12), g, move |th, d| {
                            Ok(vec![predict_jb(mid, th[0], d)])
                        })
                        .unwrap(),
                    );
                }
                let mut best_pi = 0usize;
                let mut best_score = -1.0_f64;
                for (pi, proto) in pool.iter().enumerate() {
                    if picked_eig.contains(&pi) {
                        continue;
                    }
                    let ev = compute_eig(
                        &cur_mechs,
                        &proto.design_vec(),
                        &[proto.assay.sigma()],
                        None,
                        &gh_bank,
                    )
                    .unwrap();
                    let sc = ev.eig_bits / proto.cost;
                    if sc > best_score {
                        best_score = sc;
                        best_pi = pi;
                    }
                }
                picked_eig.push(best_pi);
                *proto_freq.entry(pool[best_pi].id.clone()).or_insert(0) += 1;
                update_one(&mut st_eig, best_pi, y_world[best_pi]);
            }
            if picked_eig.iter().any(|&i| pool[i].is_dark()) {
                dark_included_count += 1;
            } else if classify_bf(&st_eig.posterior_weights()) == 3 {
                dark_omitted_while_undecided += 1;
            }
            if picked_eig.iter().any(|&i| pool[i].rh_frac > 0.5)
                && picked_eig.iter().any(|&i| pool[i].uv_norm > 0.5 || pool[i].rh_frac == 0.0)
            {
                contrast_included_count += 1;
            }
            let pw_eig = st_eig.posterior_weights();
            conf_eig[true_mi][classify_bf(&pw_eig)] += 1;
            let sc_eig = compute_proper_scores(&pw_eig, true_id).unwrap();
            log_eig.push(sc_eig.log_score);
            brier_eig.push(sc_eig.brier_score);

            // --- Strategy 2: NULL-0 seeded uniform random distinct 3-protocol subset ---
            let mut perm: Vec<usize> = (0..n_pool).collect();
            for i in 0..budget {
                let j = i + ((rng.next_u64() as usize) % (n_pool - i));
                perm.swap(i, j);
            }
            let mut st_n0 = base_state.clone();
            for &pi in &perm[..budget] {
                update_one(&mut st_n0, pi, y_world[pi]);
            }
            let pw_n0 = st_n0.posterior_weights();
            conf_n0[true_mi][classify_bf(&pw_n0)] += 1;
            let sc_n0 = compute_proper_scores(&pw_n0, true_id).unwrap();
            log_n0.push(sc_n0.log_score);
            brier_n0.push(sc_n0.brier_score);

            // --- Strategy 3: NULL-1 fixed single-T/humid DMA E' heuristic ---
            let mut st_n1 = base_state.clone();
            for &pi in &null1_indices {
                update_one(&mut st_n1, pi, y_world[pi]);
            }
            let pw_n1 = st_n1.posterior_weights();
            conf_n1[true_mi][classify_bf(&pw_n1)] += 1;
            let sc_n1 = compute_proper_scores(&pw_n1, true_id).unwrap();
            log_n1.push(sc_n1.log_score);
            brier_n1.push(sc_n1.brier_score);
        }
    }

    let summarize = |cm: &[[usize; 4]; 3]| -> (f64, f64, f64) {
        let mut correct = 0usize;
        let mut wrong_conf = 0usize;
        let mut indet = 0usize;
        for (r, row) in cm.iter().enumerate() {
            correct += row[r];
            for (c, &cnt) in row.iter().enumerate().take(3) {
                if c != r {
                    wrong_conf += cnt;
                }
            }
            indet += row[3];
        }
        let tot = total_trials as f64;
        (correct as f64 / tot, wrong_conf as f64 / tot, indet as f64 / tot)
    };
    let (pow_eig, fp_eig, ind_eig) = summarize(&conf_eig);
    let (pow_n0, fp_n0, ind_n0) = summarize(&conf_n0);
    let (pow_n1, fp_n1, ind_n1) = summarize(&conf_n1);

    let mean = |v: &[f64]| v.iter().sum::<f64>() / (v.len() as f64);
    let ml_eig = mean(&log_eig);
    let ml_n0 = mean(&log_n0);
    let ml_n1 = mean(&log_n1);
    let mb_eig = mean(&brier_eig);
    let mb_n0 = mean(&brier_n0);
    let mb_n1 = mean(&brier_n1);

    // Paired z-statistics (> 2.576 implies two-sided p < 0.01!).
    let z_log_vs_n0 = paired_z_stat(&log_n0, &log_eig);
    let z_log_vs_n1 = paired_z_stat(&log_n1, &log_eig);
    let z_brier_vs_n0 = paired_z_stat(&brier_n0, &brier_eig);
    let z_brier_vs_n1 = paired_z_stat(&brier_n1, &brier_eig);

    assert!(pow_eig >= 0.90, "EIG power {pow_eig:.4} < 0.90");
    assert!(fp_eig <= 0.05, "EIG FP rate {fp_eig:.4} > 0.05");
    assert!(z_log_vs_n0 > 2.576, "z_log_vs_n0={z_log_vs_n0:.2} <= 2.576");
    assert!(z_log_vs_n1 > 2.576, "z_log_vs_n1={z_log_vs_n1:.2} <= 2.576");
    assert!(z_brier_vs_n0 > 2.576, "z_brier_vs_n0={z_brier_vs_n0:.2} <= 2.576");
    assert!(z_brier_vs_n1 > 2.576, "z_brier_vs_n1={z_brier_vs_n1:.2} <= 2.576");
    assert!(
        dark_included_count >= (total_trials * 9) / 10,
        "dark control rate {dark_included_count}/{total_trials} < 90%"
    );
    assert_eq!(
        dark_omitted_while_undecided, 0,
        "EIG omitted dark control while still undecided on {dark_omitted_while_undecided} trials"
    );
    assert!(contrast_included_count >= (total_trials * 9) / 10);

    let mut freq_pairs: Vec<(&String, &usize)> = proto_freq.iter().collect();
    freq_pairs.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
    let freq_json: Vec<String> = freq_pairs
        .iter()
        .map(|(k, v)| format!("\"{k}\":{v}"))
        .collect();
    let cm_json = |cm: &[[usize; 4]; 3]| -> String {
        format!(
            "[[{},{},{},{}],[{},{},{},{}],[{},{},{},{}]]",
            cm[0][0], cm[0][1], cm[0][2], cm[0][3],
            cm[1][0], cm[1][1], cm[1][2], cm[1][3],
            cm[2][0], cm[2][1], cm[2][2], cm[2][3],
        )
    };
    let mut out = String::new();
    let _ = write!(
        out,
        "{{\"schema\":\"fchem.fw53.jb_discrimination_audit.v1\",\"fw_bead\":\"FW-53.04\",\"claim_class\":\"{}\",\"provenance\":\"{PROVENANCE_TAG}\",\"admitted\":false,\"writes_to_chemdb\":false,\"synthetic_data\":true,\"baseline_anchor\":\"10.3390/polym13081255 L2 (E_r=2.0 MPa, T_alpha=7C, GC=96%)\",\"realistic_noise_sigma\":{{\"dma_e_prime_mpa\":{SIGMA_DMA_MPA},\"gel_content_pct\":{SIGMA_GEL_PCT},\"mass_loss_pct\":{SIGMA_MASS_PCT}}},\"trials_per_mechanism\":{n_per_mech},\"total_trials\":{total_trials},\"budget_experiments\":{budget},\"bf_threshold\":{bf_thresh},\"confusion_rows\":[\"M_hyd\",\"M_mig\",\"M_uv\"],\"confusion_cols\":[\"M_hyd\",\"M_mig\",\"M_uv\",\"Indeterminate\"],\"eig\":{{\"power\":{pow_eig:.6},\"fp_rate\":{fp_eig:.6},\"indeterminate_rate\":{ind_eig:.6},\"mean_log_score\":{ml_eig:.6},\"mean_brier_score\":{mb_eig:.6},\"confusion_matrix\":{},\"dark_control_trials\":{dark_included_count},\"dark_omitted_while_undecided\":{dark_omitted_while_undecided},\"contrast_pair_trials\":{contrast_included_count}}},\"null0_random\":{{\"power\":{pow_n0:.6},\"fp_rate\":{fp_n0:.6},\"indeterminate_rate\":{ind_n0:.6},\"mean_log_score\":{ml_n0:.6},\"mean_brier_score\":{mb_n0:.6},\"confusion_matrix\":{}}},\"null1_single_t_humid_eprime\":{{\"power\":{pow_n1:.6},\"fp_rate\":{fp_n1:.6},\"indeterminate_rate\":{ind_n1:.6},\"mean_log_score\":{ml_n1:.6},\"mean_brier_score\":{mb_n1:.6},\"confusion_matrix\":{}}},\"paired_z_stats\":{{\"log_vs_null0\":{z_log_vs_n0:.3},\"log_vs_null1\":{z_log_vs_n1:.3},\"brier_vs_null0\":{z_brier_vs_n0:.3},\"brier_vs_null1\":{z_brier_vs_n1:.3},\"p_lt_0_01_threshold_z\":2.576}},\"protocol_selection_counts\":{{{}}}}}",
        ClaimClass::Estimated.as_str(),
        cm_json(&conf_eig),
        cm_json(&conf_n0),
        cm_json(&conf_n1),
        freq_json.join(","),
    );
    println!("===JB_AUDIT_JSON_BEGIN===\n{out}\n===JB_AUDIT_JSON_END===");
}
