//! End-to-end virtual chemistry experiment on FrankenSim Tier-B physics (`probes/r002-tierb`).
//!
//! Combines:
//! 1. Exact rational conserved-mass & latent-budget checks (`fchem-elements` / `fchem-formulation`).
//! 2. Exact sharp-plateau sensible-matrix + PCM constitutive laws (`fs-material::phase::composite::PcmComposite`
//!    and `fs-material::thermal::solid::PureSolidThermalLaw`, exact `dT/dH = 0` latent plateau, zero smoothing).
//! 3. Conservative implicit finite-volume 1-D transient enthalpy conduction with contact resistance,
//!    joule-level energy audit, and 2nd-law entropy production audit (`fs-thermal::enthalpy::conduction::implicit`).
//! 4. Deterministic Bayesian optimization over the live implicit PDE (`fs-bo::minimize`, Matérn-5/2 GP + QMC
//!    Sobol + Expected Improvement).
//! 5. Verified CC-BY-4.0 literature parameters (Crossref-checked; NOT written to `data/chemdb/`):
//!    - `10.3390/ma11101896` (`PMC6212961`, Crossref BLAKE3 `f82452c3df8b583d...`): crude-glycerol PU foam +
//!      BASF Micronal DS 5008 X microencapsulated paraffin (`Tm = 26.16 °C`, `ΔH_m = 103.3891 J/g`).
//!    - `10.3390/polym13121987` (`PMC8235355`, Crossref BLAKE3 `8facdaaad63dfb9c...`): recycled LLDPE + 30 wt%
//!      paraffin wax foams (`P1, P05, PW1, PW05`, self-consistent `ρ, λ, α, c_p` + fresh & post-leakage DSC).
//!
//! EPISTEMIC STATUS: Every numeric output is strictly `Estimated` (`admitted: false`, `grants: []`).
//! Run ONLY from inside `probes/r002-tierb/` so Cargo reads `.cargo/config.toml` (`FRANKENSIM_DEPGRAPH_SALT`).

#![forbid(unsafe_code)]

use fchem_elements::Rational;
use fs_blake3::{ContentHash, DomainHasher};
use fs_bo::{BoConfig, Matern, minimize};
use fs_material::phase::composite::PcmComposite;
use fs_material::phase::{EnthalpyPhaseKnot, EquilibriumEnthalpyPhaseCurve, SolidLiquidPhase};
use fs_material::thermal::solid::PureSolidThermalLaw;
use fs_thermal::enthalpy::conduction::implicit::{
    ImplicitConductionChain, ImplicitConductionControls, ImplicitConductionLaw,
    ImplicitConductionObservables, ImplicitConductionState, ImplicitConductionWorkspace,
};
use fs_thermal::enthalpy::conduction::{
    ConductionObserver, ConductiveLink, ConductiveReservoir, ConductivityLaw,
};
use fs_thermal::enthalpy::{
    Boundary, CellGeometry, CellId, DepositedCell, DepositionBudget, DepositionError,
    DepositionSimulation, Event, MaterialId, Reservoir, StepConfig, ThermalLaw, ThermalLink,
    TimedEvent,
};

const T_MIN_K: f64 = 250.0;
const T_MAX_K: f64 = 400.0;
const CELSIUS_ZERO_K: f64 = 273.15;

// Verified CC-BY-4.0 pure Micronal DS 5008 X enthalpy from 10.3390/ma11101896 Table 2.
const MICRONAL_DH_J_G: &str = "103.3891";

#[derive(Clone, Copy)]
struct FoamSpec {
    id: &'static str,
    doi: &'static str,
    crossref_b3_prefix: &'static str,
    rho_kg_m3: f64,
    k_w_m_k: f64,
    cp_sens_j_kg_k: f64,
    alpha_tab_mm2_s: Option<f64>,
    w_pcm: f64,
    w_pcm_rat: &'static str,
    tm_c: Option<f64>,
    tc_c: Option<f64>,
    dh_comp_j_g: f64,
    dh_sd_j_g: Option<f64>,
    notes: &'static str,
}

const MA11101896_FOAMS: &[FoamSpec] = &[
    FoamSpec {
        id: "PUF",
        doi: "10.3390/ma11101896",
        crossref_b3_prefix: "f82452c3df8b583d",
        rho_kg_m3: 43.8,
        k_w_m_k: 0.035,
        cp_sens_j_kg_k: 833.0,
        alpha_tab_mm2_s: None,
        w_pcm: 0.0,
        w_pcm_rat: "0",
        tm_c: None,
        tc_c: None,
        dh_comp_j_g: 0.0,
        dh_sd_j_g: None,
        notes: "Neat crude-glycerol PU foam control (0 wt% PCM); cp=833 J/(kg K) in main text",
    },
    FoamSpec {
        id: "PUF-PCM2.5",
        doi: "10.3390/ma11101896",
        crossref_b3_prefix: "f82452c3df8b583d",
        rho_kg_m3: 81.8,
        k_w_m_k: 0.036,
        cp_sens_j_kg_k: 1226.5, // linear interp between PUF (833) and PUF-PCM5.0 (1620) — explicitly noted
        alpha_tab_mm2_s: None,
        w_pcm: 0.025,
        w_pcm_rat: "25/1000",
        tm_c: Some(25.31),
        tc_c: None,
        dh_comp_j_g: 2.5989,
        dh_sd_j_g: Some(0.1415),
        notes: "2.5 wt% Micronal DS 5008 X; Table 2 T2 peak; cp interpolated pending Table S1",
    },
    FoamSpec {
        id: "PUF-PCM5.0",
        doi: "10.3390/ma11101896",
        crossref_b3_prefix: "f82452c3df8b583d",
        rho_kg_m3: 91.9,
        k_w_m_k: 0.037,
        cp_sens_j_kg_k: 1620.0, // reported directly in main text
        alpha_tab_mm2_s: None,
        w_pcm: 0.051,
        w_pcm_rat: "51/1000",
        tm_c: Some(25.34),
        tc_c: None,
        dh_comp_j_g: 5.2420,
        dh_sd_j_g: Some(0.1266),
        notes: "5.0 wt% nominal (5.1±0.1% DSC) Micronal; cp=1620 J/(kg K) directly in main text",
    },
    FoamSpec {
        id: "PUF-PCM7.5",
        doi: "10.3390/ma11101896",
        crossref_b3_prefix: "f82452c3df8b583d",
        rho_kg_m3: 103.0,
        k_w_m_k: 0.038,
        cp_sens_j_kg_k: 1620.0, // conservative floor held at PUF-PCM5.0 pending Table S1
        alpha_tab_mm2_s: None,
        w_pcm: 0.074,
        w_pcm_rat: "74/1000",
        tm_c: Some(25.41),
        tc_c: None,
        dh_comp_j_g: 7.6177,
        dh_sd_j_g: Some(0.2090),
        notes: "7.5 wt% nominal (7.4±0.2% DSC) Micronal; cp held at 1620 floor pending Table S1",
    },
    FoamSpec {
        id: "PUF-PCM10.0",
        doi: "10.3390/ma11101896",
        crossref_b3_prefix: "f82452c3df8b583d",
        rho_kg_m3: 118.2,
        k_w_m_k: 0.039,
        cp_sens_j_kg_k: 1620.0, // conservative floor held at PUF-PCM5.0 pending Table S1
        alpha_tab_mm2_s: None,
        w_pcm: 0.100,
        w_pcm_rat: "100/1000",
        tm_c: Some(25.78),
        tc_c: None,
        dh_comp_j_g: 10.3811,
        dh_sd_j_g: Some(0.3448),
        notes: "10.0 wt% (10.0±0.3% DSC) Micronal; cp held at 1620 floor pending Table S1",
    },
    FoamSpec {
        id: "PUF-EG1.00-PCM5.0",
        doi: "10.3390/ma11101896",
        crossref_b3_prefix: "f82452c3df8b583d",
        rho_kg_m3: 115.4,
        k_w_m_k: 0.044,
        cp_sens_j_kg_k: 1620.0,
        alpha_tab_mm2_s: None,
        w_pcm: 0.050,
        w_pcm_rat: "50/1000",
        tm_c: Some(25.91),
        tc_c: None,
        dh_comp_j_g: 5.1499,
        dh_sd_j_g: Some(0.4821),
        notes: "1.0% expandable graphite + 5.0% Micronal; k raised +18.9% vs PUF-PCM5.0",
    },
];

const POLYM13121987_FOAMS: &[FoamSpec] = &[
    FoamSpec {
        id: "P1",
        doi: "10.3390/polym13121987",
        crossref_b3_prefix: "8facdaaad63dfb9c",
        rho_kg_m3: 143.0,
        k_w_m_k: 0.086,
        cp_sens_j_kg_k: 1310.0,
        alpha_tab_mm2_s: Some(0.459),
        w_pcm: 0.0,
        w_pcm_rat: "0",
        tm_c: None,
        tc_c: None,
        dh_comp_j_g: 0.0,
        dh_sd_j_g: None,
        notes: "Neat recycled LLDPE foam, 1% Luperox130 peroxide (gel 84.1±0.4 wt%)",
    },
    FoamSpec {
        id: "P05",
        doi: "10.3390/polym13121987",
        crossref_b3_prefix: "8facdaaad63dfb9c",
        rho_kg_m3: 128.0,
        k_w_m_k: 0.073,
        cp_sens_j_kg_k: 1240.0,
        alpha_tab_mm2_s: Some(0.460),
        w_pcm: 0.0,
        w_pcm_rat: "0",
        tm_c: None,
        tc_c: None,
        dh_comp_j_g: 0.0,
        dh_sd_j_g: None,
        notes: "Neat recycled LLDPE foam, 0.5% Luperox130 (gel 76.0±1.0 wt%)",
    },
    FoamSpec {
        id: "PW1",
        doi: "10.3390/polym13121987",
        crossref_b3_prefix: "8facdaaad63dfb9c",
        rho_kg_m3: 84.0,
        k_w_m_k: 0.066,
        cp_sens_j_kg_k: 2920.0,
        alpha_tab_mm2_s: Some(0.269),
        w_pcm: 0.30,
        w_pcm_rat: "3/10",
        tm_c: Some(42.7),
        tc_c: Some(38.4),
        dh_comp_j_g: 22.4,
        dh_sd_j_g: Some(1.1),
        notes: "70/30 LLDPE/paraffin wax, 1% Luperox (gel 59.7±0.1%, ΔT_sc=4.3 K)",
    },
    FoamSpec {
        id: "PW1_afterL",
        doi: "10.3390/polym13121987",
        crossref_b3_prefix: "8facdaaad63dfb9c",
        rho_kg_m3: 84.0,
        k_w_m_k: 0.066,
        cp_sens_j_kg_k: 2920.0,
        alpha_tab_mm2_s: Some(0.269),
        w_pcm: 0.228, // 0.30 * (14.8 / 19.5) post-leakage retained ratio from Table 6
        w_pcm_rat: "228/1000",
        tm_c: Some(39.7),
        tc_c: Some(36.3),
        dh_comp_j_g: 14.8,
        dh_sd_j_g: None,
        notes: "PW1 post-leakage (Table 6: 19.5 -> 14.8 J/g, -24.1% vs Table 6 pre-leakage; Table 4 fresh PW1 is 22.4 J/g)",
    },
    FoamSpec {
        id: "PW05",
        doi: "10.3390/polym13121987",
        crossref_b3_prefix: "8facdaaad63dfb9c",
        rho_kg_m3: 80.0,
        k_w_m_k: 0.054,
        cp_sens_j_kg_k: 1720.0,
        alpha_tab_mm2_s: Some(0.393),
        w_pcm: 0.30,
        w_pcm_rat: "3/10",
        tm_c: Some(42.9),
        tc_c: Some(37.1),
        dh_comp_j_g: 25.1,
        dh_sd_j_g: Some(1.1),
        notes: "70/30 LLDPE/paraffin wax, 0.5% Luperox (gel 43.9±0.8%, ΔT_sc=5.8 K)",
    },
    FoamSpec {
        id: "PW05_afterL",
        doi: "10.3390/polym13121987",
        crossref_b3_prefix: "8facdaaad63dfb9c",
        rho_kg_m3: 80.0,
        k_w_m_k: 0.054,
        cp_sens_j_kg_k: 1720.0,
        alpha_tab_mm2_s: Some(0.393),
        w_pcm: 0.204, // 0.30 * (14.0 / 20.6) post-leakage retained ratio from Table 6
        w_pcm_rat: "204/1000",
        tm_c: Some(40.1),
        tc_c: Some(36.9),
        dh_comp_j_g: 14.0,
        dh_sd_j_g: None,
        notes: "PW05 post-leakage (Table 6: 20.6 -> 14.0 J/g, -32.0% vs Table 6 pre-leakage; Table 4 fresh PW05 is 25.1 J/g)",
    },
];

fn hash_tag(tag: &str) -> ContentHash {
    let mut h = DomainHasher::new("fchem.r002-tierb.curve.v1");
    h.update(tag.as_bytes());
    h.finalize()
}

fn knot(h: f64, t: f64, f: f64, rho: f64) -> EnthalpyPhaseKnot {
    EnthalpyPhaseKnot {
        specific_enthalpy_j_kg: h,
        temperature_k: t,
        liquid_mass_fraction: f,
        bulk_density_kg_m3: rho,
    }
}

struct OwnedCurves {
    matrix: EquilibriumEnthalpyPhaseCurve,
    pcm: Option<EquilibriumEnthalpyPhaseCurve>,
    w_pcm: f64,
    k_w_m_k: f64,
    cp_sens_j_kg_k: f64,
    rho_kg_m3: f64,
}

impl OwnedCurves {
    fn new(
        tag: &str,
        rho_kg_m3: f64,
        k_w_m_k: f64,
        cp_sens_j_kg_k: f64,
        w_pcm: f64,
        tm_k: Option<f64>,
        dh_comp_j_kg: f64,
    ) -> Result<Self, String> {
        let matrix = EquilibriumEnthalpyPhaseCurve::try_single_phase(
            hash_tag(&format!("{tag}:matrix")),
            SolidLiquidPhase::Solid,
            vec![
                knot(0.0, T_MIN_K, 0.0, rho_kg_m3),
                knot(cp_sens_j_kg_k * (T_MAX_K - T_MIN_K), T_MAX_K, 0.0, rho_kg_m3),
            ],
        )
        .map_err(|e| format!("matrix curve {tag}: {e:?}"))?;

        let pcm = if w_pcm > 0.0 && dh_comp_j_kg > 0.0 {
            let tm = tm_k.ok_or_else(|| format!("{tag}: w_pcm > 0 requires tm_k"))?;
            let dh_pcm = dh_comp_j_kg / w_pcm;
            let h_sol = cp_sens_j_kg_k * (tm - T_MIN_K);
            let h_liq = h_sol + dh_pcm;
            let h_top = h_liq + cp_sens_j_kg_k * (T_MAX_K - tm);
            let curve = EquilibriumEnthalpyPhaseCurve::try_new(
                hash_tag(&format!("{tag}:pcm")),
                vec![
                    knot(0.0, T_MIN_K, 0.0, rho_kg_m3),
                    knot(h_sol, tm, 0.0, rho_kg_m3),
                    knot(h_liq, tm, 1.0, rho_kg_m3),
                    knot(h_top, T_MAX_K, 1.0, rho_kg_m3),
                ],
            )
            .map_err(|e| format!("pcm curve {tag}: {e:?}"))?;
            Some(curve)
        } else {
            None
        };

        Ok(Self {
            matrix,
            pcm,
            w_pcm,
            k_w_m_k,
            cp_sens_j_kg_k,
            rho_kg_m3,
        })
    }

    fn bind(&self) -> Result<FoamLaw<'_>, String> {
        match &self.pcm {
            Some(pcm) => {
                let comp = PcmComposite::try_new(&self.matrix, pcm, self.w_pcm, 0.0)
                    .map_err(|e| format!("PcmComposite::try_new: {e:?}"))?;
                Ok(FoamLaw::Composite {
                    comp,
                    k_w_m_k: self.k_w_m_k,
                })
            }
            None => {
                let solid = PureSolidThermalLaw::new(&self.matrix)
                    .map_err(|e| format!("PureSolidThermalLaw::new: {e:?}"))?;
                Ok(FoamLaw::Solid {
                    solid,
                    k_w_m_k: self.k_w_m_k,
                    inv_cp: 1.0 / self.cp_sens_j_kg_k,
                    h_max: self.cp_sens_j_kg_k * (T_MAX_K - T_MIN_K),
                })
            }
        }
    }

    /// Initial specific enthalpy [J/kg] at `t_init_k` (uses post-plateau liquid branch if `t_init_k > tm`).
    fn enthalpy_at_temp(&self, t_init_k: f64, dh_comp_j_kg: f64, tm_k: Option<f64>) -> f64 {
        let base = self.cp_sens_j_kg_k * (t_init_k - T_MIN_K);
        match tm_k {
            Some(tm) if self.pcm.is_some() && t_init_k > tm => base + dh_comp_j_kg,
            _ => base,
        }
    }
}

enum FoamLaw<'a> {
    Solid {
        solid: PureSolidThermalLaw<'a>,
        k_w_m_k: f64,
        inv_cp: f64,
        h_max: f64,
    },
    Composite {
        comp: PcmComposite<'a>,
        k_w_m_k: f64,
    },
}

impl FoamLaw<'_> {
    fn pcm_liquid_fraction(&self, h: f64) -> f64 {
        match self {
            Self::Solid { .. } => 0.0,
            Self::Composite { comp, .. } => comp
                .response_at_specific_enthalpy(h)
                .map(|r| r.state.pcm.liquid_mass_fraction)
                .unwrap_or(0.0),
        }
    }

    fn temp_c(&self, h: f64) -> f64 {
        self.temperature_k(h).unwrap_or(f64::NAN) - CELSIUS_ZERO_K
    }
}

impl ThermalLaw for FoamLaw<'_> {
    fn bulk_density_kg_m3(&self, h: f64) -> Result<Option<f64>, DepositionError> {
        match self {
            Self::Solid { solid, .. } => solid.bulk_density_kg_m3(h),
            Self::Composite { comp, .. } => comp.bulk_density_kg_m3(h),
        }
    }

    fn temperature_k(&self, h: f64) -> Result<f64, DepositionError> {
        match self {
            Self::Solid { solid, .. } => solid.temperature_k(h),
            Self::Composite { comp, .. } => comp.temperature_k(h),
        }
    }

    fn maximum_temperature_slope(&self) -> f64 {
        match self {
            Self::Solid { solid, .. } => solid.maximum_temperature_slope(),
            Self::Composite { comp, .. } => comp.maximum_temperature_slope(),
        }
    }

    fn specific_entropy_change_j_kg_k(
        &self,
        a: f64,
        b: f64,
    ) -> Result<Option<f64>, DepositionError> {
        match self {
            Self::Solid { solid, .. } => solid.specific_entropy_change_j_kg_k(a, b),
            Self::Composite { comp, .. } => ThermalLaw::specific_entropy_change_j_kg_k(comp, a, b),
        }
    }
}

impl ConductivityLaw for FoamLaw<'_> {
    fn conductivity_w_m_k(&self, _h: f64) -> Result<f64, DepositionError> {
        Ok(match self {
            Self::Solid { k_w_m_k, .. } | Self::Composite { k_w_m_k, .. } => *k_w_m_k,
        })
    }
}

impl ImplicitConductionLaw for FoamLaw<'_> {
    fn caloric_law(&self) -> &dyn ThermalLaw {
        self
    }

    fn conductivity_law(&self) -> &dyn ConductivityLaw {
        self
    }

    fn enthalpy_bounds_j_kg(&self) -> [f64; 2] {
        match self {
            Self::Solid { h_max, .. } => [0.0, *h_max],
            Self::Composite { comp, .. } => comp.enthalpy_range_j_kg(),
        }
    }

    fn state_at_specific_enthalpy(
        &self,
        h: f64,
    ) -> Result<ImplicitConductionState, DepositionError> {
        match self {
            Self::Solid {
                solid,
                k_w_m_k,
                inv_cp,
                ..
            } => Ok(ImplicitConductionState {
                temperature_k: solid.temperature_k(h)?,
                temperature_slope_kg_k_j: *inv_cp,
                conductivity_w_m_k: *k_w_m_k,
                conductivity_slope_kg_w_m_k_j: 0.0,
            }),
            Self::Composite { comp, k_w_m_k } => {
                let r = comp
                    .response_at_specific_enthalpy(h)
                    .map_err(|_| DepositionError::MaterialDomain)?;
                Ok(ImplicitConductionState {
                    temperature_k: r.state.temperature_k,
                    temperature_slope_kg_k_j: r.temperature_slope_kg_k_j,
                    conductivity_w_m_k: *k_w_m_k,
                    conductivity_slope_kg_w_m_k_j: 0.0,
                })
            }
        }
    }

    fn time_observables(
        &self,
        h: f64,
    ) -> Result<ImplicitConductionObservables, DepositionError> {
        match self {
            Self::Solid { solid, .. } => Ok(ImplicitConductionObservables {
                temperature_k: solid.temperature_k(h)?,
                phase_mass_fraction: Some(0.0),
            }),
            Self::Composite { comp, .. } => {
                let r = comp
                    .response_at_specific_enthalpy(h)
                    .map_err(|_| DepositionError::MaterialDomain)?;
                Ok(ImplicitConductionObservables {
                    temperature_k: r.state.temperature_k,
                    phase_mass_fraction: Some(r.state.liquid_mass_fraction),
                })
            }
        }
    }
}

struct TouchConfig {
    thickness_m: f64,
    area_m2: f64,
    n_cells: usize,
    t_init_c: f64,
    t_contact_c: f64,
    contact_r_m2_k_w: f64,
    max_dt_s: f64,
}

#[derive(Clone, Debug)]
struct TouchResult {
    q_1s_w_m2: f64,
    q_10s_w_m2: f64,
    q_60s_w_m2: f64,
    absorbed_10s_kj_m2: f64,
    absorbed_60s_kj_m2: f64,
    absorbed_120s_kj_m2: f64,
    absorbed_180s_kj_m2: f64,
    t_surf_10s_c: f64,
    t_surf_60s_c: f64,
    t_surf_180s_c: f64,
    t_back_180s_c: f64,
    melted_pcm_frac_180s: f64,
    melt_front_mm_180s: f64,
    max_energy_residual_j: f64,
    entropy_gen_j_k: f64,
    nonlinear_iters: usize,
    rejected_intervals: usize,
}

fn run_touch_pde(
    curves: &OwnedCurves,
    dh_comp_j_kg: f64,
    tm_k: Option<f64>,
    cfg: &TouchConfig,
    checkpoints_s: &[f64],
) -> Result<(TouchResult, Vec<(f64, f64)>), String> {
    let law = curves.bind()?;
    let dx = cfg.thickness_m / cfg.n_cells as f64;
    let cell_vol = dx * cfg.area_m2;
    let cell_mass = curves.rho_kg_m3 * cell_vol;
    let t_init_k = cfg.t_init_c + CELSIUS_ZERO_K;
    let t_contact_k = cfg.t_contact_c + CELSIUS_ZERO_K;
    let h0 = curves.enthalpy_at_temp(t_init_k, dh_comp_j_kg, tm_k);

    let mut events = Vec::with_capacity(cfg.n_cells * 2);
    for i in 0..cfg.n_cells {
        let reservoir = (i == 0).then_some(Reservoir {
            area_m2: cfg.area_m2,
            conductance_w_k: 0.0, // overwritten by ConductionObserver
            temperature_k: t_contact_k,
        });
        events.push(TimedEvent {
            time_s: 0.0,
            event: Event::Birth(DepositedCell {
                id: CellId(i as u64),
                material_id: MaterialId(0),
                body_id: 0,
                segment_id: 0,
                mass_kg: cell_mass,
                specific_h_j_kg: h0,
                geometry: CellGeometry {
                    start_m: [i as f64 * dx, 0.0, 0.0],
                    end_m: [(i + 1) as f64 * dx, 0.0, 0.0],
                    volume_m3: cell_vol,
                    surface_area_m2: 2.0 * cfg.area_m2,
                },
                boundary: Boundary {
                    ambient_k: t_init_k,
                    htc_w_m2_k: 0.0, // insulated sides/back for clean 1-D energy balance
                    reservoir,
                    source_w: 0.0,
                },
            }),
        });
    }

    let mut links = Vec::with_capacity(cfg.n_cells.saturating_sub(1));
    for i in 0..cfg.n_cells - 1 {
        events.push(TimedEvent {
            time_s: 0.0,
            event: Event::Contact(ThermalLink {
                id: i as u64,
                a: CellId(i as u64),
                b: CellId((i + 1) as u64),
                area_m2: cfg.area_m2,
                conductance_w_k: 0.0,
            }),
        });
        links.push(ConductiveLink {
            link_id: i as u64,
            half_distances_m: [0.5 * dx, 0.5 * dx],
            contact_resistance_m2_k_w: 0.0,
        });
    }

    let sim0 = DepositionSimulation::new(
        events,
        &[(MaterialId(0), &law)],
        DepositionBudget {
            max_cells: 256,
            max_links: 256,
            max_events: 1024,
            max_substeps: 100_000,
        },
    )
    .map_err(|e| format!("DepositionSimulation::new: {e:?}"))?;

    let (mut sim, _) = sim0
        .advance_to(
            0.0,
            StepConfig {
                max_dt_s: 1.0,
                energy_tolerance_j: 0.0,
            },
            || Ok(()),
        )
        .map_err(|e| format!("birth advance_to(0): {e:?}"))?;

    let reservoirs = [ConductiveReservoir {
        cell_id: CellId(0),
        half_distance_m: 0.5 * dx,
        surface_resistance_m2_k_w: cfg.contact_r_m2_k_w,
    }];
    let observer = ConductionObserver::new(&sim, &[(MaterialId(0), &law)], &links, &reservoirs, || {
        Ok(())
    })
    .map_err(|e| format!("ConductionObserver::new: {e:?}"))?;

    let chain = ImplicitConductionChain::new(&sim, &observer, &[(MaterialId(0), &law)], || Ok(()))
        .map_err(|e| format!("ImplicitConductionChain::new: {e:?}"))?;
    let mut workspace = ImplicitConductionWorkspace::new(cfg.n_cells)
        .map_err(|e| format!("workspace: {e:?}"))?;

    let controls = ImplicitConductionControls {
        maximum_dt_s: cfg.max_dt_s,
        cell_tolerance_j: 1e-8,
        total_tolerance_j: 1e-7,
        ..ImplicitConductionControls::default()
    };

    let mut cum_heat_j = 0.0;
    let mut max_res_j = 0.0_f64;
    let mut entropy_gen_j_k = 0.0;
    let mut nonlinear_iters = 0usize;
    let mut rejected_intervals = 0usize;
    let mut prev_t = 0.0;
    let mut prev_q = 0.0;
    let mut series = Vec::with_capacity(checkpoints_s.len());

    let mut q_1s = 0.0;
    let mut q_10s = 0.0;
    let mut q_60s = 0.0;
    let mut a_10 = 0.0;
    let mut a_60 = 0.0;
    let mut a_120 = 0.0;
    let mut a_180 = 0.0;
    let mut ts_10 = cfg.t_init_c;
    let mut ts_60 = cfg.t_init_c;
    let mut ts_180 = cfg.t_init_c;

    for &t_target in checkpoints_s {
        let (next, report) = chain
            .advance_to(&sim, t_target, controls, &mut workspace, || Ok(()))
            .map_err(|e| format!("advance_to({t_target}): {e:?}"))?;
        sim = next;
        cum_heat_j += report.energy.external_heat_j;
        max_res_j = max_res_j.max(report.energy.residual_j.abs());
        entropy_gen_j_k += report.entropy.conduction_generation_j_k;
        nonlinear_iters += report.nonlinear_iterations;
        rejected_intervals += report.rejected_intervals;

        let dt_seg = (t_target - prev_t).max(1e-12);
        let q_seg_w_m2 = (cum_heat_j - prev_q) / (dt_seg * cfg.area_m2);
        let abs_kj_m2 = cum_heat_j / (cfg.area_m2 * 1000.0);
        let t_cell0_c = law.temp_c(sim.cells()[&CellId(0)].specific_h_j_kg);

        series.push((t_target, abs_kj_m2));
        if (t_target - 1.0).abs() < 1e-9 {
            q_1s = q_seg_w_m2;
        }
        if (t_target - 10.0).abs() < 1e-9 {
            q_10s = q_seg_w_m2;
            a_10 = abs_kj_m2;
            ts_10 = t_cell0_c;
        }
        if (t_target - 60.0).abs() < 1e-9 {
            q_60s = q_seg_w_m2;
            a_60 = abs_kj_m2;
            ts_60 = t_cell0_c;
        }
        if (t_target - 120.0).abs() < 1e-9 {
            a_120 = abs_kj_m2;
        }
        if (t_target - 180.0).abs() < 1e-9 {
            a_180 = abs_kj_m2;
            ts_180 = t_cell0_c;
        }
        prev_t = t_target;
        prev_q = cum_heat_j;
    }

    let mut f_sum = 0.0;
    let mut deepest_melted_mm = 0.0;
    for i in 0..cfg.n_cells {
        let h = sim.cells()[&CellId(i as u64)].specific_h_j_kg;
        let fl = law.pcm_liquid_fraction(h);
        f_sum += fl;
        if fl > 0.01 {
            deepest_melted_mm = (i as f64 + 0.5) * dx * 1000.0;
        }
    }
    let t_back_180s_c = law.temp_c(sim.cells()[&CellId((cfg.n_cells - 1) as u64)].specific_h_j_kg);

    Ok((
        TouchResult {
            q_1s_w_m2: q_1s,
            q_10s_w_m2: q_10s,
            q_60s_w_m2: q_60s,
            absorbed_10s_kj_m2: a_10,
            absorbed_60s_kj_m2: a_60,
            absorbed_120s_kj_m2: a_120,
            absorbed_180s_kj_m2: a_180,
            t_surf_10s_c: ts_10,
            t_surf_60s_c: ts_60,
            t_surf_180s_c: ts_180,
            t_back_180s_c,
            melted_pcm_frac_180s: f_sum / cfg.n_cells as f64,
            melt_front_mm_180s: deepest_melted_mm,
            max_energy_residual_j: max_res_j,
            entropy_gen_j_k,
            nonlinear_iters,
            rejected_intervals,
        },
        series,
    ))
}

/// Scaled complementary error function `erfcx(x) = exp(x²) erfc(x)` (`x >= 0`),
/// avoiding overflow at large `x` (Abramowitz & Stegun 7.1.26 for `x < 20`, max error < 1.5e-7;
/// asymptotic expansion for `x >= 20`).
fn erfcx_pos(x: f64) -> f64 {
    if x < 20.0 {
        let t = 1.0 / (1.0 + 0.327_591_1 * x);
        t * (0.254_829_592
            + t * (-0.284_496_736
                + t * (1.421_413_741 + t * (-1.453_152_027 + t * 1.061_405_429))))
    } else {
        let inv = 1.0 / (x * std::f64::consts::PI.sqrt());
        inv * (1.0 - 0.5 / (x * x) + 0.75 / (x * x * x * x))
    }
}

/// Exact semi-infinite solid cumulative absorbed heat [kJ/m²] under convective/contact BC
/// `q(0, t) = h_c * (T_contact - T(0, t))` (Carslaw & Jaeger §2.7):
///   `Q(t) = ΔT * (2 * e * sqrt(t/pi) - (e² / h_c) * (1 - exp(z²) erfc(z)))`,
/// where `e = sqrt(k * ρ * c_p)` and `z = h_c * sqrt(α t) / k`.
/// Dimension check: `[e² / h_c] = (J² m⁻⁴ K⁻² s⁻¹) / (W m⁻² K⁻¹) = J m⁻² K⁻¹`,
/// and as `t -> 0`, `Q(t) -> h_c * ΔT * t`.
fn carslaw_jaeger_absorbed_kj_m2(
    rho: f64,
    cp: f64,
    k: f64,
    r_c: f64,
    delta_t: f64,
    t_s: f64,
) -> f64 {
    let eff_sq = k * rho * cp;
    let eff = eff_sq.sqrt();
    let alpha = k / (rho * cp);
    let h_c = 1.0 / r_c;
    let z = h_c * (alpha * t_s).sqrt() / k;
    let q_j_m2 = delta_t
        * (2.0 * eff * (t_s / std::f64::consts::PI).sqrt()
            - (eff_sq / h_c) * (1.0 - erfcx_pos(z)));
    q_j_m2 / 1000.0
}

fn rational_to_f64(r: Rational) -> f64 {
    let s = r.to_string();
    if let Some((num, den)) = s.split_once('/') {
        let n: f64 = num.parse().unwrap_or(0.0);
        let d: f64 = den.parse().unwrap_or(1.0);
        n / d
    } else {
        s.parse().unwrap_or(0.0)
    }
}

fn bo_objective_decode(u: &[f64]) -> (f64, f64, f64, f64) {
    let w_pcm = 0.02 + u[0] * (0.35 - 0.02);
    let tm_c = 23.0 + u[1] * (33.5 - 23.0);
    let k_w_m_k = 0.035 + u[2] * (0.140 - 0.035);
    // Empirical density trend anchored to 10.3390/ma11101896 Table 3 (43.8 kg/m³ at w=0, 118.2 at w=0.10),
    // gently saturating to stay in realistic cushioned-foam range (~44..220 kg/m³). Strictly Estimated.
    let rho_kg_m3 = 43.8 + 744.0 * w_pcm.min(0.10) + 410.0 * (w_pcm - 0.10).max(0.0);
    (w_pcm, tm_c, k_w_m_k, rho_kg_m3)
}

fn eval_design_loss(u: &[f64]) -> Result<(f64, TouchResult, f64, f64, f64, f64), String> {
    let (w_pcm, tm_c, k_w_m_k, rho_kg_m3) = bo_objective_decode(u);
    let cp_sens = if w_pcm <= 0.05 {
        833.0 + (1620.0 - 833.0) * (w_pcm / 0.05)
    } else {
        1620.0
    };
    let dh_comp_j_kg = w_pcm * 103_389.1; // Micronal DS 5008 X latent heat [J/kg composite]
    let tm_k = tm_c + CELSIUS_ZERO_K;
    let curves = OwnedCurves::new("bo-cand", rho_kg_m3, k_w_m_k, cp_sens, w_pcm, Some(tm_k), dh_comp_j_kg)?;
    let cfg = TouchConfig {
        thickness_m: 0.015,
        area_m2: 0.01,
        n_cells: 16,
        t_init_c: 22.0,
        t_contact_c: 34.0,
        contact_r_m2_k_w: 0.002,
        max_dt_s: 2.0,
    };
    let (res, _) = run_touch_pde(&curves, dh_comp_j_kg, Some(tm_k), &cfg, &[1.0, 10.0, 60.0, 120.0])?;
    // Multi-objective scalarization (lower is better):
    //   - maximize 120 s absorbed heat [kJ/m²]
    //   - penalize excessive 1 s cold-shock flux > 260 W/m²
    //   - penalize excessive PCM loading > 0.25 (mechanical embrittlement / cost)
    //   - penalize Tm < 25.5 °C (insufficient supercooling recharge margin above T_return = 22 °C)
    let shock_pen = 0.03 * (res.q_1s_w_m2 - 260.0).max(0.0);
    let load_pen = 35.0 * (w_pcm - 0.25).max(0.0);
    let recharge_pen = 1.8 * (25.5 - tm_c).max(0.0);
    let loss = -res.absorbed_120s_kj_m2 + shock_pen + load_pen + recharge_pen;
    Ok((loss, res, w_pcm, tm_c, k_w_m_k, rho_kg_m3))
}

fn main() -> Result<(), String> {
    let want_json = std::env::args().any(|a| a == "--json");
    let checkpoints = [1.0, 2.0, 5.0, 10.0, 30.0, 60.0, 120.0, 180.0];

    // 1. Exact rational conserved-mass check using fchem-elements::Rational.
    let pure_dh: Rational = MICRONAL_DH_J_G
        .parse()
        .map_err(|e| format!("parse rational: {e}"))?;
    let mut rational_checks = Vec::new();
    for f in MA11101896_FOAMS.iter().filter(|f| f.w_pcm > 0.0) {
        let w: Rational = f.w_pcm_rat.parse().map_err(|e| format!("w rat: {e}"))?;
        let pred = w.checked_mul(pure_dh).map_err(|e| format!("mul: {e}"))?;
        let pred_f = rational_to_f64(pred);
        let diff = f.dh_comp_j_g - pred_f;
        let sd = f.dh_sd_j_g.unwrap_or(0.0);
        let z = if sd > 0.0 { diff / sd } else { 0.0 };
        rational_checks.push((f.id, pred.to_string(), pred_f, f.dh_comp_j_g, sd, z));
    }

    // 2. Analytical Carslaw-Jaeger verification on thick neat PUF (L = 50 mm, no-PCM).
    let puf = &MA11101896_FOAMS[0];
    let puf_thick = OwnedCurves::new("cj-puf", puf.rho_kg_m3, puf.k_w_m_k, puf.cp_sens_j_kg_k, 0.0, None, 0.0)?;
    let cj_cfg = TouchConfig {
        thickness_m: 0.050,
        area_m2: 0.01,
        n_cells: 60,
        t_init_c: 22.0,
        t_contact_c: 34.0,
        contact_r_m2_k_w: 0.002,
        max_dt_s: 0.25,
    };
    let (cj_res, cj_series) = run_touch_pde(&puf_thick, 0.0, None, &cj_cfg, &[1.0, 5.0, 10.0, 30.0])?;
    let mut cj_rows = Vec::new();
    for &(t_s, sim_kj) in &cj_series {
        let exact_kj = carslaw_jaeger_absorbed_kj_m2(
            puf.rho_kg_m3,
            puf.cp_sens_j_kg_k,
            puf.k_w_m_k,
            cj_cfg.contact_r_m2_k_w,
            12.0,
            t_s,
        );
        let rel_pct = 100.0 * (sim_kj - exact_kj) / exact_kj;
        cj_rows.push((t_s, sim_kj, exact_kj, rel_pct));
    }

    // 3. Regime A: Human skin-touch cooling (T_0 = 22 °C -> T_skin = 34 °C, L = 15 mm, R_c = 0.002 m²K/W).
    let skin_cfg = TouchConfig {
        thickness_m: 0.015,
        area_m2: 0.01,
        n_cells: 24,
        t_init_c: 22.0,
        t_contact_c: 34.0,
        contact_r_m2_k_w: 0.002,
        max_dt_s: 1.0,
    };
    let mut skin_runs = Vec::new();
    for f in MA11101896_FOAMS.iter().chain(POLYM13121987_FOAMS.iter().take(3)) {
        let tm_k = f.tm_c.map(|c| c + CELSIUS_ZERO_K);
        let dh = f.dh_comp_j_g * 1000.0;
        let curves = OwnedCurves::new(f.id, f.rho_kg_m3, f.k_w_m_k, f.cp_sens_j_kg_k, f.w_pcm, tm_k, dh)?;
        let (res, _) = run_touch_pde(&curves, dh, tm_k, &skin_cfg, &checkpoints)?;
        let eff_sens = (f.k_w_m_k * f.rho_kg_m3 * f.cp_sens_j_kg_k).sqrt();
        skin_runs.push((f, eff_sens, res));
    }

    // Failed-recharge foil (J-A-02 supercooling analog): PUF-PCM10.0 starting pre-melted at 28 °C.
    let pcm10 = &MA11101896_FOAMS[4];
    let pcm10_tm_k = pcm10.tm_c.map(|c| c + CELSIUS_ZERO_K);
    let pcm10_curves = OwnedCurves::new(
        "PUF-PCM10.0-premelted",
        pcm10.rho_kg_m3,
        pcm10.k_w_m_k,
        pcm10.cp_sens_j_kg_k,
        pcm10.w_pcm,
        pcm10_tm_k,
        pcm10.dh_comp_j_g * 1000.0,
    )?;
    let premelted_cfg = TouchConfig {
        t_init_c: 28.0, // > Tm = 25.78 °C: already liquid!
        ..skin_cfg
    };
    let (premelted_res, _) = run_touch_pde(
        &pcm10_curves,
        pcm10.dh_comp_j_g * 1000.0,
        pcm10_tm_k,
        &premelted_cfg,
        &checkpoints,
    )?;

    // 4. Regime B: Warm electronics-case touch (T_0 = 22 °C -> T_hot = 55 °C) comparing fresh vs leaked LLDPE/wax.
    let hot_cfg = TouchConfig {
        t_contact_c: 55.0,
        ..skin_cfg
    };
    let mut hot_runs = Vec::new();
    for f in POLYM13121987_FOAMS {
        let tm_k = f.tm_c.map(|c| c + CELSIUS_ZERO_K);
        let dh = f.dh_comp_j_g * 1000.0;
        let curves = OwnedCurves::new(f.id, f.rho_kg_m3, f.k_w_m_k, f.cp_sens_j_kg_k, f.w_pcm, tm_k, dh)?;
        let (res, _) = run_touch_pde(&curves, dh, tm_k, &hot_cfg, &checkpoints)?;
        let eff_from_cp = (f.k_w_m_k * f.rho_kg_m3 * f.cp_sens_j_kg_k).sqrt();
        let eff_from_alpha = f
            .alpha_tab_mm2_s
            .map(|a| f.k_w_m_k / (a * 1e-6).sqrt())
            .unwrap_or(0.0);
        hot_runs.push((f, eff_from_cp, eff_from_alpha, res));
    }

    // 5. Mesh / timestep convergence study on PUF-PCM10.0 at T_skin = 34 °C.
    let mut conv_rows = Vec::new();
    for &(n_cells, max_dt_s) in &[(12usize, 2.0_f64), (24, 1.0), (48, 0.5)] {
        let c = TouchConfig {
            n_cells,
            max_dt_s,
            ..skin_cfg
        };
        let (r, _) = run_touch_pde(
            &pcm10_curves,
            pcm10.dh_comp_j_g * 1000.0,
            pcm10_tm_k,
            &c,
            &checkpoints,
        )?;
        conv_rows.push((n_cells, max_dt_s, r));
    }

    // 6. Closed-loop Bayesian Optimization (fs-bo, Matérn 5/2 GP + Sobol QMC + EI) on live fs-thermal PDE.
    let bo_cfg = BoConfig {
        bounds: (0.0, 1.0),
        family: Matern::FiveHalves,
        log_box: (-2.5, 2.0),
        hyper_starts: 4,
        acq_starts: 6,
        acq_evals: 60,
        q: 1,
        mc_samples: 1,
        seed: 2026_1206,
    };
    let mut bo_err: Option<String> = None;
    let bo_report = minimize(
        &mut |u| match eval_design_loss(u) {
            Ok((loss, _, _, _, _, _)) => loss,
            Err(e) => {
                bo_err = Some(e);
                1e6
            }
        },
        3,
        10,
        14,
        &bo_cfg,
    );
    if let Some(e) = bo_err {
        return Err(format!("BO objective error: {e}"));
    }
    let (best_idx, &best_loss) = bo_report
        .y
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.total_cmp(b.1))
        .ok_or_else(|| "empty BO trace".to_string())?;
    let best_u = &bo_report.x[best_idx];
    let (_, best_res, best_w, best_tm, best_k, best_rho) = eval_design_loss(best_u)?;
    // Reference score of PUF-PCM10.0 on the exact same BO objective:
    let ref_u = [
        (0.10 - 0.02) / (0.35 - 0.02),
        (25.78 - 23.0) / (33.5 - 23.0),
        (0.039 - 0.035) / (0.140 - 0.035),
    ];
    let (ref_loss, ref_res, _, _, _, _) = eval_design_loss(&ref_u)?;

    // Global sanity assertions (fail closed if conservation or 2nd law is ever violated!).
    assert!(
        cj_res.max_energy_residual_j < 1e-7,
        "CJ energy residual too large: {:e}",
        cj_res.max_energy_residual_j
    );
    for (f, _, r) in &skin_runs {
        assert!(
            r.max_energy_residual_j < 1e-7,
            "{} energy residual: {:e}",
            f.id,
            r.max_energy_residual_j
        );
        assert!(
            r.entropy_gen_j_k >= -1e-12,
            "{} negative entropy generation: {:e}",
            f.id,
            r.entropy_gen_j_k
        );
    }
    // Wrong-Tm foil: PW1 (Tm = 42.7 °C) MUST NOT melt under 34 °C skin touch!
    let pw1_skin = skin_runs
        .iter()
        .find(|(f, _, _)| f.id == "PW1")
        .ok_or_else(|| "missing PW1".to_string())?;
    assert_eq!(
        pw1_skin.2.melted_pcm_frac_180s, 0.0,
        "PW1 unexpectedly melted below Tm!"
    );

    if want_json {
        println!("{{");
        println!("  \"schema\": \"fchem.r002-tierb.pcm-touch-experiment.v1\",");
        println!("  \"claim_class\": \"Estimated\",");
        println!("  \"admitted\": false,");
        println!("  \"grants\": [],");
        println!("  \"writes_to_chemdb\": false,");
        println!("  \"frankensim_rev\": \"dca8bbb841e4f1303660983800cd6b8f6343fa16\",");
        println!("  \"asupersync_rev\": \"9c64d5d890577de8d5ae414adf8250c14bc196bd\",");
        println!("  \"fs_bo_version\": \"{}\",", fs_bo::VERSION);
        println!("  \"literature_sources\": [");
        println!("    {{\"doi\": \"10.3390/ma11101896\", \"pmcid\": \"PMC6212961\", \"license\": \"CC-BY-4.0\", \"crossref_b3\": \"f82452c3df8b583d8a6d2d517150736995052fdab949624a3ec5f8f44835a289\"}},");
        println!("    {{\"doi\": \"10.3390/polym13121987\", \"pmcid\": \"PMC8235355\", \"license\": \"CC-BY-4.0\", \"crossref_b3\": \"8facdaaad63dfb9c4335b6a536e15394aed2a6f16c58b9f2cddcc938bc06eb36\"}}");
        println!("  ],");
        println!("  \"carslaw_jaeger_check\": [");
        for (idx, (t_s, sim_kj, ex_kj, rel)) in cj_rows.iter().enumerate() {
            let comma = if idx + 1 < cj_rows.len() { "," } else { "" };
            println!("    {{\"t_s\": {t_s:.1}, \"sim_kj_m2\": {sim_kj:.6}, \"exact_kj_m2\": {ex_kj:.6}, \"rel_err_pct\": {rel:.4}}}{comma}");
        }
        println!("  ],");
        println!("  \"skin_touch_34c\": [");
        for (idx, (f, eff, r)) in skin_runs.iter().enumerate() {
            let comma = if idx + 1 < skin_runs.len() { "," } else { "" };
            println!(
                "    {{\"id\": \"{}\", \"doi\": \"{}\", \"crossref_b3_prefix\": \"{}\", \"w_pcm\": {:.4}, \"effusivity_sens\": {:.2}, \"q_1s_w_m2\": {:.2}, \"q_10s_w_m2\": {:.2}, \"q_60s_w_m2\": {:.2}, \"absorbed_10s_kj_m2\": {:.4}, \"absorbed_60s_kj_m2\": {:.4}, \"absorbed_180s_kj_m2\": {:.4}, \"t_surf_180s_c\": {:.2}, \"t_back_180s_c\": {:.2}, \"melted_pcm_frac_180s\": {:.4}, \"melt_front_mm_180s\": {:.2}, \"max_energy_residual_j\": {:.3e}, \"entropy_gen_j_k\": {:.6}, \"nl_iters\": {}, \"rejected\": {}, \"notes\": \"{}\"}}{comma}",
                f.id, f.doi, f.crossref_b3_prefix, f.w_pcm, eff, r.q_1s_w_m2, r.q_10s_w_m2, r.q_60s_w_m2,
                r.absorbed_10s_kj_m2, r.absorbed_60s_kj_m2, r.absorbed_180s_kj_m2,
                r.t_surf_180s_c, r.t_back_180s_c, r.melted_pcm_frac_180s, r.melt_front_mm_180s,
                r.max_energy_residual_j, r.entropy_gen_j_k, r.nonlinear_iters, r.rejected_intervals, f.notes
            );
        }
        println!("  ],");
        println!(
            "  \"failed_recharge_foil_pcm10_28c\": {{\"absorbed_180s_kj_m2\": {:.4}, \"q_1s_w_m2\": {:.2}, \"melted_pcm_frac_180s\": {:.4}, \"max_energy_residual_j\": {:.3e}}},",
            premelted_res.absorbed_180s_kj_m2, premelted_res.q_1s_w_m2, premelted_res.melted_pcm_frac_180s, premelted_res.max_energy_residual_j
        );
        println!("  \"hot_surface_55c_leakage\": [");
        for (idx, (f, e_cp, e_a, r)) in hot_runs.iter().enumerate() {
            let comma = if idx + 1 < hot_runs.len() { "," } else { "" };
            println!(
                "    {{\"id\": \"{}\", \"w_pcm\": {:.4}, \"eff_from_cp\": {:.2}, \"eff_from_alpha\": {:.2}, \"absorbed_60s_kj_m2\": {:.4}, \"absorbed_180s_kj_m2\": {:.4}, \"melted_pcm_frac_180s\": {:.4}, \"melt_front_mm_180s\": {:.2}, \"tc_c\": {}, \"max_energy_residual_j\": {:.3e}}}{comma}",
                f.id, f.w_pcm, e_cp, e_a, r.absorbed_60s_kj_m2, r.absorbed_180s_kj_m2,
                r.melted_pcm_frac_180s, r.melt_front_mm_180s,
                f.tc_c.map_or_else(|| "null".to_string(), |v| format!("{v:.1}")),
                r.max_energy_residual_j
            );
        }
        println!("  ],");
        println!("  \"bayesian_opt_matern52\": {{");
        println!("    \"evals\": {}, \"seed\": {}, \"best_eval_idx\": {},", bo_report.y.len(), bo_cfg.seed, best_idx);
        println!("    \"init_best_loss\": {:.4}, \"final_best_loss\": {:.4}, \"ref_pcm10_loss\": {:.4}, \"ref_pcm10_absorbed_120s_kj_m2\": {:.4},",
            bo_report.best_trace[0], best_loss, ref_loss, ref_res.absorbed_120s_kj_m2);
        println!("    \"best_candidate\": {{\"w_pcm\": {:.4}, \"tm_c\": {:.2}, \"k_w_m_k\": {:.4}, \"rho_kg_m3\": {:.1}, \"absorbed_120s_kj_m2\": {:.4}, \"q_1s_w_m2\": {:.2}, \"max_energy_residual_j\": {:.3e}, \"entropy_gen_j_k\": {:.6}}}",
            best_w, best_tm, best_k, best_rho, best_res.absorbed_120s_kj_m2, best_res.q_1s_w_m2, best_res.max_energy_residual_j, best_res.entropy_gen_j_k);
        println!("  }}");
        println!("}}");
        return Ok(());
    }

    println!("================================================================================");
    println!("FRANKEN_CHEMISTRY x FRANKEN_SIM — LIVE TIER-B VIRTUAL CHEMISTRY EXPERIMENT");
    println!("Claim class: ESTIMATED | Admitted: false | Grants: [] | chemdb writes: 0");
    println!("FrankenSim pin: dca8bbb841e4 | asupersync pin: 9c64d5d890 | fs-bo v{}", fs_bo::VERSION);
    println!("================================================================================\n");

    println!("1. Exact Rational Latent-Budget Conservation (fchem-elements::Rational vs 10.3390/ma11101896 Table 2)");
    println!("   Pure Micronal DS 5008 X ΔH_m = {MICRONAL_DH_J_G} J/g");
    println!("   {:<18} {:>10} {:>10} {:>8} {:>7}", "Sample", "Pred(J/g)", "Meas(J/g)", "SD", "z-score");
    for (id, _rat, pred, meas, sd, z) in &rational_checks {
        println!("   {id:<18} {pred:>10.4} {meas:>10.4} {sd:>8.4} {z:>+7.2}");
    }

    println!("\n2. Analytical Carslaw-Jaeger Verification (Neat PUF, L=50mm, N=60, dt=0.25s, Rc=0.002 m²K/W)");
    println!("   {:<8} {:>12} {:>12} {:>10}", "t (s)", "Sim (kJ/m²)", "Exact(kJ/m²)", "RelErr(%)");
    for (t_s, sim_kj, ex_kj, rel) in &cj_rows {
        println!("   {t_s:<8.1} {sim_kj:>12.5} {ex_kj:>12.5} {rel:>+10.3}");
    }
    println!(
        "   Max energy audit residual: {:.3e} J | Entropy gen: {:.6} J/K",
        cj_res.max_energy_residual_j, cj_res.entropy_gen_j_k
    );

    println!("\n3. Regime A — Human Skin-Touch Cooling (T0=22°C -> T_skin=34°C, L=15mm, N=24, dt=1s)");
    println!(
        "   {:<18} {:>5} {:>6} {:>7} {:>7} {:>8} {:>7} {:>6} {:>6} {:>9}",
        "Sample", "wPCM", "e_sens", "q1s", "Q60s", "Q180s", "Ts180", "fLiq%", "xM(mm)", "|res|(J)"
    );
    for (f, eff, r) in &skin_runs {
        println!(
            "   {:<18} {:>5.3} {:>6.1} {:>7.1} {:>7.2} {:>8.2} {:>7.2} {:>6.1} {:>6.2} {:>9.2e}",
            f.id,
            f.w_pcm,
            eff,
            r.q_1s_w_m2,
            r.absorbed_60s_kj_m2,
            r.absorbed_180s_kj_m2,
            r.t_surf_180s_c,
            r.melted_pcm_frac_180s * 100.0,
            r.melt_front_mm_180s,
            r.max_energy_residual_j
        );
    }
    let puf_q180 = skin_runs[0].2.absorbed_180s_kj_m2;
    let pcm10_q180 = skin_runs[4].2.absorbed_180s_kj_m2;
    println!(
        "   -> PUF-PCM10.0 vs neat PUF @180s: {:.2} vs {:.2} kJ/m² ({:.2}x total absorbed heat; incl. density+cp+latent)",
        pcm10_q180, puf_q180, pcm10_q180 / puf_q180
    );
    println!(
        "   -> Wrong-Tm foil (PW1, Tm=42.7°C > 34°C): melted = {:.1}% (PASS: zero spurious melt)",
        pw1_skin.2.melted_pcm_frac_180s * 100.0
    );
    println!(
        "   -> Failed-recharge foil (PUF-PCM10.0 pre-melted @28°C): Q180s = {:.2} kJ/m² (q1s={:.1} W/m²; -{:.1}% vs recharged 22°C)",
        premelted_res.absorbed_180s_kj_m2,
        premelted_res.q_1s_w_m2,
        100.0 * (1.0 - premelted_res.absorbed_180s_kj_m2 / pcm10_q180)
    );

    println!("\n4. Regime B — Warm Electronics Case Touch (T0=22°C -> T_hot=55°C): Fresh vs Post-Leakage (10.3390/polym13121987)");
    println!(
        "   {:<12} {:>5} {:>7} {:>7} {:>8} {:>8} {:>6} {:>6} {:>9}",
        "Sample", "wPCM", "e(cp)", "e(α)", "Q60s", "Q180s", "fLiq%", "xM(mm)", "|res|(J)"
    );
    for (f, e_cp, e_a, r) in &hot_runs {
        println!(
            "   {:<12} {:>5.3} {:>7.1} {:>7.1} {:>8.2} {:>8.2} {:>6.1} {:>6.2} {:>9.2e}",
            f.id,
            f.w_pcm,
            e_cp,
            e_a,
            r.absorbed_60s_kj_m2,
            r.absorbed_180s_kj_m2,
            r.melted_pcm_frac_180s * 100.0,
            r.melt_front_mm_180s,
            r.max_energy_residual_j
        );
    }
    let pw1_h = hot_runs[2].3.absorbed_180s_kj_m2;
    let pw1l_h = hot_runs[3].3.absorbed_180s_kj_m2;
    let pw05_h = hot_runs[4].3.absorbed_180s_kj_m2;
    let pw05l_h = hot_runs[5].3.absorbed_180s_kj_m2;
    println!(
        "   -> PW1 Table-4 fresh (22.4 J/g) vs Table-6 post-leakage (14.8 J/g) @180s: {:.2} -> {:.2} kJ/m² ({:+.1}%) | PW05 (25.1 -> 14.0 J/g) @180s: {:.2} -> {:.2} kJ/m² ({:+.1}%)",
        pw1_h,
        pw1l_h,
        100.0 * (pw1l_h - pw1_h) / pw1_h,
        pw05_h,
        pw05l_h,
        100.0 * (pw05l_h - pw05_h) / pw05_h
    );

    println!("\n5. Grid & Timestep Refinement (PUF-PCM10.0, T_skin=34°C)");
    println!(
        "   {:<8} {:>6} {:>9} {:>9} {:>7} {:>7} {:>8}",
        "N_cells", "dt(s)", "Q60s", "Q180s", "fLiq%", "xM(mm)", "NL_it"
    );
    for (n, dt, r) in &conv_rows {
        println!(
            "   {n:<8} {dt:>6.2} {:>9.4} {:>9.4} {:>7.2} {:>7.2} {:>8}",
            r.absorbed_60s_kj_m2,
            r.absorbed_180s_kj_m2,
            r.melted_pcm_frac_180s * 100.0,
            r.melt_front_mm_180s,
            r.nonlinear_iters
        );
    }

    println!("\n6. Closed-Loop Bayesian Optimization (fs-bo Matérn-5/2 + QMC Sobol + EI, 24 live PDE solves, seed=20261206)");
    println!("   Design box: w_pcm in [0.02, 0.35], Tm in [23.0, 33.5] °C, k in [0.035, 0.140] W/(m·K)");
    println!(
        "   Ref PUF-PCM10.0 : loss = {:>7.3} | Q120s = {:>6.2} kJ/m² | q1s = {:>5.1} W/m²",
        ref_loss, ref_res.absorbed_120s_kj_m2, ref_res.q_1s_w_m2
    );
    println!(
        "   Initial best    : loss = {:>7.3}",
        bo_report.best_trace[0]
    );
    println!(
        "   BO optimum (#{best_idx:>2}): loss = {:>7.3} | Q120s = {:>6.2} kJ/m² | q1s = {:>5.1} W/m² | w_pcm={:.3}, Tm={:.2}°C, k={:.4} W/(m·K), rho={:.1} kg/m³",
        best_loss,
        best_res.absorbed_120s_kj_m2,
        best_res.q_1s_w_m2,
        best_w,
        best_tm,
        best_k,
        best_rho
    );
    println!(
        "   BO optimum audit: |res| = {:.2e} J | ΔS_cond = {:.6} J/K | t_surf(10s)={:.2}°C, t_surf(60s)={:.2}°C",
        best_res.max_energy_residual_j, best_res.entropy_gen_j_k, best_res.t_surf_10s_c, best_res.t_surf_60s_c
    );
    println!("\n   Caveat: All values are ESTIMATED (unadmitted). Equilibrium sharp melting only;");
    println!("   no supercooling hysteresis, capsule-shell mechanics, or cyclic leakage kinetics.");
    println!("   No values were written to data/chemdb/ (NL-01, NL-05).");

    Ok(())
}
