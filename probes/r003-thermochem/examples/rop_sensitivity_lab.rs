#![forbid(unsafe_code)]
//! `FW-52.05` — Rate-of-Production (ROP), elemental atom-flux graph (JSON + deterministic plain
//! SVG), and normalized local parametric Arrhenius sensitivity (`S_k = (A_k / Q) * ∂Q / ∂A_k`)
//! across `ohmech` (H2/O2 near 2nd explosion limit), `GRI-Mech 3.0` (CH4/air autoignition & NOx),
//! and custom JSON mechanisms (`support/custom_mech.rs`).
//!
//! Epistemic status: strictly `Estimated` (`admitted: false`, `grants: []`,
//! `writes_to_chemdb: false`).
//! Sensitivity rule (`FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL`): every `S_k` is tagged
//! `kind: "local_parametric_sensitivity"` and is NOT a statistical confidence interval; any caller
//! requesting `as_confidence_interval = true` is refused with
//! `FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL`.

#[path = "support/custom_mech.rs"]
mod custom_mech;
#[path = "support/mini_json.rs"]
mod mini_json;

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::f64::consts::PI;
use std::fmt::Write as _;
use std::fs;
use std::process;
use std::thread;
use std::time::Instant;

use custom_mech::load_custom_mechanism_json;
use fs_gas::chemistry::isobaric::{
    IsobaricKineticsMethod, IsobaricKineticsSolve, IsobaricReactor,
};
use fs_gas::chemistry::{
    HeatBath, IsochoricKineticsMethod, IsochoricKineticsSolve, IsochoricReactor,
    ThermalConductance,
};
use fs_qty::{Amount, Pressure, Temperature, Time, Volume};
use fs_thermochem::UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K as R;
use fs_thermochem::kinetics::gri30::{
    CANONICAL_SPECIES as GRI_SPECIES, Gri30Calorics, MAXIMUM_TEMPERATURE_K as GRI_T_MAX,
    MINIMUM_TEMPERATURE_K as GRI_T_MIN, SOURCE_BLOB as GRI_BLOB, SOURCE_COMMIT as GRI_COMMIT,
    cantera_gri30,
};
use fs_thermochem::kinetics::hydrogen::{
    CANONICAL_SPECIES as H2_SPECIES, HydrogenCalorics, MAXIMUM_TEMPERATURE_K as H2_T_MAX,
    MINIMUM_TEMPERATURE_K as H2_T_MIN, SOURCE_BLOB as H2_BLOB, SOURCE_COMMIT as H2_COMMIT,
    cantera_h2o2,
};
use fs_thermochem::kinetics::{
    ArrheniusRateV1, ElementaryReactionV1, ForwardRateV1, IdealGasKineticsV1, KineticWorkspaceV1,
    PressureDependenceV1, ReactionProgressRateQuantityV1,
};
use mini_json::{json_escape, json_f64};

const P_ATM: f64 = 101_325.0;
const R_VESSEL_M: f64 = 0.037;
const BATH_CONDUCTANCE_W_K: f64 = 0.003;
const H2_BATH_RATIO: f64 = 7.0;
const IGNITION_DT_K: f64 = 200.0;
const EPS_PRIMARY: f64 = 1e-2;
const EPS_HALF: f64 = 5e-3;
const STEP_INVARIANCE_LIMIT: f64 = 0.05;
const CLIFF_DIVERGENCE_RATIO: f64 = 0.35;
const MAX_PARALLEL_THREADS: usize = 4;

const CANTERA_ATTRIBUTION: &str = "Cantera 3.2.0 h2o2 (ohmech) & GRI-Mech 3.0 (1999-07-30) \
    BSD-3-Clause (commit 4a8358eb80cfeb50474386b5f9ec0b3a83519889).";

// ---------------------------------------------------------------------------
// Typed refusals
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
struct Refusal {
    code: &'static str,
    message: String,
    remediation: &'static str,
}

impl Refusal {
    fn new(code: &'static str, message: impl Into<String>, remediation: &'static str) -> Self {
        Self {
            code,
            message: message.into(),
            remediation,
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

// ---------------------------------------------------------------------------
// Mechanism formatting & exact rate-multiplier scaling
// ---------------------------------------------------------------------------

fn format_side(terms: &[(fs_qty::chemistry::SpeciesId, u32)]) -> String {
    let mut out = String::new();
    for (idx, (sp, order)) in terms.iter().enumerate() {
        if idx > 0 {
            out.push_str(" + ");
        }
        if *order > 1 {
            let _ = write!(out, "{order} {}", sp.as_str());
        } else {
            out.push_str(sp.as_str());
        }
    }
    out
}

fn format_reaction_equation(rxn: &ElementaryReactionV1) -> String {
    let suffix = match rxn.pressure_dependence() {
        PressureDependenceV1::Independent => "",
        PressureDependenceV1::ThirdBody(_) => " + M",
        PressureDependenceV1::Falloff { .. } => " (+M)",
    };
    let arrow = if rxn.is_reversible() { " <=> " } else { " => " };
    format!(
        "{}{suffix}{arrow}{}{suffix}",
        format_side(rxn.reactants()),
        format_side(rxn.products())
    )
}

/// Compare two elementary reactions strictly by NET stoichiometry (`products - reactants != 0`),
/// ignoring direction sign and stripping explicit spectator/collider catalysts (such as `N2`, `O2`,
/// `H2O`, or `AR` in Cantera `ohmech`'s `H + O2 + N2 <=> HO2 + N2` channels).
fn matches_unordered_net_stoich(
    rxn: &ElementaryReactionV1,
    side_a: &[(&str, u32)],
    side_b: &[(&str, u32)],
) -> bool {
    let mut rxn_net: BTreeMap<&str, i64> = BTreeMap::new();
    for (sp, order) in rxn.reactants() {
        *rxn_net.entry(sp.as_str()).or_insert(0) -= i64::from(*order);
    }
    for (sp, order) in rxn.products() {
        *rxn_net.entry(sp.as_str()).or_insert(0) += i64::from(*order);
    }
    rxn_net.retain(|_, v| *v != 0);

    let mut target_fwd: BTreeMap<&str, i64> = BTreeMap::new();
    for &(sp, order) in side_a {
        *target_fwd.entry(sp).or_insert(0) -= i64::from(order);
    }
    for &(sp, order) in side_b {
        *target_fwd.entry(sp).or_insert(0) += i64::from(order);
    }
    target_fwd.retain(|_, v| *v != 0);

    let target_rev: BTreeMap<&str, i64> = target_fwd.iter().map(|(&k, &v)| (k, -v)).collect();
    rxn_net == target_fwd || rxn_net == target_rev
}

fn scale_arrhenius(rate: ArrheniusRateV1, factor: f64) -> Result<ArrheniusRateV1, Refusal> {
    let scaled = rate.reference_rate().value() * factor;
    if !scaled.is_finite() || scaled < 0.0 {
        return Err(Refusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("scaled Arrhenius reference rate is invalid: {scaled}"),
            "Provide a positive finite perturbation factor.",
        ));
    }
    ArrheniusRateV1::new(
        rate.reference_temperature(),
        ReactionProgressRateQuantityV1::new(scaled),
        rate.temperature_exponent(),
        rate.activation_energy(),
    )
    .map_err(|e| {
        Refusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("ArrheniusRateV1::new failed: {e}"),
            "Keep rate parameters finite and nonnegative.",
        )
    })
}

/// Clone `mech` with reaction `rxn_idx`'s effective rate constant scaled uniformly by `factor`.
///
/// For `PressureDependenceV1::Falloff`, BOTH `forward_rate` (`k_inf`) AND `low_pressure_rate`
/// (`k_0`) are multiplied by `factor` so the reduced pressure `P_r = k_0 [M] / k_inf` and Troe /
/// Lindemann broadening `F(T, P_r)` are strictly invariant, matching Cantera's `set_multiplier`:
/// `k'(T, P) = factor * k(T, P)` across low-pressure, falloff, and high-pressure limits.
fn scale_reaction_rate(
    mech: &IdealGasKineticsV1,
    rxn_idx: usize,
    factor: f64,
) -> Result<IdealGasKineticsV1, Refusal> {
    if !factor.is_finite() || factor <= 0.0 {
        return Err(Refusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("rate scaling factor must be positive and finite, got {factor}"),
            "Use factor = 1 ± eps with 0 < eps < 0.5.",
        ));
    }
    let src_rxns = mech.reactions();
    if rxn_idx >= src_rxns.len() {
        return Err(Refusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!(
                "reaction index {rxn_idx} out of range (mechanism has {} reactions)",
                src_rxns.len()
            ),
            "Select 0 <= rxn_idx < mech.reactions().len().",
        ));
    }
    let mut cloned = Vec::with_capacity(src_rxns.len());
    for (idx, rxn) in src_rxns.iter().enumerate() {
        if idx != rxn_idx {
            cloned.push(rxn.clone());
            continue;
        }
        let new_fwd: ForwardRateV1 = match rxn.forward_rate() {
            ForwardRateV1::Arrhenius(arr) => scale_arrhenius(*arr, factor)?.into(),
            ForwardRateV1::ElectronImpact(_) => {
                return Err(Refusal::new(
                    "FCHEM-IO-SCHEMA-INVALID",
                    format!(
                        "reaction '{}' uses electron-impact cross-section law (no scalar A_k)",
                        rxn.reaction().as_str()
                    ),
                    "Run Arrhenius sensitivity only on modified-Arrhenius elementary channels.",
                ));
            }
        };
        let new_pd = match rxn.pressure_dependence() {
            PressureDependenceV1::Independent => PressureDependenceV1::Independent,
            PressureDependenceV1::ThirdBody(tb) => PressureDependenceV1::ThirdBody(tb.clone()),
            PressureDependenceV1::Falloff {
                low_pressure_rate,
                colliders,
                broadening,
            } => PressureDependenceV1::Falloff {
                low_pressure_rate: scale_arrhenius(*low_pressure_rate, factor)?,
                colliders: colliders.clone(),
                broadening: *broadening,
            },
        };
        let mut rebuilt = ElementaryReactionV1::new(
            rxn.reaction().clone(),
            rxn.reactants().to_vec(),
            rxn.products().to_vec(),
            new_fwd,
        )
        .map_err(|e| {
            Refusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!("rebuild reaction failed: {e}"),
                "Check input reaction stoichiometry.",
            )
        })?
        .with_pressure_dependence(new_pd);
        if !rxn.is_reversible() {
            rebuilt = rebuilt.irreversible();
        }
        cloned.push(rebuilt);
    }
    IdealGasKineticsV1::new(
        mech.thermodynamics().clone(),
        mech.mechanism_id().to_string(),
        mech.mechanism_version(),
        cloned,
        mech.relative_mass_tolerance(),
    )
    .map_err(|e| {
        Refusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("IdealGasKineticsV1::new failed after scaling rxn {rxn_idx}: {e}"),
            "Verify mechanism thermodynamic bank integrity.",
        )
    })
}

/// Recover nonnegative `(q_fwd, q_rev)` [mol/(m3 s)] from exact signed net progress `q_net`
/// and dimensionless affinity `A = ln(q_fwd / q_rev)` with cancellation-safe `exp_m1`.
fn split_forward_reverse(q_net: f64, affinity: Option<f64>, reversible: bool) -> (f64, f64) {
    if !reversible {
        return (q_net.max(0.0), 0.0);
    }
    if q_net == 0.0 {
        return (0.0, 0.0);
    }
    match affinity {
        Some(a) if a.is_infinite() && a.is_sign_positive() => (q_net.max(0.0), 0.0),
        Some(a) if a.is_infinite() && a.is_sign_negative() => (0.0, (-q_net).max(0.0)),
        Some(a) if a.is_finite() && a > 0.0 => {
            let denom = -(-a).exp_m1();
            if denom > 0.0 && (q_net / denom).is_finite() {
                let qf = (q_net / denom).max(0.0);
                let qr = (qf - q_net).max(0.0);
                (qf, qr)
            } else {
                (q_net.max(0.0), 0.0)
            }
        }
        Some(a) if a.is_finite() && a < 0.0 => {
            let denom = -(a).exp_m1();
            if denom > 0.0 && ((-q_net) / denom).is_finite() {
                let qr = ((-q_net) / denom).max(0.0);
                let qf = (qr + q_net).max(0.0);
                (qf, qr)
            } else {
                (0.0, (-q_net).max(0.0))
            }
        }
        _ => {
            if q_net >= 0.0 {
                (q_net, 0.0)
            } else {
                (0.0, -q_net)
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Precomputed integer net stoichiometry for fast exact ROP & atom flux
// ---------------------------------------------------------------------------

struct MechanismTopology {
    species_names: Vec<String>,
    reaction_ids: Vec<String>,
    reaction_eqs: Vec<String>,
    reversible: Vec<bool>,
    /// Per reaction `k`: sparse `(species_idx, net_nu_ik)` with `net_nu_ik != 0`.
    net_stoich: Vec<Vec<(usize, i64)>>,
}

impl MechanismTopology {
    fn from_mech(mech: &IdealGasKineticsV1) -> Self {
        let em = mech.thermodynamics().elemental_matrix();
        let species_ids = em.species();
        let species_names: Vec<String> = species_ids
            .iter()
            .map(|s| s.as_str().to_string())
            .collect();
        let sp_map: BTreeMap<&str, usize> = species_ids
            .iter()
            .enumerate()
            .map(|(i, s)| (s.as_str(), i))
            .collect();
        let rxns = mech.reactions();
        let mut reaction_ids = Vec::with_capacity(rxns.len());
        let mut reaction_eqs = Vec::with_capacity(rxns.len());
        let mut reversible = Vec::with_capacity(rxns.len());
        let mut net_stoich = Vec::with_capacity(rxns.len());
        for rxn in rxns {
            reaction_ids.push(rxn.reaction().as_str().to_string());
            reaction_eqs.push(format_reaction_equation(rxn));
            reversible.push(rxn.is_reversible());
            let mut acc: BTreeMap<usize, i64> = BTreeMap::new();
            for (sp, ord) in rxn.reactants() {
                *acc.entry(sp_map[sp.as_str()]).or_insert(0) -= i64::from(*ord);
            }
            for (sp, ord) in rxn.products() {
                *acc.entry(sp_map[sp.as_str()]).or_insert(0) += i64::from(*ord);
            }
            let sparse: Vec<(usize, i64)> = acc.into_iter().filter(|&(_, nu)| nu != 0).collect();
            net_stoich.push(sparse);
        }
        Self {
            species_names,
            reaction_ids,
            reaction_eqs,
            reversible,
            net_stoich,
        }
    }

    fn species_index(&self, name: &str) -> Option<usize> {
        self.species_names.iter().position(|s| s == name)
    }
}

// ---------------------------------------------------------------------------
// Rate-of-Production (ROP) snapshot & trapezoid integration
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct RopSnapshot {
    t_s: f64,
    temperature_k: f64,
    /// Species molar inventory `n_i` [mol].
    amounts_mol: Vec<f64>,
    /// Molar net reaction progress `V * q_k` [mol/s].
    q_net_mol_s: Vec<f64>,
    /// Molar forward / reverse progress split [mol/s].
    q_fwd_mol_s: Vec<f64>,
    q_rev_mol_s: Vec<f64>,
    /// Molar reaction enthalpy `Δh_k` [J/mol].
    delta_h_j_mol: Vec<f64>,
    /// Exact molar species production `dn_i/dt = V * omega_i` from `fs-thermochem` [mol/s].
    dn_dt_exact: Vec<f64>,
    /// Exact max `|sum_k nu_ik * (V*q_k) - dn_i/dt|` relative residual.
    max_rel_rop_residual: f64,
    /// Max `|(q_fwd - q_rev) - q_net|` split residual (relative).
    max_rel_split_residual: f64,
}

fn evaluate_rop_snapshot(
    mech: &IdealGasKineticsV1,
    topo: &MechanismTopology,
    work: &mut KineticWorkspaceV1,
    t_s: f64,
    temperature_k: f64,
    volume_m3: f64,
    amounts: &[Amount],
) -> Result<RopSnapshot, Refusal> {
    if !t_s.is_finite() || !temperature_k.is_finite() || !volume_m3.is_finite() || volume_m3 <= 0.0
    {
        return Err(Refusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("invalid snapshot state t={t_s}, T={temperature_k}, V={volume_m3}"),
            "Provide finite t, T and strictly positive volume.",
        ));
    }
    let ns = topo.species_names.len();
    let nr = topo.reaction_ids.len();
    let mut amounts_mol = Vec::with_capacity(ns);
    let mut conc = Vec::with_capacity(ns);
    for a in amounts {
        let n = a.value().max(0.0);
        amounts_mol.push(n);
        conc.push(n / volume_m3);
    }
    mech.evaluate(Temperature::new(temperature_k), &conc, work, || false)
        .map_err(|e| {
            Refusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!("kinetics evaluate failed at t={t_s:e}, T={temperature_k:.2}: {e}"),
                "Ensure snapshot temperature and concentrations are within mechanism bounds.",
            )
        })?;
    let q_vol = work.reaction_rates().to_vec();
    let dh = work.reaction_enthalpies().to_vec();
    let sp_vol = work.species_rates();
    let affinities = work.dimensionless_affinities();

    let mut q_net_mol_s = Vec::with_capacity(nr);
    let mut q_fwd_mol_s = Vec::with_capacity(nr);
    let mut q_rev_mol_s = Vec::with_capacity(nr);
    let mut max_rel_split = 0.0_f64;
    for k in 0..nr {
        let qn = q_vol[k];
        let (qf, qr) = split_forward_reverse(qn, affinities[k], topo.reversible[k]);
        let denom = qf.abs().max(qr.abs()).max(qn.abs()).max(1e-30);
        let rel_sp = ((qf - qr) - qn).abs() / denom;
        if qf > 0.0 || qr > 0.0 {
            max_rel_split = max_rel_split.max(rel_sp);
        }
        q_net_mol_s.push(qn * volume_m3);
        q_fwd_mol_s.push(qf * volume_m3);
        q_rev_mol_s.push(qr * volume_m3);
    }

    // Exact compensated (Neumaier) summation over channels to compare against `V * omega_i`.
    let mut sum_pos = vec![0.0_f64; ns];
    let mut sum_comp = vec![0.0_f64; ns];
    let mut sum_abs = vec![0.0_f64; ns];
    for (k, sparse) in topo.net_stoich.iter().enumerate() {
        let qm = q_net_mol_s[k];
        if qm == 0.0 {
            continue;
        }
        for &(si, nu) in sparse {
            let term = (nu as f64) * qm;
            let s = sum_pos[si];
            let t = s + term;
            if s.abs() >= term.abs() {
                sum_comp[si] += (s - t) + term;
            } else {
                sum_comp[si] += (term - t) + s;
            }
            sum_pos[si] = t;
            sum_abs[si] += term.abs();
        }
    }

    let mut dn_dt_exact = Vec::with_capacity(ns);
    let mut max_rel_res = 0.0_f64;
    for i in 0..ns {
        let exact = sp_vol[i] * volume_m3;
        let recon = sum_pos[i] + sum_comp[i];
        let abs_err = (recon - exact).abs();
        let scale = sum_abs[i].max(exact.abs()).max(1e-30);
        let rel_err = if sum_abs[i] == 0.0 && exact == 0.0 {
            0.0
        } else {
            abs_err / scale
        };
        max_rel_res = max_rel_res.max(rel_err);
        dn_dt_exact.push(exact);
    }

    Ok(RopSnapshot {
        t_s,
        temperature_k,
        amounts_mol,
        q_net_mol_s,
        q_fwd_mol_s,
        q_rev_mol_s,
        delta_h_j_mol: dh,
        dn_dt_exact,
        max_rel_rop_residual: max_rel_res,
        max_rel_split_residual: max_rel_split,
    })
}

#[derive(Clone, Debug)]
struct RopChannelContribution {
    rxn_idx: usize,
    reaction_id: String,
    equation: String,
    net_rop: f64,
    gross_creation: f64,
    gross_destruction: f64,
}

fn rank_species_rop_at_snapshot(
    mech: &IdealGasKineticsV1,
    topo: &MechanismTopology,
    snap: &RopSnapshot,
    species_idx: usize,
    top_n: usize,
) -> (Vec<RopChannelContribution>, Vec<RopChannelContribution>) {
    let mut creation = Vec::new();
    let mut destruction = Vec::new();
    let sp_id = &mech.thermodynamics().elemental_matrix().species()[species_idx];
    for (k, rxn) in mech.reactions().iter().enumerate() {
        let react_ord: u32 = rxn
            .reactants()
            .iter()
            .filter(|(s, _)| s == sp_id)
            .map(|(_, o)| *o)
            .sum();
        let prod_ord: u32 = rxn
            .products()
            .iter()
            .filter(|(s, _)| s == sp_id)
            .map(|(_, o)| *o)
            .sum();
        let nu = i64::from(prod_ord) - i64::from(react_ord);
        if nu == 0 {
            continue;
        }
        let net = (nu as f64) * snap.q_net_mol_s[k];
        if net == 0.0 {
            continue;
        }
        let gross_c =
            f64::from(prod_ord) * snap.q_fwd_mol_s[k] + f64::from(react_ord) * snap.q_rev_mol_s[k];
        let gross_d = -(f64::from(react_ord) * snap.q_fwd_mol_s[k]
            + f64::from(prod_ord) * snap.q_rev_mol_s[k]);
        let item = RopChannelContribution {
            rxn_idx: k,
            reaction_id: topo.reaction_ids[k].clone(),
            equation: topo.reaction_eqs[k].clone(),
            net_rop: net,
            gross_creation: gross_c,
            gross_destruction: gross_d,
        };
        if net > 0.0 {
            creation.push(item);
        } else {
            destruction.push(item);
        }
    }
    creation.sort_by(|a, b| {
        b.net_rop
            .total_cmp(&a.net_rop)
            .then_with(|| a.rxn_idx.cmp(&b.rxn_idx))
    });
    destruction.sort_by(|a, b| {
        a.net_rop
            .total_cmp(&b.net_rop)
            .then_with(|| a.rxn_idx.cmp(&b.rxn_idx))
    });
    creation.truncate(top_n);
    destruction.truncate(top_n);
    (creation, destruction)
}

#[derive(Clone, Debug)]
struct IntegratedRop {
    /// `∫ |V * q_k| dt` [mol].
    int_abs_q_mol: Vec<f64>,
    /// `∫ |V * q_k * Δh_k| dt` [J].
    int_abs_heat_j: Vec<f64>,
    /// Max relative residual `|sum_k nu_ik * int_q_mol[k] - int_dn_exact_mol[i]| / scale`.
    max_rel_integrated_residual: f64,
}

fn integrate_rop_trapezoid(
    topo: &MechanismTopology,
    snapshots: &[RopSnapshot],
) -> Result<IntegratedRop, Refusal> {
    if snapshots.len() < 2 {
        return Err(Refusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            "trapezoid ROP integration requires at least 2 snapshots",
            "Record >= 2 strictly non-decreasing time points.",
        ));
    }
    let ns = topo.species_names.len();
    let nr = topo.reaction_ids.len();
    let mut int_q = vec![0.0_f64; nr];
    let mut int_abs_q = vec![0.0_f64; nr];
    let mut int_abs_heat = vec![0.0_f64; nr];
    let mut int_dn_exact = vec![0.0_f64; ns];

    for w in snapshots.windows(2) {
        let a = &w[0];
        let b = &w[1];
        let dt = b.t_s - a.t_s;
        if !dt.is_finite() || dt < 0.0 {
            return Err(Refusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!("non-monotone snapshot timestamps: {} -> {}", a.t_s, b.t_s),
                "Sort trajectory snapshots by non-decreasing time.",
            ));
        }
        let half_dt = 0.5 * dt;
        for k in 0..nr {
            int_q[k] += half_dt * (a.q_net_mol_s[k] + b.q_net_mol_s[k]);
            int_abs_q[k] += half_dt * (a.q_net_mol_s[k].abs() + b.q_net_mol_s[k].abs());
            let ha = (a.q_net_mol_s[k] * a.delta_h_j_mol[k]).abs();
            let hb = (b.q_net_mol_s[k] * b.delta_h_j_mol[k]).abs();
            int_abs_heat[k] += half_dt * (ha + hb);
        }
        for i in 0..ns {
            int_dn_exact[i] += half_dt * (a.dn_dt_exact[i] + b.dn_dt_exact[i]);
        }
    }

    let mut recon = vec![0.0_f64; ns];
    let mut abs_scale = vec![0.0_f64; ns];
    for (k, sparse) in topo.net_stoich.iter().enumerate() {
        let qk = int_q[k];
        let aq = int_abs_q[k];
        for &(si, nu) in sparse {
            recon[si] += (nu as f64) * qk;
            abs_scale[si] += (nu.abs() as f64) * aq;
        }
    }
    let mut max_rel_res = 0.0_f64;
    for i in 0..ns {
        let err = (recon[i] - int_dn_exact[i]).abs();
        let scale = abs_scale[i].max(int_dn_exact[i].abs()).max(1e-30);
        let rel = if abs_scale[i] == 0.0 && int_dn_exact[i] == 0.0 {
            0.0
        } else {
            err / scale
        };
        max_rel_res = max_rel_res.max(rel);
    }

    Ok(IntegratedRop {
        int_abs_q_mol: int_abs_q,
        int_abs_heat_j: int_abs_heat,
        max_rel_integrated_residual: max_rel_res,
    })
}

// ---------------------------------------------------------------------------
// Exact tracked-element atom-flux graph & deterministic plain SVG renderer
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct FluxEdge {
    from: String,
    to: String,
    net_atoms_mol: f64,
    raw_fwd_atoms_mol: f64,
    raw_rev_atoms_mol: f64,
    top_reactions: Vec<(String, String, f64)>,
}

#[derive(Clone, Debug)]
struct FluxNode {
    species: String,
    atoms_per_molecule: i64,
    in_net_mol: f64,
    out_net_mol: f64,
    in_raw_mol: f64,
    out_raw_mol: f64,
    int_dn_atoms_exact_mol: f64,
    state_delta_atoms_mol: f64,
    kirchhoff_abs_err_mol: f64,
    kirchhoff_rel_err: f64,
}

#[derive(Clone, Debug)]
struct ElementFluxGraph {
    element: String,
    t_start_s: f64,
    t_end_s: f64,
    total_element_inventory_mol: f64,
    max_inst_kirchhoff_rel_err: f64,
    max_int_kirchhoff_raw_rel_err: f64,
    max_int_kirchhoff_net_rel_err: f64,
    max_int_kirchhoff_abs_err_mol: f64,
    nodes: Vec<FluxNode>,
    edges: Vec<FluxEdge>,
}

impl ElementFluxGraph {
    fn net_edge(&self, from: &str, to: &str) -> f64 {
        self.edges
            .iter()
            .find(|e| e.from == from && e.to == to)
            .map_or(0.0, |e| e.net_atoms_mol)
    }

    fn to_json(&self) -> String {
        let mut s = String::from("{\n");
        let _ = writeln!(s, "  \"element\": {},", json_escape(&self.element));
        let _ = writeln!(s, "  \"t_start_s\": {},", json_f64(self.t_start_s));
        let _ = writeln!(s, "  \"t_end_s\": {},", json_f64(self.t_end_s));
        let _ = writeln!(
            s,
            "  \"total_element_inventory_mol\": {},",
            json_f64(self.total_element_inventory_mol)
        );
        let _ = writeln!(
            s,
            "  \"max_inst_kirchhoff_rel_err\": {},",
            json_f64(self.max_inst_kirchhoff_rel_err)
        );
        let _ = writeln!(
            s,
            "  \"max_int_kirchhoff_raw_rel_err\": {},",
            json_f64(self.max_int_kirchhoff_raw_rel_err)
        );
        let _ = writeln!(
            s,
            "  \"max_int_kirchhoff_net_rel_err\": {},",
            json_f64(self.max_int_kirchhoff_net_rel_err)
        );
        let _ = writeln!(
            s,
            "  \"max_int_kirchhoff_abs_err_mol\": {},",
            json_f64(self.max_int_kirchhoff_abs_err_mol)
        );
        s.push_str("  \"nodes\": [\n");
        for (idx, n) in self.nodes.iter().enumerate() {
            let comma = if idx + 1 == self.nodes.len() { "" } else { "," };
            let _ = writeln!(
                s,
                "    {{\"species\": {}, \"atoms_per_molecule\": {}, \"in_net_mol\": {}, \"out_net_mol\": {}, \"in_raw_mol\": {}, \"out_raw_mol\": {}, \"int_dn_atoms_exact_mol\": {}, \"state_delta_atoms_mol\": {}, \"kirchhoff_abs_err_mol\": {}, \"kirchhoff_rel_err\": {}}}{comma}",
                json_escape(&n.species),
                n.atoms_per_molecule,
                json_f64(n.in_net_mol),
                json_f64(n.out_net_mol),
                json_f64(n.in_raw_mol),
                json_f64(n.out_raw_mol),
                json_f64(n.int_dn_atoms_exact_mol),
                json_f64(n.state_delta_atoms_mol),
                json_f64(n.kirchhoff_abs_err_mol),
                json_f64(n.kirchhoff_rel_err),
            );
        }
        s.push_str("  ],\n  \"edges\": [\n");
        for (idx, e) in self.edges.iter().enumerate() {
            let comma = if idx + 1 == self.edges.len() { "" } else { "," };
            let mut rxn_json = String::from("[");
            for (r_i, (rid, eq, amt)) in e.top_reactions.iter().enumerate() {
                if r_i > 0 {
                    rxn_json.push_str(", ");
                }
                let _ = write!(
                    rxn_json,
                    "{{\"reaction_id\": {}, \"equation\": {}, \"atoms_mol\": {}}}",
                    json_escape(rid),
                    json_escape(eq),
                    json_f64(*amt)
                );
            }
            rxn_json.push(']');
            let _ = writeln!(
                s,
                "    {{\"from\": {}, \"to\": {}, \"net_atoms_mol\": {}, \"raw_fwd_atoms_mol\": {}, \"raw_rev_atoms_mol\": {}, \"top_reactions\": {rxn_json}}}{comma}",
                json_escape(&e.from),
                json_escape(&e.to),
                json_f64(e.net_atoms_mol),
                json_f64(e.raw_fwd_atoms_mol),
                json_f64(e.raw_rev_atoms_mol),
            );
        }
        s.push_str("  ]\n}");
        s
    }
}

fn build_element_flux_graph(
    mech: &IdealGasKineticsV1,
    topo: &MechanismTopology,
    snapshots: &[RopSnapshot],
    element_symbol: &str,
) -> Result<ElementFluxGraph, Refusal> {
    if snapshots.len() < 2 {
        return Err(Refusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            "flux graph requires at least 2 snapshots",
            "Provide a trajectory with >= 2 time points.",
        ));
    }
    let em = mech.thermodynamics().elemental_matrix();
    let elem_row = em
        .elements()
        .iter()
        .position(|e| e.as_str() == element_symbol)
        .ok_or_else(|| {
            let avail: Vec<&str> = em.elements().iter().map(|e| e.as_str()).collect();
            Refusal::new(
                "FCHEM-ID-UNKNOWN-ELEMENT",
                format!(
                    "element '{}' is absent from mechanism '{}' (present: {:?})",
                    element_symbol,
                    mech.mechanism_id(),
                    avail
                ),
                "Request an element declared in the mechanism's ElementalMatrix.",
            )
        })?;

    let ns = topo.species_names.len();
    let mut atom_counts = vec![0_i64; ns];
    for (col, slot) in atom_counts.iter_mut().enumerate() {
        let v = em.get(elem_row, col).unwrap_or(0);
        *slot = i64::try_from(v).unwrap_or(0);
    }

    // Check total inventory at t_0.
    let first = &snapshots[0];
    let last = snapshots.last().expect("len >= 2");
    let total_inv: f64 = (0..ns)
        .map(|i| (atom_counts[i] as f64) * first.amounts_mol[i])
        .sum();

    // Per reaction k, precompute positive-direction sources (nu < 0) and sinks (nu > 0) for element E.
    struct RxnElemTransfer {
        rxn_idx: usize,
        neg_terms: Vec<(usize, f64)>, // (species_idx, (-nu) * n_E)
        pos_terms: Vec<(usize, f64)>, // (species_idx, (+nu) * n_E)
        total_atoms: f64,
    }
    let mut transfers = Vec::new();
    for (k, sparse) in topo.net_stoich.iter().enumerate() {
        let mut neg = Vec::new();
        let mut pos = Vec::new();
        let mut sum_neg = 0.0_f64;
        let mut sum_pos = 0.0_f64;
        for &(si, nu) in sparse {
            let ne = atom_counts[si];
            if ne <= 0 {
                continue;
            }
            if nu < 0 {
                let a = ((-nu) * ne) as f64;
                neg.push((si, a));
                sum_neg += a;
            } else {
                let b = (nu * ne) as f64;
                pos.push((si, b));
                sum_pos += b;
            }
        }
        if sum_neg > 0.0 {
            debug_assert!((sum_neg - sum_pos).abs() < 1e-12);
            transfers.push(RxnElemTransfer {
                rxn_idx: k,
                neg_terms: neg,
                pos_terms: pos,
                total_atoms: sum_neg,
            });
        }
    }

    // Trapezoid weights `w_m` for every snapshot m = 0..M-1.
    let m_len = snapshots.len();
    let mut weights = vec![0.0_f64; m_len];
    for m in 0..m_len - 1 {
        let dt = snapshots[m + 1].t_s - snapshots[m].t_s;
        if !dt.is_finite() || dt < 0.0 {
            return Err(Refusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!(
                    "non-monotone trajectory timestamps: {} -> {}",
                    snapshots[m].t_s,
                    snapshots[m + 1].t_s
                ),
                "Provide non-decreasing snapshot times.",
            ));
        }
        weights[m] += 0.5 * dt;
        weights[m + 1] += 0.5 * dt;
    }

    let mut raw_edge_mol: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    let mut edge_rxn_mol: BTreeMap<(usize, usize, usize), f64> = BTreeMap::new();
    let mut int_dn_atoms_exact = vec![0.0_f64; ns];
    let mut max_inst_rel_err = 0.0_f64;

    for (m, snap) in snapshots.iter().enumerate() {
        let wm = weights[m];
        let mut inst_in = vec![0.0_f64; ns];
        let mut inst_out = vec![0.0_f64; ns];
        for tr in &transfers {
            let q = snap.q_net_mol_s[tr.rxn_idx];
            if q == 0.0 {
                continue;
            }
            let (srcs, dsts, mag) = if q > 0.0 {
                (&tr.neg_terms, &tr.pos_terms, q)
            } else {
                (&tr.pos_terms, &tr.neg_terms, -q)
            };
            let inv_t = 1.0 / tr.total_atoms;
            for &(si, a) in srcs {
                for &(dj, b) in dsts {
                    let rate_ij = mag * a * b * inv_t;
                    inst_out[si] += rate_ij;
                    inst_in[dj] += rate_ij;
                    let dmol = wm * rate_ij;
                    if dmol > 0.0 {
                        *raw_edge_mol.entry((si, dj)).or_insert(0.0) += dmol;
                        *edge_rxn_mol.entry((si, dj, tr.rxn_idx)).or_insert(0.0) += dmol;
                    }
                }
            }
        }
        for i in 0..ns {
            if atom_counts[i] == 0 {
                continue;
            }
            let exact_rate = (atom_counts[i] as f64) * snap.dn_dt_exact[i];
            int_dn_atoms_exact[i] += wm * exact_rate;
            let err = ((inst_in[i] - inst_out[i]) - exact_rate).abs();
            let scale = (inst_in[i] + inst_out[i]).max(exact_rate.abs());
            if scale > 0.0 {
                max_inst_rel_err = max_inst_rel_err.max(err / scale);
            }
        }
    }

    // Raw node sums.
    let mut in_raw = vec![0.0_f64; ns];
    let mut out_raw = vec![0.0_f64; ns];
    let mut unordered_pairs: BTreeSet<(usize, usize)> = BTreeSet::new();
    for (&(u, v), &val) in &raw_edge_mol {
        out_raw[u] += val;
        in_raw[v] += val;
        let pair = if u < v { (u, v) } else { (v, u) };
        unordered_pairs.insert(pair);
    }

    // Collapse bidirectional raw fluxes into net positive directed edges.
    let mut in_net = vec![0.0_f64; ns];
    let mut out_net = vec![0.0_f64; ns];
    let mut edges = Vec::new();
    for (u, v) in unordered_pairs {
        let f_uv = raw_edge_mol.get(&(u, v)).copied().unwrap_or(0.0);
        let f_vu = raw_edge_mol.get(&(v, u)).copied().unwrap_or(0.0);
        let (src, dst, net, fwd, rev) = if f_uv >= f_vu {
            (u, v, f_uv - f_vu, f_uv, f_vu)
        } else {
            (v, u, f_vu - f_uv, f_vu, f_uv)
        };
        if net <= 0.0 {
            continue;
        }
        out_net[src] += net;
        in_net[dst] += net;

        // Collect net per-reaction contribution on (src -> dst).
        let mut per_rxn: BTreeMap<usize, f64> = BTreeMap::new();
        for (&(a, b, k), &amt) in &edge_rxn_mol {
            if a == src && b == dst {
                *per_rxn.entry(k).or_insert(0.0) += amt;
            } else if a == dst && b == src {
                *per_rxn.entry(k).or_insert(0.0) -= amt;
            }
        }
        let mut ranked: Vec<(usize, f64)> = per_rxn.into_iter().filter(|&(_, v)| v > 0.0).collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        ranked.truncate(3);
        let top_reactions = ranked
            .into_iter()
            .map(|(k, amt)| {
                (
                    topo.reaction_ids[k].clone(),
                    topo.reaction_eqs[k].clone(),
                    amt,
                )
            })
            .collect();

        edges.push(FluxEdge {
            from: topo.species_names[src].clone(),
            to: topo.species_names[dst].clone(),
            net_atoms_mol: net,
            raw_fwd_atoms_mol: fwd,
            raw_rev_atoms_mol: rev,
            top_reactions,
        });
    }
    edges.sort_by(|a, b| {
        b.net_atoms_mol
            .total_cmp(&a.net_atoms_mol)
            .then_with(|| a.from.cmp(&b.from))
            .then_with(|| a.to.cmp(&b.to))
    });

    let mut nodes = Vec::new();
    let mut max_raw_rel = 0.0_f64;
    let mut max_net_rel = 0.0_f64;
    let mut max_abs = 0.0_f64;
    for i in 0..ns {
        if atom_counts[i] <= 0 {
            continue;
        }
        let exact = int_dn_atoms_exact[i];
        let raw_err = ((in_raw[i] - out_raw[i]) - exact).abs();
        let net_err = ((in_net[i] - out_net[i]) - exact).abs();
        let raw_scale = (in_raw[i] + out_raw[i]).max(exact.abs());
        let raw_rel = if raw_scale > 0.0 {
            raw_err / raw_scale
        } else {
            0.0
        };
        let net_rel = if raw_scale > 0.0 {
            net_err / raw_scale
        } else {
            0.0
        };
        max_raw_rel = max_raw_rel.max(raw_rel);
        max_net_rel = max_net_rel.max(net_rel);
        max_abs = max_abs.max(raw_err).max(net_err);
        let state_delta = (atom_counts[i] as f64) * (last.amounts_mol[i] - first.amounts_mol[i]);
        nodes.push(FluxNode {
            species: topo.species_names[i].clone(),
            atoms_per_molecule: atom_counts[i],
            in_net_mol: in_net[i],
            out_net_mol: out_net[i],
            in_raw_mol: in_raw[i],
            out_raw_mol: out_raw[i],
            int_dn_atoms_exact_mol: exact,
            state_delta_atoms_mol: state_delta,
            kirchhoff_abs_err_mol: net_err,
            kirchhoff_rel_err: net_rel,
        });
    }
    nodes.sort_by(|a, b| {
        (b.in_net_mol + b.out_net_mol)
            .total_cmp(&(a.in_net_mol + a.out_net_mol))
            .then_with(|| a.species.cmp(&b.species))
    });

    Ok(ElementFluxGraph {
        element: element_symbol.to_string(),
        t_start_s: first.t_s,
        t_end_s: last.t_s,
        total_element_inventory_mol: total_inv,
        max_inst_kirchhoff_rel_err: max_inst_rel_err,
        max_int_kirchhoff_raw_rel_err: max_raw_rel,
        max_int_kirchhoff_net_rel_err: max_net_rel,
        max_int_kirchhoff_abs_err_mol: max_abs,
        nodes,
        edges,
    })
}

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(c),
        }
    }
    out
}

/// Deterministic, self-contained plain SVG diagram of a tracked-element net atom-flux graph.
/// Uses strictly sorted `Vec`/`BTreeMap` collections and fixed numeric formatting so repeated
/// invocations produce byte-identical output with zero external rendering binaries.
fn render_flux_svg(
    graph: &ElementFluxGraph,
    title: &str,
    subtitle: &str,
    max_nodes: usize,
    min_rel_edge: f64,
) -> String {
    let max_edge = graph
        .edges
        .first()
        .map_or(1.0, |e| e.net_atoms_mol.max(1e-30));
    let mut kept_nodes: Vec<&FluxNode> = graph
        .nodes
        .iter()
        .filter(|n| n.in_net_mol + n.out_net_mol > 0.0)
        .take(max_nodes.max(2))
        .collect();
    if kept_nodes.is_empty() {
        kept_nodes = graph.nodes.iter().take(max_nodes.max(1)).collect();
    }
    let kept_set: BTreeSet<&str> = kept_nodes.iter().map(|n| n.species.as_str()).collect();
    let kept_edges: Vec<&FluxEdge> = graph
        .edges
        .iter()
        .filter(|e| {
            kept_set.contains(e.from.as_str())
                && kept_set.contains(e.to.as_str())
                && e.net_atoms_mol >= min_rel_edge * max_edge
        })
        .take(28)
        .collect();

    // Assign left-to-right column layers via longest DAG-relaxed path from highest net source.
    let mut primary_src = kept_nodes
        .iter()
        .max_by(|a, b| {
            (a.out_net_mol - a.in_net_mol)
                .total_cmp(&(b.out_net_mol - b.in_net_mol))
                .then_with(|| b.species.cmp(&a.species))
        })
        .map_or("", |n| n.species.as_str());
    if primary_src.is_empty() && !kept_nodes.is_empty() {
        primary_src = kept_nodes[0].species.as_str();
    }

    let mut layer: BTreeMap<&str, usize> = BTreeMap::new();
    let mut visited: BTreeSet<&str> = BTreeSet::new();
    let mut queue: std::collections::VecDeque<(&str, usize)> = std::collections::VecDeque::new();
    if !primary_src.is_empty() {
        layer.insert(primary_src, 0);
        visited.insert(primary_src);
        queue.push_back((primary_src, 0));
    }
    while let Some((u, d)) = queue.pop_front() {
        let mut outs: Vec<&FluxEdge> = kept_edges.iter().copied().filter(|e| e.from == u).collect();
        outs.sort_by(|a, b| {
            b.net_atoms_mol
                .total_cmp(&a.net_atoms_mol)
                .then_with(|| a.to.cmp(&b.to))
        });
        for e in outs {
            if !visited.contains(e.to.as_str()) {
                visited.insert(e.to.as_str());
                layer.insert(e.to.as_str(), d + 1);
                queue.push_back((e.to.as_str(), d + 1));
            }
        }
    }
    let max_bfs = layer.values().copied().max().unwrap_or(0);
    for n in &kept_nodes {
        layer.entry(n.species.as_str()).or_insert_with(|| {
            if n.out_net_mol >= n.in_net_mol {
                0
            } else {
                max_bfs
            }
        });
    }
    // Pull pure dominant terminal sink(s) to the rightmost column if not already there.
    let mut max_layer = layer.values().copied().max().unwrap_or(0).max(1);
    if let Some(sink) = kept_nodes
        .iter()
        .filter(|n| n.species.as_str() != primary_src)
        .max_by(|a, b| {
            (a.in_net_mol - a.out_net_mol)
                .total_cmp(&(b.in_net_mol - b.out_net_mol))
                .then_with(|| b.species.cmp(&a.species))
        })
        && sink.in_net_mol > sink.out_net_mol
    {
        let sink_l = layer[sink.species.as_str()];
        if sink_l < max_layer {
            layer.insert(sink.species.as_str(), max_layer);
        }
    }
    max_layer = layer.values().copied().max().unwrap_or(1).max(1);

    // Group nodes per column ordered by descending throughput, tie-broken alphabetically.
    let mut cols: BTreeMap<usize, Vec<&FluxNode>> = BTreeMap::new();
    for &n in &kept_nodes {
        cols.entry(layer[n.species.as_str()]).or_default().push(n);
    }
    for v in cols.values_mut() {
        v.sort_by(|a, b| {
            (b.in_net_mol + b.out_net_mol)
                .total_cmp(&(a.in_net_mol + a.out_net_mol))
                .then_with(|| a.species.cmp(&b.species))
        });
    }

    let width = 1180.0_f64;
    let max_rows = cols.values().map(Vec::len).max().unwrap_or(1);
    let height = (220.0 + (max_rows as f64) * 112.0).max(520.0);
    let margin_x = 105.0_f64;
    let usable_w = width - 2.0 * margin_x;
    let top_y = 122.0_f64;
    let bot_y = height - 76.0_f64;
    let usable_h = (bot_y - top_y).max(120.0);

    let mut pos: BTreeMap<&str, (f64, f64)> = BTreeMap::new();
    for (&col_idx, nodes_in_col) in &cols {
        let x = margin_x + usable_w * (col_idx as f64) / (max_layer as f64);
        let k = nodes_in_col.len();
        for (row_idx, n) in nodes_in_col.iter().enumerate() {
            let y = if k == 1 {
                top_y + 0.5 * usable_h
            } else {
                top_y + usable_h * ((row_idx as f64) + 0.5) / (k as f64)
            };
            pos.insert(n.species.as_str(), (x, y));
        }
    }

    let box_w = 108.0_f64;
    let box_h = 46.0_f64;
    let mut svg = String::new();
    let _ = writeln!(
        svg,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width:.0} {height:.0}\" width=\"{width:.0}\" height=\"{height:.0}\" font-family=\"ui-monospace, SFMono-Regular, Menlo, monospace\">"
    );
    svg.push_str("  <defs>\n");
    svg.push_str("    <marker id=\"arrow-major\" viewBox=\"0 0 10 10\" refX=\"9\" refY=\"5\" markerWidth=\"7\" markerHeight=\"7\" orient=\"auto-start-reverse\">\n");
    svg.push_str("      <path d=\"M 0 1.2 L 10 5 L 0 8.8 z\" fill=\"#0f4c81\"/>\n");
    svg.push_str("    </marker>\n");
    svg.push_str("    <marker id=\"arrow-minor\" viewBox=\"0 0 10 10\" refX=\"9\" refY=\"5\" markerWidth=\"6\" markerHeight=\"6\" orient=\"auto-start-reverse\">\n");
    svg.push_str("      <path d=\"M 0 1.5 L 10 5 L 0 8.5 z\" fill=\"#64748b\"/>\n");
    svg.push_str("    </marker>\n");
    svg.push_str("  </defs>\n");
    let _ = writeln!(
        svg,
        "  <rect x=\"0\" y=\"0\" width=\"{width:.0}\" height=\"{height:.0}\" fill=\"#f8fafc\"/>"
    );
    let _ = writeln!(
        svg,
        "  <rect x=\"18\" y=\"14\" width=\"{:.0}\" height=\"72\" rx=\"8\" fill=\"#ffffff\" stroke=\"#cbd5e1\" stroke-width=\"1.2\"/>",
        width - 36.0
    );
    let _ = writeln!(
        svg,
        "  <text x=\"36\" y=\"40\" font-size=\"18\" font-weight=\"bold\" fill=\"#0f172a\">{}</text>",
        xml_escape(title)
    );
    let _ = writeln!(
        svg,
        "  <text x=\"36\" y=\"62\" font-size=\"12\" fill=\"#475569\">{}</text>",
        xml_escape(subtitle)
    );
    let _ = writeln!(
        svg,
        "  <text x=\"{:.0}\" y=\"40\" text-anchor=\"end\" font-size=\"11\" font-weight=\"bold\" fill=\"#9a3412\">EPISTEMIC: ESTIMATED (admitted=false)</text>",
        width - 36.0
    );
    let _ = writeln!(
        svg,
        "  <text x=\"{:.0}\" y=\"62\" text-anchor=\"end\" font-size=\"11\" fill=\"#0f766e\">Kirchhoff max rel err: {:.2e} | max edge: {:.3e} mol-{}</text>",
        width - 36.0,
        graph.max_int_kirchhoff_net_rel_err,
        max_edge,
        xml_escape(&graph.element)
    );

    // Draw edges first (behind node cards).
    for (e_idx, e) in kept_edges.iter().enumerate() {
        let (x1, y1) = pos[e.from.as_str()];
        let (x2, y2) = pos[e.to.as_str()];
        let frac = (e.net_atoms_mol / max_edge).clamp(0.0, 1.0);
        let major = frac >= 0.15;
        let sw = 1.2 + 5.8 * frac.sqrt();
        let stroke = if major { "#0f4c81" } else { "#64748b" };
        let opacity = if major { 0.88 } else { 0.55 };
        let marker = if major {
            "url(#arrow-major)"
        } else {
            "url(#arrow-minor)"
        };

        let dx = x2 - x1;
        let dy = y2 - y1;
        let (sx, sy, tx, ty, cx1, cy1, cx2, cy2, lx, ly) = if dx.abs() < 1.0 {
            // Vertical edge inside same column: bow smoothly to the right.
            let sign = if e_idx % 2 == 0 { 1.0 } else { -1.0 };
            let bow = sign * (52.0 + (dy.abs() * 0.16).min(55.0));
            let sy0 = if dy > 0.0 {
                y1 + 0.5 * box_h
            } else {
                y1 - 0.5 * box_h
            };
            let ty0 = if dy > 0.0 {
                y2 - 0.5 * box_h
            } else {
                y2 + 0.5 * box_h
            };
            (
                x1 + sign * 0.25 * box_w,
                sy0,
                x2 + sign * 0.25 * box_w,
                ty0,
                x1 + bow,
                0.7 * sy0 + 0.3 * ty0,
                x2 + bow,
                0.3 * sy0 + 0.7 * ty0,
                x1 + 0.82 * bow,
                0.5 * (sy0 + ty0),
            )
        } else {
            let dir = if dx > 0.0 { 1.0 } else { -1.0 };
            let sx0 = x1 + dir * (0.5 * box_w + 1.0);
            let tx0 = x2 - dir * (0.5 * box_w + 3.0);
            let bend = if dx < 0.0 {
                // Backward arc arches gently above/below.
                if y1 <= y2 { -55.0 } else { 55.0 }
            } else if dy.abs() < 1.0 && dx > (usable_w / (max_layer as f64)) * 1.25 {
                // Skip-column straight horizontal edge bows slightly upward.
                -42.0
            } else {
                0.0
            };
            let mx = 0.5 * (sx0 + tx0);
            let my = 0.5 * (y1 + y2) + 0.75 * bend;
            (
                sx0,
                y1,
                tx0,
                y2,
                sx0 + 0.42 * (tx0 - sx0),
                y1 + bend,
                tx0 - 0.42 * (tx0 - sx0),
                y2 + bend,
                mx,
                my - 6.0,
            )
        };

        let _ = writeln!(
            svg,
            "  <path d=\"M {sx:.1} {sy:.1} C {cx1:.1} {cy1:.1}, {cx2:.1} {cy2:.1}, {tx:.1} {ty:.1}\" fill=\"none\" stroke=\"{stroke}\" stroke-width=\"{sw:.2}\" stroke-opacity=\"{opacity:.2}\" marker-end=\"{marker}\"/>"
        );
        if frac >= 0.04 {
            let pct = frac * 100.0;
            let _ = writeln!(
                svg,
                "  <rect x=\"{:.1}\" y=\"{:.1}\" width=\"46\" height=\"15\" rx=\"3\" fill=\"#f8fafc\" fill-opacity=\"0.88\"/>",
                lx - 23.0,
                ly - 11.0
            );
            let _ = writeln!(
                svg,
                "  <text x=\"{lx:.1}\" y=\"{ly:.1}\" text-anchor=\"middle\" font-size=\"10\" font-weight=\"{}\" fill=\"{stroke}\">{pct:.1}%</text>",
                if major { "bold" } else { "normal" }
            );
        }
    }

    // Draw species node cards.
    for n in &kept_nodes {
        let (x, y) = pos[n.species.as_str()];
        let net_delta = n.in_net_mol - n.out_net_mol;
        let (fill, border, text_col) = if net_delta < -0.05 * max_edge {
            ("#eff6ff", "#1d4ed8", "#1e3a8a")
        } else if net_delta > 0.05 * max_edge {
            ("#ecfdf5", "#047857", "#064e3b")
        } else {
            ("#ffffff", "#334155", "#0f172a")
        };
        let _ = writeln!(
            svg,
            "  <rect x=\"{:.1}\" y=\"{:.1}\" width=\"{box_w:.1}\" height=\"{box_h:.1}\" rx=\"8\" fill=\"{fill}\" stroke=\"{border}\" stroke-width=\"1.8\"/>",
            x - 0.5 * box_w,
            y - 0.5 * box_h
        );
        let _ = writeln!(
            svg,
            "  <text x=\"{x:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"13\" font-weight=\"bold\" fill=\"{text_col}\">{}</text>",
            y - 2.0,
            xml_escape(&n.species)
        );
        let thru = n.in_net_mol.max(n.out_net_mol);
        let _ = writeln!(
            svg,
            "  <text x=\"{x:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"9.5\" fill=\"#475569\">{:.2e} mol</text>",
            y + 14.0,
            thru
        );
    }

    // Footer legend.
    let fy = height - 26.0;
    let _ = writeln!(
        svg,
        "  <text x=\"24\" y=\"{fy:.1}\" font-size=\"10.5\" fill=\"#475569\">Blue=net source | White=intermediate | Green=net sink | Edge %=share of max net {}-atom transfer | Window [{:.2e}, {:.2e}] s | Zero Graphviz (deterministic SVG)</text>",
        xml_escape(&graph.element),
        graph.t_start_s,
        graph.t_end_s
    );
    svg.push_str("</svg>\n");
    svg
}

// ---------------------------------------------------------------------------
// Local parametric sensitivity engine + CLIFF_DISCONTINUITY detector
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
struct SensitivityRequest {
    eps: f64,
    as_confidence_interval: bool,
}

impl SensitivityRequest {
    fn validate(self) -> Result<(), Refusal> {
        if self.as_confidence_interval {
            return Err(Refusal::new(
                "FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL",
                "raw local parametric sensitivity S_k = (A_k/Q) dQ/dA_k cannot be reported as a statistical confidence interval without parameter covariance and prior/posterior calibration",
                "Set as_confidence_interval=false to obtain kind='local_parametric_sensitivity', or supply a calibrated parameter covariance matrix under FW-53 Bayesian inference.",
            ));
        }
        if !self.eps.is_finite() || self.eps <= 0.0 || self.eps >= 0.5 {
            return Err(Refusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!("relative perturbation eps must lie in (0, 0.5), got {}", self.eps),
                "Use eps in [1e-4, 0.1], default 1e-2.",
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SensitivityStatus {
    Ok,
    CliffDiscontinuity,
    ZeroBaseline,
}

impl SensitivityStatus {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "OK",
            Self::CliffDiscontinuity => "CLIFF_DISCONTINUITY",
            Self::ZeroBaseline => "ZERO_BASELINE",
        }
    }
}

#[derive(Clone, Debug)]
struct ScalarSensitivity {
    status: SensitivityStatus,
    s_eps: Option<f64>,
    s_half: Option<f64>,
    step_rel_diff: Option<f64>,
    q_minus: Option<f64>,
    q_plus: Option<f64>,
    note: Option<String>,
}

fn compute_central_fd(
    q0: Option<f64>,
    q_minus: Option<f64>,
    q_plus: Option<f64>,
    eps: f64,
    min_baseline: f64,
) -> ScalarSensitivity {
    let Some(base) = q0.filter(|v| v.is_finite()) else {
        return ScalarSensitivity {
            status: SensitivityStatus::CliffDiscontinuity,
            s_eps: None,
            s_half: None,
            step_rel_diff: None,
            q_minus,
            q_plus,
            note: Some("baseline observable absent/non-igniting".to_string()),
        };
    };
    if base.abs() <= min_baseline {
        return ScalarSensitivity {
            status: SensitivityStatus::ZeroBaseline,
            s_eps: None,
            s_half: None,
            step_rel_diff: None,
            q_minus,
            q_plus,
            note: Some(format!("|Q_0|={:e} <= {min_baseline:e}", base.abs())),
        };
    }
    match (
        q_minus.filter(|v| v.is_finite()),
        q_plus.filter(|v| v.is_finite()),
    ) {
        (Some(qm), Some(qp)) => {
            let s = (qp - qm) / (2.0 * eps * base);
            if !s.is_finite() || s.abs() > 1e6 {
                ScalarSensitivity {
                    status: SensitivityStatus::CliffDiscontinuity,
                    s_eps: None,
                    s_half: None,
                    step_rel_diff: None,
                    q_minus: Some(qm),
                    q_plus: Some(qp),
                    note: Some(format!("extreme non-smooth slope |S_k|={:e}", s.abs())),
                }
            } else {
                ScalarSensitivity {
                    status: SensitivityStatus::Ok,
                    s_eps: Some(s),
                    s_half: None,
                    step_rel_diff: None,
                    q_minus: Some(qm),
                    q_plus: Some(qp),
                    note: None,
                }
            }
        }
        (qm, qp) => ScalarSensitivity {
            status: SensitivityStatus::CliffDiscontinuity,
            s_eps: None,
            s_half: None,
            step_rel_diff: None,
            q_minus: qm,
            q_plus: qp,
            note: Some(format!(
                "ignite/non-ignite bracket jump across 1±{eps} (minus={}, plus={})",
                if qm.is_some() { "present" } else { "absent" },
                if qp.is_some() { "present" } else { "absent" },
            )),
        },
    }
}

fn attach_step_halving(primary: &mut ScalarSensitivity, half: ScalarSensitivity) {
    match (primary.s_eps, half.s_eps) {
        (Some(s1), Some(s2)) => {
            let denom = s1.abs().max(s2.abs());
            let rel = if denom > 1e-9 {
                (s1 - s2).abs() / denom
            } else {
                0.0
            };
            primary.s_half = Some(s2);
            primary.step_rel_diff = Some(rel);
            if denom >= 0.05 && rel > CLIFF_DIVERGENCE_RATIO {
                primary.status = SensitivityStatus::CliffDiscontinuity;
                primary.note = Some(format!(
                    "non-convergent step-halving S(eps)={s1:.4e} vs S(eps/2)={s2:.4e} (rel={rel:.3})"
                ));
                primary.s_eps = None;
            }
        }
        (Some(_), None) if half.status == SensitivityStatus::CliffDiscontinuity => {
            primary.status = SensitivityStatus::CliffDiscontinuity;
            primary.note = half.note;
            primary.s_eps = None;
        }
        _ => {}
    }
}

fn scalar_sens_to_json(s: &ScalarSensitivity) -> String {
    let f_opt = |o: Option<f64>| o.map_or_else(|| "null".to_string(), json_f64);
    let note_str = s
        .note
        .as_ref()
        .map_or_else(|| "null".to_string(), |m| json_escape(m));
    format!(
        "{{\"status\": \"{}\", \"s_eps\": {}, \"s_half\": {}, \"step_rel_diff\": {}, \"q_minus\": {}, \"q_plus\": {}, \"note\": {note_str}}}",
        s.status.as_str(),
        f_opt(s.s_eps),
        f_opt(s.s_half),
        f_opt(s.step_rel_diff),
        f_opt(s.q_minus),
        f_opt(s.q_plus),
    )
}

// ---------------------------------------------------------------------------
// Case 1: H2/O2 near 2nd explosion limit (ohmech, 10 species, 29 channels)
// ---------------------------------------------------------------------------

fn vessel_volume_m3() -> f64 {
    (4.0 / 3.0) * PI * R_VESSEL_M.powi(3)
}

fn h2_stoich_amounts(t0_k: f64, p_pa: f64, vol_m3: f64) -> (Vec<Amount>, f64) {
    let n_tot = p_pa * vol_m3 / (R * t0_k);
    let denom = 2.0 + 1.0 + H2_BATH_RATIO;
    let mut amts = vec![Amount::new(0.0); H2_SPECIES.len()];
    let idx = |name: &str| {
        H2_SPECIES
            .iter()
            .position(|&s| s == name)
            .expect("ohmech species")
    };
    amts[idx("H2")] = Amount::new(n_tot * 2.0 / denom);
    amts[idx("O2")] = Amount::new(n_tot * 1.0 / denom);
    amts[idx("N2")] = Amount::new(n_tot * H2_BATH_RATIO / denom);
    (amts, n_tot)
}

fn h2_controls(n_tot: f64, rtol: f64) -> IsochoricKineticsSolve {
    IsochoricKineticsSolve {
        method: IsochoricKineticsMethod::Sdirk2,
        minimum_temperature_k: H2_T_MIN,
        maximum_temperature_k: H2_T_MAX,
        energy_tolerance_j: (n_tot * 2.5e5 * 1e-10).max(1e-12),
        relative_tolerance: rtol,
        absolute_amount_tolerance_mol: (n_tot * 1e-10).max(1e-20),
        entropy_tolerance_j_k: (n_tot * 100.0 * 1e-7).max(1e-10),
        relative_conservation_tolerance: 1e-10,
        initial_step_s: 1e-7,
        maximum_step_s: 0.2,
        minimum_step_s: 1e-16,
        maximum_steps: 40_000,
        maximum_newton_iterations: 48,
        maximum_backtracks: 48,
        maximum_temperature_iterations: 96,
    }
}

#[derive(Clone, Debug)]
struct H2EvalResult {
    ignited: bool,
    tau_ign_s: Option<f64>,
    t_peak_k: f64,
    snapshots: Vec<RopSnapshot>,
}

/// Integrate `ohmech` in the `FW-52.03` vessel with exact bracket-bisected `tau_ign` (eliminating
/// coarse checkpoint interpolation kinks so central FD at `eps=1e-2` and `5e-3` agrees cleanly).
#[allow(clippy::too_many_arguments)]
fn eval_h2o2_point(
    mech: &IdealGasKineticsV1,
    topo: &MechanismTopology,
    t0_k: f64,
    p_pa: f64,
    t_max_s: f64,
    t_end_after_tau_opt: Option<f64>,
    record_snapshots: bool,
    rtol: f64,
) -> Result<H2EvalResult, String> {
    let vol_m3 = vessel_volume_m3();
    let volume = Volume::new(vol_m3);
    let (mut amts, n_tot) = h2_stoich_amounts(t0_k, p_pa, vol_m3);
    let mut reactor = IsochoricReactor::new(mech.clone(), h2_controls(n_tot, rtol), || false)
        .map_err(|e| format!("reactor init: {e}"))?;
    let bath = HeatBath::new(
        ThermalConductance::new(BATH_CONDUCTANCE_W_K),
        Temperature::new(t0_k),
    )
    .map_err(|e| format!("HeatBath: {e}"))?;
    let mut work = if record_snapshots {
        Some(KineticWorkspaceV1::new(mech).map_err(|e| format!("workspace: {e}"))?)
    } else {
        None
    };

    let target_t = t0_k + IGNITION_DT_K;
    let mut cur_t = 0.0_f64;
    let mut cur_temp = t0_k;
    let mut t_peak = t0_k;
    let mut tau_ign: Option<f64> = None;
    let mut snapshots = Vec::new();
    if let Some(w) = work.as_mut() {
        snapshots.push(
            evaluate_rop_snapshot(mech, topo, w, 0.0, cur_temp, vol_m3, &amts)
                .map_err(|e| e.to_string())?,
        );
    }

    let mut dt: f64 = if record_snapshots { 2e-4 } else { 5e-4 };
    let max_dt: f64 = if record_snapshots { 0.015 } else { 0.05 };
    let stop_at_t = t_end_after_tau_opt.unwrap_or(t_max_s);

    while cur_t < stop_at_t - 1e-14 {
        let step_dt = dt.min(stop_at_t - cur_t);
        let prev_t = cur_t;
        let prev_temp = cur_temp;
        let prev_amts = amts.clone();
        let view = reactor
            .advance_with_heat_bath(
                &amts,
                volume,
                Temperature::new(cur_temp),
                Time::new(step_dt),
                bath,
                || false,
            )
            .map_err(|e| format!("advance t={cur_t:e}: {e}"))?;
        let next_t = prev_t + step_dt;
        let next_temp = view.temperature().value();
        amts.copy_from_slice(view.amounts());

        if tau_ign.is_none() && next_temp >= target_t {
            // Refine exact crossing time inside [prev_t, next_t] by 8-step bisection.
            let mut lo_dt = 0.0_f64;
            let mut hi_dt = step_dt;
            let mut lo_t = prev_temp;
            let mut hi_t = next_temp;
            let mut lo_amts = prev_amts.clone();
            for _ in 0..10 {
                if (hi_dt - lo_dt) <= 1e-8 * next_t.max(1e-6) || (hi_t - lo_t).abs() < 1e-4 {
                    break;
                }
                let mid_delta = 0.5 * (hi_dt - lo_dt);
                let mv = reactor
                    .advance_with_heat_bath(
                        &lo_amts,
                        volume,
                        Temperature::new(lo_t),
                        Time::new(mid_delta),
                        bath,
                        || false,
                    )
                    .map_err(|e| format!("bisect t={}: {e}", prev_t + lo_dt))?;
                let mt = mv.temperature().value();
                if mt >= target_t {
                    hi_dt = lo_dt + mid_delta;
                    hi_t = mt;
                } else {
                    lo_dt += mid_delta;
                    lo_t = mt;
                    lo_amts.copy_from_slice(mv.amounts());
                }
            }
            let frac = if hi_t > lo_t {
                ((target_t - lo_t) / (hi_t - lo_t)).clamp(0.0, 1.0)
            } else {
                0.5
            };
            tau_ign = Some(prev_t + lo_dt + frac * (hi_dt - lo_dt));

            // If recording snapshots, also add dense samples right across the ignition front.
            if let Some(w) = work.as_mut() {
                let n_sub = 8usize;
                let sub_dt = step_dt / (n_sub as f64);
                let mut sa = prev_amts;
                let mut st = prev_temp;
                for s_i in 1..n_sub {
                    if let Ok(sv) = reactor.advance_with_heat_bath(
                        &sa,
                        volume,
                        Temperature::new(st),
                        Time::new(sub_dt),
                        bath,
                        || false,
                    ) {
                        st = sv.temperature().value();
                        t_peak = t_peak.max(st);
                        sa.copy_from_slice(sv.amounts());
                        snapshots.push(
                            evaluate_rop_snapshot(
                                mech,
                                topo,
                                w,
                                prev_t + (s_i as f64) * sub_dt,
                                st,
                                vol_m3,
                                &sa,
                            )
                            .map_err(|e| e.to_string())?,
                        );
                    }
                }
            }
        }

        cur_t = next_t;
        cur_temp = next_temp;
        t_peak = t_peak.max(cur_temp);
        if let Some(w) = work.as_mut() {
            snapshots.push(
                evaluate_rop_snapshot(mech, topo, w, cur_t, cur_temp, vol_m3, &amts)
                    .map_err(|e| e.to_string())?,
            );
        }

        // Stop early if caller only needs `tau_ign` + peak right after crossing.
        if t_end_after_tau_opt.is_none() && tau_ign.is_some() {
            // Take a few small steps to capture post-ignition adiabatic peak T cleanly.
            let extra = 0.008;
            if cur_t - tau_ign.unwrap_or(0.0) >= extra {
                break;
            }
            dt = 0.002;
        } else {
            dt = (dt * 1.35).min(max_dt);
        }
    }

    Ok(H2EvalResult {
        ignited: tau_ign.is_some(),
        tau_ign_s: tau_ign,
        t_peak_k: t_peak,
        snapshots,
    })
}

#[derive(Clone, Debug)]
struct H2ChannelSens {
    rxn_idx: usize,
    reaction_id: String,
    equation: String,
    tau_ign: ScalarSensitivity,
    t_peak: ScalarSensitivity,
}

// ---------------------------------------------------------------------------
// Case 2: CH4/air autoignition & NOx (GRI-Mech 3.0, 53 species, 325 channels)
// ---------------------------------------------------------------------------

fn gri_feed_amounts(phi: f64) -> Vec<Amount> {
    let n_ch4 = 1.0_f64;
    let n_o2 = 2.0 / phi;
    let n_n2 = 3.76 * n_o2;
    let mut amts = vec![Amount::new(0.0); GRI_SPECIES.len()];
    let idx = |name: &str| {
        GRI_SPECIES
            .iter()
            .position(|&s| s == name)
            .expect("GRI-3.0 species")
    };
    amts[idx("CH4")] = Amount::new(n_ch4);
    amts[idx("O2")] = Amount::new(n_o2);
    amts[idx("N2")] = Amount::new(n_n2);
    amts
}

fn gri_controls(n_tot: f64, rtol: f64) -> IsobaricKineticsSolve {
    IsobaricKineticsSolve {
        method: IsobaricKineticsMethod::Sdirk2,
        minimum_temperature_k: GRI_T_MIN,
        maximum_temperature_k: GRI_T_MAX,
        energy_tolerance_j: (n_tot * 3e5 * 1e-9).max(1e-6),
        relative_tolerance: rtol,
        absolute_amount_tolerance_mol: (n_tot * 1e-10).max(1e-16),
        // GRI-Mech 3.0 retains 16 originally irreversible channels (disclosed explicitly).
        entropy_tolerance_j_k: (n_tot * 1e-3).max(1e-5),
        relative_conservation_tolerance: 1e-11,
        initial_step_s: 1e-8,
        maximum_step_s: 0.01,
        minimum_step_s: 1e-16,
        maximum_steps: 25_000,
        maximum_newton_iterations: 48,
        maximum_backtracks: 48,
        maximum_temperature_iterations: 96,
    }
}

fn ideal_gas_volume_m3(amounts: &[Amount], temp_k: f64, pressure_pa: f64) -> f64 {
    let n_tot: f64 = amounts.iter().map(|a| a.value().max(0.0)).sum();
    n_tot * R * temp_k / pressure_pa
}

fn mole_fraction(amounts: &[Amount], idx: usize) -> f64 {
    let n_tot: f64 = amounts.iter().map(|a| a.value().max(0.0)).sum();
    if n_tot > 0.0 {
        amounts[idx].value().max(0.0) / n_tot
    } else {
        0.0
    }
}

#[derive(Clone, Debug)]
struct GriEvalResult {
    tau_ign_s: Option<f64>,
    t_peak_k: f64,
    x_co_end: f64,
    x_no_end: f64,
    max_rel_elem_err: f64,
    rel_enthalpy_err: f64,
    snapshots: Vec<RopSnapshot>,
}

#[allow(clippy::too_many_arguments)]
fn eval_gri_isobaric(
    mech: &IdealGasKineticsV1,
    topo: &MechanismTopology,
    phi: f64,
    t0_k: f64,
    pressure_pa: f64,
    t_end_s: f64,
    record_snapshots: bool,
    rtol: f64,
) -> Result<GriEvalResult, String> {
    let mut amts = gri_feed_amounts(phi);
    let n_tot: f64 = amts.iter().map(|a| a.value()).sum();
    let mut reactor = IsobaricReactor::new(mech.clone(), gri_controls(n_tot, rtol), || false)
        .map_err(|e| format!("IsobaricReactor init: {e}"))?;
    let pressure = Pressure::new(pressure_pa);
    let target_t = t0_k + IGNITION_DT_K;
    let co_idx = topo.species_index("CO").expect("CO");
    let no_idx = topo.species_index("NO").expect("NO");
    let mut work = if record_snapshots {
        Some(KineticWorkspaceV1::new(mech).map_err(|e| format!("workspace: {e}"))?)
    } else {
        None
    };

    let mut cur_t = 0.0_f64;
    let mut cur_temp = t0_k;
    let mut t_peak = t0_k;
    let mut tau_ign: Option<f64> = None;
    let mut h_start: Option<f64> = None;
    let mut rel_h_err = 0.0_f64;
    let mut max_elem = 0.0_f64;
    let mut snapshots = Vec::new();

    if let Some(w) = work.as_mut() {
        let v0 = ideal_gas_volume_m3(&amts, cur_temp, pressure_pa);
        snapshots.push(
            evaluate_rop_snapshot(mech, topo, w, 0.0, cur_temp, v0, &amts)
                .map_err(|e| e.to_string())?,
        );
    }

    // Fine schedule through induction/ignition, wider post-flame for thermal NO accumulation.
    let mut dt: f64 = if record_snapshots { 2.0e-6 } else { 5.0e-6 };
    while cur_t < t_end_s - 1e-15 {
        let step_dt = dt.min(t_end_s - cur_t);
        let prev_t = cur_t;
        let prev_temp = cur_temp;
        let prev_amts = amts.clone();
        let view = reactor
            .advance_adiabatic(
                &amts,
                pressure,
                Temperature::new(cur_temp),
                Time::new(step_dt),
                || false,
            )
            .map_err(|e| format!("GRI advance t={cur_t:e}: {e}"))?;
        if h_start.is_none() {
            h_start = Some(view.target_enthalpy().value());
        }
        let h0 = h_start.unwrap_or(1.0);
        rel_h_err = rel_h_err.max((view.enthalpy().value() - h0).abs() / h0.abs().max(1.0));
        max_elem = max_elem.max(view.balance().maximum_relative_element_residual);
        let next_t = prev_t + step_dt;
        let next_temp = view.temperature().value();
        amts.copy_from_slice(view.amounts());

        if tau_ign.is_none() && next_temp >= target_t {
            // Refine `tau_ign` by 9-step bisection inside `[prev_t, next_t]`.
            let mut lo_dt = 0.0_f64;
            let mut hi_dt = step_dt;
            let mut lo_t = prev_temp;
            let mut hi_t = next_temp;
            let mut lo_amts = prev_amts.clone();
            for _ in 0..9 {
                if (hi_dt - lo_dt) <= 1e-7 * next_t.max(1e-8) || (hi_t - lo_t).abs() < 1e-3 {
                    break;
                }
                let mid_delta = 0.5 * (hi_dt - lo_dt);
                let mv = reactor
                    .advance_adiabatic(
                        &lo_amts,
                        pressure,
                        Temperature::new(lo_t),
                        Time::new(mid_delta),
                        || false,
                    )
                    .map_err(|e| format!("GRI bisect t={}: {e}", prev_t + lo_dt))?;
                let mt = mv.temperature().value();
                if mt >= target_t {
                    hi_dt = lo_dt + mid_delta;
                    hi_t = mt;
                } else {
                    lo_dt += mid_delta;
                    lo_t = mt;
                    lo_amts.copy_from_slice(mv.amounts());
                }
            }
            let frac = if hi_t > lo_t {
                ((target_t - lo_t) / (hi_t - lo_t)).clamp(0.0, 1.0)
            } else {
                0.5
            };
            tau_ign = Some(prev_t + lo_dt + frac * (hi_dt - lo_dt));

            // Sub-sample steeply through the ignition front on baseline flux trajectory so
            // intermediate carbon carriers (CH3, CH3O, CH2O, HCO, CO) are resolved cleanly.
            if let Some(w) = work.as_mut() {
                let n_sub = 16usize;
                let sub_dt = step_dt / (n_sub as f64);
                let mut sa = prev_amts;
                let mut st = prev_temp;
                for s_i in 1..n_sub {
                    if let Ok(sv) = reactor.advance_adiabatic(
                        &sa,
                        pressure,
                        Temperature::new(st),
                        Time::new(sub_dt),
                        || false,
                    ) {
                        st = sv.temperature().value();
                        t_peak = t_peak.max(st);
                        sa.copy_from_slice(sv.amounts());
                        let sv_vol = ideal_gas_volume_m3(&sa, st, pressure_pa);
                        snapshots.push(
                            evaluate_rop_snapshot(
                                mech,
                                topo,
                                w,
                                prev_t + (s_i as f64) * sub_dt,
                                st,
                                sv_vol,
                                &sa,
                            )
                            .map_err(|e| e.to_string())?,
                        );
                    }
                }
            }
        }

        cur_t = next_t;
        cur_temp = next_temp;
        t_peak = t_peak.max(cur_temp);
        if let Some(w) = work.as_mut() {
            let v_cur = ideal_gas_volume_m3(&amts, cur_temp, pressure_pa);
            snapshots.push(
                evaluate_rop_snapshot(mech, topo, w, cur_t, cur_temp, v_cur, &amts)
                    .map_err(|e| e.to_string())?,
            );
        }

        dt = if tau_ign.is_none() {
            if record_snapshots {
                (dt * 1.18).min(8.0e-6)
            } else {
                (dt * 1.35).min(2.5e-5)
            }
        } else if record_snapshots {
            (dt * 1.35).min(1.5e-4)
        } else {
            (dt * 1.8).min(5.0e-4)
        };
    }

    Ok(GriEvalResult {
        tau_ign_s: tau_ign,
        t_peak_k: t_peak,
        x_co_end: mole_fraction(&amts, co_idx),
        x_no_end: mole_fraction(&amts, no_idx),
        max_rel_elem_err: max_elem,
        rel_enthalpy_err: rel_h_err,
        snapshots,
    })
}

/// Pure physics-based screening of all 325 GRI-Mech 3.0 channels from baseline integrated ROP and
/// heat release (zero hardcoded reaction IDs!).
fn screen_gri_channels(
    topo: &MechanismTopology,
    int_rop: &IntegratedRop,
    top_ign_co: usize,
    top_no: usize,
) -> (Vec<usize>, Vec<usize>, Vec<usize>) {
    let nr = topo.reaction_ids.len();
    let max_heat = int_rop
        .int_abs_heat_j
        .iter()
        .copied()
        .fold(0.0_f64, f64::max)
        .max(1e-30);
    let ign_species: Vec<usize> = ["OH", "H", "O", "HO2", "CH3", "CH4", "CH2O", "HCO", "CO"]
        .iter()
        .filter_map(|s| topo.species_index(s))
        .collect();
    let no_species: Vec<usize> = ["NO", "N", "N2O", "HCN"]
        .iter()
        .filter_map(|s| topo.species_index(s))
        .collect();

    // Per-species max |nu_ik * int_abs_q[k]| for scale-free scoring.
    let mut sp_max = vec![0.0_f64; topo.species_names.len()];
    for (k, sparse) in topo.net_stoich.iter().enumerate() {
        let aq = int_rop.int_abs_q_mol[k];
        for &(si, nu) in sparse {
            let v = (nu.abs() as f64) * aq;
            if v > sp_max[si] {
                sp_max[si] = v;
            }
        }
    }

    let mut ign_scores: Vec<(usize, f64)> = Vec::with_capacity(nr);
    let mut no_scores: Vec<(usize, f64)> = Vec::with_capacity(nr);
    for (k, sparse) in topo.net_stoich.iter().enumerate() {
        let aq = int_rop.int_abs_q_mol[k];
        let mut s_ign = int_rop.int_abs_heat_j[k] / max_heat;
        let mut s_no = 0.0_f64;
        for &(si, nu) in sparse {
            if sp_max[si] <= 0.0 {
                continue;
            }
            let frac = ((nu.abs() as f64) * aq) / sp_max[si];
            if ign_species.contains(&si) {
                s_ign += frac;
            }
            if no_species.contains(&si) {
                s_no += frac;
            }
        }
        ign_scores.push((k, s_ign));
        if s_no > 0.0 {
            no_scores.push((k, s_no));
        }
    }
    ign_scores.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    no_scores.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let ign_pick: Vec<usize> = ign_scores.into_iter().take(top_ign_co).map(|x| x.0).collect();
    let no_pick: Vec<usize> = no_scores.into_iter().take(top_no).map(|x| x.0).collect();
    let mut union_set = BTreeSet::new();
    for &k in &ign_pick {
        union_set.insert(k);
    }
    for &k in &no_pick {
        union_set.insert(k);
    }
    let union: Vec<usize> = union_set.into_iter().collect();
    (ign_pick, no_pick, union)
}

#[derive(Clone, Debug)]
struct GriChannelSens {
    rxn_idx: usize,
    reaction_id: String,
    equation: String,
    tau_ign: ScalarSensitivity,
    t_peak: ScalarSensitivity,
    x_co_end: ScalarSensitivity,
    x_no_end: ScalarSensitivity,
}

// ---------------------------------------------------------------------------
// Deterministic parallel mapper (fixed index order, <= MAX_PARALLEL_THREADS)
// ---------------------------------------------------------------------------

fn parallel_map_ordered<T, U, F>(items: &[T], n_threads: usize, f: F) -> Vec<U>
where
    T: Sync,
    U: Send,
    F: Fn(&T) -> U + Sync,
{
    let workers = n_threads.clamp(1, MAX_PARALLEL_THREADS).min(items.len().max(1));
    if workers <= 1 || items.len() <= 1 {
        return items.iter().map(&f).collect();
    }
    let chunk_size = items.len().div_ceil(workers);
    let mut out_chunks: Vec<Vec<U>> = Vec::new();
    thread::scope(|scope| {
        let mut handles = Vec::new();
        for chunk in items.chunks(chunk_size) {
            let f_ref = &f;
            handles.push(scope.spawn(move || chunk.iter().map(f_ref).collect::<Vec<U>>()));
        }
        for h in handles {
            out_chunks.push(h.join().expect("worker thread panicked"));
        }
    });
    out_chunks.into_iter().flatten().collect()
}

// ---------------------------------------------------------------------------
// Custom 3-reaction mechanism ROP check + Pass 1/2 hardening regressions
// ---------------------------------------------------------------------------

struct CustomMechAudit {
    rop_max_rel_err: f64,
    h_kirchhoff_rel_err: f64,
    hardening_refusals: Vec<String>,
    surrogate_pair_ok: bool,
}

fn run_custom_mech_and_parser_audit(h2_mech: &IdealGasKineticsV1) -> Result<CustomMechAudit, String> {
    let bank = h2_mech.thermodynamics();
    let good_json = r#"{
        "mechanism_id": "custom-h2-3rxn-rop",
        "mechanism_version": 1,
        "rate_units": "cm-mol-s-cal",
        "reactions": [
            {"id": "c-r1", "reactants": {"H": 1, "O2": 1}, "products": {"O": 1, "OH": 1}, "arrhenius": {"a": 2.65e16, "b": -0.6707, "ea": 17041.0}, "reversible": true},
            {"id": "c-r2", "reactants": {"O": 1, "H2": 1}, "products": {"H": 1, "OH": 1}, "arrhenius": {"a": 3.87e4, "b": 2.7, "ea": 6260.0}, "reversible": true},
            {"id": "c-r3", "reactants": {"OH": 1, "H2": 1}, "products": {"H": 1, "H2O": 1}, "arrhenius": {"a": 2.16e8, "b": 1.51, "ea": 3430.0}, "reversible": true}
        ]
    }"#;
    let loaded = load_custom_mechanism_json(good_json, bank)
        .map_err(|e| format!("valid custom mech failed: {} ({})", e.code, e.message))?;
    let c_mech = &loaded.mechanism;
    let c_topo = MechanismTopology::from_mech(c_mech);
    let mut work = KineticWorkspaceV1::new(c_mech).map_err(|e| format!("c work: {e}"))?;
    let mut amts0 = vec![Amount::new(0.0); H2_SPECIES.len()];
    let mut amts1 = vec![Amount::new(0.0); H2_SPECIES.len()];
    for (name, v0, v1) in [
        ("H2", 0.02, 0.018),
        ("O2", 0.01, 0.009),
        ("H", 1e-4, 2e-4),
        ("O", 5e-5, 1e-4),
        ("OH", 8e-5, 1.5e-4),
        ("H2O", 1e-3, 3e-3),
        ("N2", 0.07, 0.07),
    ] {
        let idx = c_topo.species_index(name).expect("species");
        amts0[idx] = Amount::new(v0);
        amts1[idx] = Amount::new(v1);
    }
    let s0 = evaluate_rop_snapshot(c_mech, &c_topo, &mut work, 0.0, 1200.0, 1e-3, &amts0)
        .map_err(|e| e.to_string())?;
    let s1 = evaluate_rop_snapshot(c_mech, &c_topo, &mut work, 1e-4, 1300.0, 1e-3, &amts1)
        .map_err(|e| e.to_string())?;
    let h_graph = build_element_flux_graph(c_mech, &c_topo, &[s0.clone(), s1.clone()], "H")
        .map_err(|e| e.to_string())?;
    let rop_err = s0.max_rel_rop_residual.max(s1.max_rel_rop_residual);
    if rop_err >= 1e-12 {
        return Err(format!("custom mech ROP err too high: {rop_err:e}"));
    }
    if h_graph.max_int_kirchhoff_net_rel_err >= 1e-11 {
        return Err(format!(
            "custom mech Kirchhoff err too high: {:e}",
            h_graph.max_int_kirchhoff_net_rel_err
        ));
    }

    // Regression checks for Pass 1/2 bug fixes in support/custom_mech.rs (fail-closed optional types).
    let bad_cases: &[(&str, &str, &str)] = &[
        (
            "reversible_as_string",
            "FCHEM-IO-SCHEMA-INVALID",
            r#"{"mechanism_id":"bad1","rate_units":"m-mol-s-J","reactions":[{"id":"r1","reactants":{"H":1,"O2":1},"products":{"O":1,"OH":1},"arrhenius":{"a":1e8,"b":0.0,"ea":7e4},"reversible":"false"}]}"#,
        ),
        (
            "mechanism_version_as_string",
            "FCHEM-IO-SCHEMA-INVALID",
            r#"{"mechanism_id":"bad2","mechanism_version":"1","rate_units":"m-mol-s-J","reactions":[{"id":"r1","reactants":{"H":1,"O2":1},"products":{"O":1,"OH":1},"arrhenius":{"a":1e8,"b":0.0,"ea":7e4}}]}"#,
        ),
        (
            "mechanism_version_overflow_u32",
            "FCHEM-IO-SCHEMA-INVALID",
            r#"{"mechanism_id":"bad3","mechanism_version":5000000000,"rate_units":"m-mol-s-J","reactions":[{"id":"r1","reactants":{"H":1,"O2":1},"products":{"O":1,"OH":1},"arrhenius":{"a":1e8,"b":0.0,"ea":7e4}}]}"#,
        ),
        (
            "collider_default_as_string",
            "FCHEM-CLM-INVALID-AMOUNT",
            r#"{"mechanism_id":"bad4","rate_units":"m-mol-s-J","reactions":[{"id":"r1","reactants":{"H":1,"O2":1},"products":{"O":1,"OH":1},"arrhenius":{"a":1e8,"b":0.0,"ea":7e4},"pressure_dependence":{"kind":"third_body","default":"1.0"}}]}"#,
        ),
    ];
    let mut refusals = Vec::new();
    for &(label, expected_code, payload) in bad_cases {
        match load_custom_mechanism_json(payload, bank) {
            Err(e) if e.code == expected_code => {
                refusals.push(format!("{label}:{}", e.code));
            }
            Err(e) => {
                return Err(format!(
                    "expected {expected_code} for {label}, got {}",
                    e.code
                ));
            }
            Ok(_) => {
                return Err(format!(
                    "bad custom mech case '{label}' was silently accepted!"
                ));
            }
        }
    }

    // Regression check for mini_json UTF-16 surrogate pair + chunked ASCII parsing.
    let parsed_emoji = mini_json::parse_json(r#"{"emoji":"\uD83D\uDE00","plain":"hello_world_0123456789"}"#)
        .map_err(|e| format!("surrogate pair parse failed: {e}"))?;
    let emoji_ok = parsed_emoji
        .get("emoji")
        .and_then(mini_json::JsonValue::as_str)
        == Some("\u{1F600}");
    let plain_ok = parsed_emoji
        .get("plain")
        .and_then(mini_json::JsonValue::as_str)
        == Some("hello_world_0123456789");
    if !(emoji_ok && plain_ok) {
        return Err("mini_json surrogate pair / ASCII chunk decode mismatch".to_string());
    }

    Ok(CustomMechAudit {
        rop_max_rel_err: rop_err,
        h_kirchhoff_rel_err: h_graph.max_int_kirchhoff_net_rel_err,
        hardening_refusals: refusals,
        surrogate_pair_ok: true,
    })
}

// ---------------------------------------------------------------------------
// Full FW-52.05 orchestrator
// ---------------------------------------------------------------------------

struct LabArtifacts {
    json: String,
    ch4_c_svg: String,
    ch4_n_svg: String,
    ch4_c_svg_b3: String,
    ch4_n_svg_b3: String,
    h2_wall_s: f64,
    gri_wall_s: f64,
    total_wall_s: f64,
    h2_top_neg_id: String,
    h2_top_neg_s: f64,
    h2_top_pos_id: String,
    h2_top_pos_s: f64,
    gri_zeldovich_id: String,
    gri_zeldovich_s_no: f64,
}

fn run_rop_sensitivity_lab() -> Result<LabArtifacts, String> {
    let t_total = Instant::now();
    let n_threads = thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .min(MAX_PARALLEL_THREADS);

    // -----------------------------------------------------------------------
    // 0. Planted negative refusal checks (FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL,
    //    FCHEM-ID-UNKNOWN-ELEMENT, invalid eps, synthetic cliff jump)
    // -----------------------------------------------------------------------
    let ci_req = SensitivityRequest {
        eps: EPS_PRIMARY,
        as_confidence_interval: true,
    };
    let ci_refusal = ci_req
        .validate()
        .expect_err("as_confidence_interval=true MUST be refused");
    assert_eq!(ci_refusal.code, "FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL");

    let bad_eps_refusal = SensitivityRequest {
        eps: 0.0,
        as_confidence_interval: false,
    }
    .validate()
    .expect_err("eps=0 must be refused");
    assert_eq!(bad_eps_refusal.code, "FCHEM-IO-SCHEMA-INVALID");

    let valid_req = SensitivityRequest {
        eps: EPS_PRIMARY,
        as_confidence_interval: false,
    };
    valid_req.validate().map_err(|e| e.to_string())?;

    // Synthetic cliff step-halving check (non-convergent jump must tag CLIFF_DISCONTINUITY).
    let mut syn_cliff = compute_central_fd(Some(1.0), Some(1.0), Some(2.0), EPS_PRIMARY, 1e-12);
    let syn_half = compute_central_fd(Some(1.0), Some(1.0), Some(2.0), EPS_HALF, 1e-12);
    attach_step_halving(&mut syn_cliff, syn_half);
    if syn_cliff.status != SensitivityStatus::CliffDiscontinuity || syn_cliff.s_eps.is_some() {
        return Err("synthetic step cliff failed to classify as CLIFF_DISCONTINUITY".to_string());
    }

    // -----------------------------------------------------------------------
    // 1. Live H2/O2 near 2nd explosion limit (`ohmech`, 10 species, 29 channels)
    // -----------------------------------------------------------------------
    let h2_mech = cantera_h2o2(HydrogenCalorics::ContinuousAt300K)
        .map_err(|e| format!("cantera_h2o2: {e}"))?;
    // Run fast custom 3-reaction ROP/Kirchhoff + Pass 1/2 parser hardening check first (fail-fast).
    let custom_audit = run_custom_mech_and_parser_audit(&h2_mech)?;
    let t_h2 = Instant::now();
    let h2_topo = MechanismTopology::from_mech(&h2_mech);
    let h2_t0_k = 760.0_f64;
    let h2_p_pa = 6000.0_f64; // safely inside igniting peninsula, just below FW-52.03 p2 = 8022.26 Pa
    let h2_t_max_s = 10.0_f64;
    let h2_rtol = 1e-7_f64;

    let h2_base = eval_h2o2_point(
        &h2_mech, &h2_topo, h2_t0_k, h2_p_pa, h2_t_max_s, None, true, h2_rtol,
    )?;
    let h2_tau0 = h2_base
        .tau_ign_s
        .ok_or_else(|| format!("H2/O2 baseline failed to ignite at T0={h2_t0_k} K, p={h2_p_pa} Pa"))?;
    let h2_t_end = (h2_tau0 + 0.012).min(h2_t_max_s);
    let h2_int_rop = integrate_rop_trapezoid(&h2_topo, &h2_base.snapshots)
        .map_err(|e| e.to_string())?;
    let h2_max_inst_rop_rel = h2_base
        .snapshots
        .iter()
        .map(|s| s.max_rel_rop_residual)
        .fold(0.0_f64, f64::max);
    let h2_max_split_rel = h2_base
        .snapshots
        .iter()
        .map(|s| s.max_rel_split_residual)
        .fold(0.0_f64, f64::max);
    if h2_max_inst_rop_rel >= 1e-12 || h2_int_rop.max_rel_integrated_residual >= 1e-12 {
        return Err(format!(
            "H2/O2 ROP residual exceeded 1e-12: inst={h2_max_inst_rop_rel:e}, int={:e}",
            h2_int_rop.max_rel_integrated_residual
        ));
    }

    let h2_h_flux = build_element_flux_graph(&h2_mech, &h2_topo, &h2_base.snapshots, "H")
        .map_err(|e| e.to_string())?;
    let h2_o_flux = build_element_flux_graph(&h2_mech, &h2_topo, &h2_base.snapshots, "O")
        .map_err(|e| e.to_string())?;
    if h2_h_flux.max_inst_kirchhoff_rel_err >= 1e-11
        || h2_h_flux.max_int_kirchhoff_net_rel_err >= 1e-11
        || h2_o_flux.max_int_kirchhoff_net_rel_err >= 1e-11
    {
        return Err("H2/O2 Kirchhoff residual exceeded 1e-11".to_string());
    }

    // Absent element refusal on `ohmech` ("Cl").
    let cl_refusal_h2 = build_element_flux_graph(&h2_mech, &h2_topo, &h2_base.snapshots, "Cl")
        .expect_err("absent element Cl must be refused");
    assert_eq!(cl_refusal_h2.code, "FCHEM-ID-UNKNOWN-ELEMENT");

    // Peak-rate snapshot near ignition for ranked H & OH ROP table.
    let h2_ign_snap = h2_base
        .snapshots
        .iter()
        .min_by(|a, b| {
            (a.t_s - h2_tau0)
                .abs()
                .total_cmp(&(b.t_s - h2_tau0).abs())
        })
        .expect("nonempty H2 snapshots");
    let h_sp = h2_topo.species_index("H").expect("H");
    let (h_create, h_destroy) =
        rank_species_rop_at_snapshot(&h2_mech, &h2_topo, h2_ign_snap, h_sp, 5);

    // Full 29-channel central-FD sensitivity on `ohmech` (eps = 1e-2).
    let h2_indices: Vec<usize> = (0..h2_mech.reactions().len()).collect();
    let h2_sens_t_max = (h2_tau0 * 3.0).max(h2_t_end + 0.05).min(h2_t_max_s);
    let mut h2_sens: Vec<H2ChannelSens> = parallel_map_ordered(&h2_indices, n_threads, |&k| {
        let m_minus = scale_reaction_rate(&h2_mech, k, 1.0 - EPS_PRIMARY).expect("scale minus");
        let m_plus = scale_reaction_rate(&h2_mech, k, 1.0 + EPS_PRIMARY).expect("scale plus");
        let r_m = eval_h2o2_point(
            &m_minus,
            &h2_topo,
            h2_t0_k,
            h2_p_pa,
            h2_sens_t_max,
            None,
            false,
            h2_rtol,
        )
        .ok();
        let r_p = eval_h2o2_point(
            &m_plus,
            &h2_topo,
            h2_t0_k,
            h2_p_pa,
            h2_sens_t_max,
            None,
            false,
            h2_rtol,
        )
        .ok();
        let tau_s = compute_central_fd(
            Some(h2_tau0),
            r_m.as_ref().and_then(|r| r.tau_ign_s),
            r_p.as_ref().and_then(|r| r.tau_ign_s),
            EPS_PRIMARY,
            1e-12,
        );
        let tp_s = compute_central_fd(
            Some(h2_base.t_peak_k),
            r_m.as_ref().map(|r| r.t_peak_k),
            r_p.as_ref().map(|r| r.t_peak_k),
            EPS_PRIMARY,
            1.0,
        );
        H2ChannelSens {
            rxn_idx: k,
            reaction_id: h2_topo.reaction_ids[k].clone(),
            equation: h2_topo.reaction_eqs[k].clone(),
            tau_ign: tau_s,
            t_peak: tp_s,
        }
    });

    // Step-size invariance check (eps=1e-2 vs 5e-3) on top-10 ranked `tau_ign` channels.
    let mut h2_rank: Vec<usize> = (0..h2_sens.len()).collect();
    h2_rank.sort_by(|&a, &b| {
        let va = h2_sens[a].tau_ign.s_eps.map_or(-1.0, f64::abs);
        let vb = h2_sens[b].tau_ign.s_eps.map_or(-1.0, f64::abs);
        vb.total_cmp(&va).then_with(|| a.cmp(&b))
    });
    let h2_top10_idx: Vec<usize> = h2_rank.iter().copied().take(10).collect();
    let h2_halves: Vec<(usize, ScalarSensitivity, ScalarSensitivity)> =
        parallel_map_ordered(&h2_top10_idx, n_threads, |&k| {
            let m_minus = scale_reaction_rate(&h2_mech, k, 1.0 - EPS_HALF).expect("scale -");
            let m_plus = scale_reaction_rate(&h2_mech, k, 1.0 + EPS_HALF).expect("scale +");
            let r_m = eval_h2o2_point(
                &m_minus,
                &h2_topo,
                h2_t0_k,
                h2_p_pa,
                h2_sens_t_max,
                None,
                false,
                h2_rtol,
            )
            .ok();
            let r_p = eval_h2o2_point(
                &m_plus,
                &h2_topo,
                h2_t0_k,
                h2_p_pa,
                h2_sens_t_max,
                None,
                false,
                h2_rtol,
            )
            .ok();
            let tau_h = compute_central_fd(
                Some(h2_tau0),
                r_m.as_ref().and_then(|r| r.tau_ign_s),
                r_p.as_ref().and_then(|r| r.tau_ign_s),
                EPS_HALF,
                1e-12,
            );
            let tp_h = compute_central_fd(
                Some(h2_base.t_peak_k),
                r_m.as_ref().map(|r| r.t_peak_k),
                r_p.as_ref().map(|r| r.t_peak_k),
                EPS_HALF,
                1.0,
            );
            (k, tau_h, tp_h)
        });
    let mut h2_max_top10_step_diff = 0.0_f64;
    for (k, tau_h, tp_h) in h2_halves {
        attach_step_halving(&mut h2_sens[k].tau_ign, tau_h);
        attach_step_halving(&mut h2_sens[k].t_peak, tp_h);
        if h2_sens[k].tau_ign.status == SensitivityStatus::Ok
            && h2_sens[k].tau_ign.s_eps.map_or(0.0, f64::abs) >= 1e-3
            && let Some(rd) = h2_sens[k].tau_ign.step_rel_diff
        {
            h2_max_top10_step_diff = h2_max_top10_step_diff.max(rd);
        }
    }
    if h2_max_top10_step_diff > STEP_INVARIANCE_LIMIT {
        return Err(format!(
            "H2/O2 top-10 step invariance failed: max rel diff {h2_max_top10_step_diff:.4} > {STEP_INVARIANCE_LIMIT}"
        ));
    }

    // Verify textbook 2nd-limit competition by exact net stoichiometry (strips explicit collider
    // catalysts like N2/O2/H2O/AR in `ohmech` — zero hardcoded reaction IDs!).
    let (branch_idx, top_neg_id, top_neg_eq, top_neg_s) = h2_sens
        .iter()
        .filter_map(|c| {
            c.tau_ign
                .s_eps
                .map(|v| (c.rxn_idx, c.reaction_id.clone(), c.equation.clone(), v))
        })
        .min_by(|a, b| a.3.total_cmp(&b.3))
        .ok_or("no finite negative H2/O2 sensitivity")?;
    let (top_pos_idx, top_pos_id, top_pos_eq, top_pos_s) = h2_sens
        .iter()
        .filter_map(|c| {
            c.tau_ign
                .s_eps
                .map(|v| (c.rxn_idx, c.reaction_id.clone(), c.equation.clone(), v))
        })
        .max_by(|a, b| a.3.total_cmp(&b.3))
        .ok_or("no finite positive H2/O2 sensitivity")?;
    let top_neg_is_branch = matches_unordered_net_stoich(
        &h2_mech.reactions()[branch_idx],
        &[("H", 1), ("O2", 1)],
        &[("O", 1), ("OH", 1)],
    );
    let top_pos_is_term = matches_unordered_net_stoich(
        &h2_mech.reactions()[top_pos_idx],
        &[("H", 1), ("O2", 1)],
        &[("HO2", 1)],
    );
    let sum_ho2_term_s: f64 = h2_sens
        .iter()
        .filter(|c| {
            matches_unordered_net_stoich(
                &h2_mech.reactions()[c.rxn_idx],
                &[("H", 1), ("O2", 1)],
                &[("HO2", 1)],
            )
        })
        .filter_map(|c| c.tau_ign.s_eps)
        .sum();
    if !top_neg_is_branch || top_neg_s >= -0.5 {
        return Err(format!(
            "expected strongest negative H2/O2 S_k to be H+O2<=>O+OH (< -0.5), got {top_neg_id} ({top_neg_eq}) S={top_neg_s:.4}"
        ));
    }
    if !top_pos_is_term || top_pos_s <= 0.3 {
        return Err(format!(
            "expected strongest positive H2/O2 S_k to be H+O2+M<=>HO2+M (> 0.3), got {top_pos_id} ({top_pos_eq}) S={top_pos_s:.4}"
        ));
    }

    // Live 2nd-limit explosion cliff probe: locate p_cliff near FW-52.03's 8022.26 Pa where
    // perturbing H+O2<=>O+OH by (1 ± 0.01) jumps ignite <-> non-ignite!
    let mut lo_p = 7700.0_f64;
    let mut hi_p = 8350.0_f64;
    let mut p_cliff = 8022.0_f64;
    let m_br_minus = scale_reaction_rate(&h2_mech, branch_idx, 1.0 - EPS_PRIMARY)
        .map_err(|e| e.to_string())?;
    let m_br_plus = scale_reaction_rate(&h2_mech, branch_idx, 1.0 + EPS_PRIMARY)
        .map_err(|e| e.to_string())?;
    let mut live_cliff_sens = ScalarSensitivity {
        status: SensitivityStatus::Ok,
        s_eps: None,
        s_half: None,
        step_rel_diff: None,
        q_minus: None,
        q_plus: None,
        note: None,
    };
    let mut cliff_base_ignited = false;
    let mut cliff_minus_ignited = false;
    let mut cliff_plus_ignited = false;
    for iter in 0..8 {
        if iter > 0 {
            p_cliff = 0.5 * (lo_p + hi_p);
        }
        let r0 = eval_h2o2_point(
            &h2_mech, &h2_topo, h2_t0_k, p_cliff, h2_t_max_s, None, false, 1e-6,
        )
        .ok();
        let rm = eval_h2o2_point(
            &m_br_minus, &h2_topo, h2_t0_k, p_cliff, h2_t_max_s, None, false, 1e-6,
        )
        .ok();
        let rp = eval_h2o2_point(
            &m_br_plus, &h2_topo, h2_t0_k, p_cliff, h2_t_max_s, None, false, 1e-6,
        )
        .ok();
        let i0 = r0.as_ref().is_some_and(|r| r.ignited);
        let im = rm.as_ref().is_some_and(|r| r.ignited);
        let ip = rp.as_ref().is_some_and(|r| r.ignited);
        if im != ip {
            cliff_base_ignited = i0;
            cliff_minus_ignited = im;
            cliff_plus_ignited = ip;
            live_cliff_sens = compute_central_fd(
                r0.as_ref().and_then(|r| r.tau_ign_s),
                rm.as_ref().and_then(|r| r.tau_ign_s),
                rp.as_ref().and_then(|r| r.tau_ign_s),
                EPS_PRIMARY,
                1e-12,
            );
            break;
        }
        if i0 {
            lo_p = p_cliff;
        } else {
            hi_p = p_cliff;
        }
    }
    if live_cliff_sens.status != SensitivityStatus::CliffDiscontinuity {
        return Err(format!(
            "live 2nd-limit cliff probe near p={p_cliff:.1} Pa did not trigger CLIFF_DISCONTINUITY"
        ));
    }
    let h2_wall_s = t_h2.elapsed().as_secs_f64();

    // Sort H2/O2 sensitivities by |S_k| descending for reporting.
    h2_sens.sort_by(|a, b| {
        let va = a.tau_ign.s_eps.map_or(-1.0, f64::abs);
        let vb = b.tau_ign.s_eps.map_or(-1.0, f64::abs);
        vb.total_cmp(&va).then_with(|| a.rxn_idx.cmp(&b.rxn_idx))
    });

    // -----------------------------------------------------------------------
    // 2. Live CH4/air autoignition & NOx (`GRI-Mech 3.0`, 53 sp / 325 rxns)
    // -----------------------------------------------------------------------
    let t_gri = Instant::now();
    let gri_mech =
        cantera_gri30(Gri30Calorics::ContinuousAt300K).map_err(|e| format!("cantera_gri30: {e}"))?;
    let gri_topo = MechanismTopology::from_mech(&gri_mech);
    let gri_phi = 0.6_f64;
    let gri_t0_k = 1600.0_f64;
    let gri_p_pa = 10.0 * P_ATM;
    let gri_t_end_s = 1.2e-3_f64; // ~16x tau_ign (~75 us): full C oxidation + strong thermal Zeldovich NO
    let gri_rtol = 1e-6_f64;

    let gri_base = eval_gri_isobaric(
        &gri_mech,
        &gri_topo,
        gri_phi,
        gri_t0_k,
        gri_p_pa,
        gri_t_end_s,
        true,
        gri_rtol,
    )?;
    let gri_tau0 = gri_base
        .tau_ign_s
        .ok_or("CH4/air baseline failed to ignite at phi=0.6, T0=1600 K, p=10 atm")?;
    let gri_int_rop = integrate_rop_trapezoid(&gri_topo, &gri_base.snapshots)
        .map_err(|e| e.to_string())?;
    let gri_max_inst_rop_rel = gri_base
        .snapshots
        .iter()
        .map(|s| s.max_rel_rop_residual)
        .fold(0.0_f64, f64::max);
    if gri_max_inst_rop_rel >= 1e-12 || gri_int_rop.max_rel_integrated_residual >= 1e-12 {
        return Err(format!(
            "GRI-3.0 ROP residual exceeded 1e-12: inst={gri_max_inst_rop_rel:e}, int={:e}",
            gri_int_rop.max_rel_integrated_residual
        ));
    }

    // Tracked C & N flux graphs (plus absent-element Cl refusal on GRI-3.0).
    let c_flux = build_element_flux_graph(&gri_mech, &gri_topo, &gri_base.snapshots, "C")
        .map_err(|e| e.to_string())?;
    let n_flux = build_element_flux_graph(&gri_mech, &gri_topo, &gri_base.snapshots, "N")
        .map_err(|e| e.to_string())?;
    if c_flux.max_inst_kirchhoff_rel_err >= 1e-11
        || c_flux.max_int_kirchhoff_raw_rel_err >= 1e-11
        || c_flux.max_int_kirchhoff_net_rel_err >= 1e-11
        || n_flux.max_inst_kirchhoff_rel_err >= 1e-11
        || n_flux.max_int_kirchhoff_raw_rel_err >= 1e-11
        || n_flux.max_int_kirchhoff_net_rel_err >= 1e-11
    {
        return Err(format!(
            "GRI-3.0 Kirchhoff residual exceeded 1e-11: C={:e}, N={:e}",
            c_flux.max_int_kirchhoff_net_rel_err, n_flux.max_int_kirchhoff_net_rel_err
        ));
    }
    let cl_refusal_gri = build_element_flux_graph(&gri_mech, &gri_topo, &gri_base.snapshots, "Cl")
        .expect_err("absent element Cl must be refused on GRI-3.0");
    assert_eq!(cl_refusal_gri.code, "FCHEM-ID-UNKNOWN-ELEMENT");

    // Verify textbook CH4 -> CH3 -> (CH2O / CH3O) -> HCO -> CO -> CO2 backbone emerges!
    let f_ch4_ch3 = c_flux.net_edge("CH4", "CH3");
    let f_ch3_ch2o = c_flux.net_edge("CH3", "CH2O");
    let f_ch3_ch3o = c_flux.net_edge("CH3", "CH3O");
    let f_ch3o_ch2o = c_flux.net_edge("CH3O", "CH2O");
    let f_ch2o_hco = c_flux.net_edge("CH2O", "HCO");
    let f_hco_co = c_flux.net_edge("HCO", "CO");
    let f_co_co2 = c_flux.net_edge("CO", "CO2");
    if f_ch4_ch3 <= 0.0
        || (f_ch3_ch2o + f_ch3_ch3o) <= 0.0
        || f_ch2o_hco <= 0.0
        || f_hco_co <= 0.0
        || f_co_co2 <= 0.0
    {
        return Err(format!(
            "CH4 C-flux backbone missing positive edge: CH4->CH3={f_ch4_ch3:e}, CH3->CH2O={f_ch3_ch2o:e}, CH3->CH3O={f_ch3_ch3o:e}, CH2O->HCO={f_ch2o_hco:e}, HCO->CO={f_hco_co:e}, CO->CO2={f_co_co2:e}"
        ));
    }

    // Deterministic plain SVG rendering + byte-identity check!
    let ch4_c_svg = render_flux_svg(
        &c_flux,
        "GRI-Mech 3.0 Carbon (C) Net Atom-Flux Graph — CH4/air Autoignition",
        "phi=0.60, T0=1600 K, p=10 atm, isobaric adiabatic [0, 1.2 ms], 53 species / 325 channels (16 irreversible)",
        12,
        0.01,
    );
    let ch4_c_svg_repeat = render_flux_svg(
        &c_flux,
        "GRI-Mech 3.0 Carbon (C) Net Atom-Flux Graph — CH4/air Autoignition",
        "phi=0.60, T0=1600 K, p=10 atm, isobaric adiabatic [0, 1.2 ms], 53 species / 325 channels (16 irreversible)",
        12,
        0.01,
    );
    if ch4_c_svg != ch4_c_svg_repeat {
        return Err("ch4_c_flux.svg failed deterministic byte-identity check".to_string());
    }
    let ch4_n_svg = render_flux_svg(
        &n_flux,
        "GRI-Mech 3.0 Nitrogen (N) Net Atom-Flux Graph — Thermal & Prompt NOx",
        "phi=0.60, T0=1600 K, p=10 atm, isobaric adiabatic [0, 1.2 ms], 53 species / 325 channels (16 irreversible)",
        12,
        0.005,
    );
    let ch4_n_svg_repeat = render_flux_svg(
        &n_flux,
        "GRI-Mech 3.0 Nitrogen (N) Net Atom-Flux Graph — Thermal & Prompt NOx",
        "phi=0.60, T0=1600 K, p=10 atm, isobaric adiabatic [0, 1.2 ms], 53 species / 325 channels (16 irreversible)",
        12,
        0.005,
    );
    if ch4_n_svg != ch4_n_svg_repeat {
        return Err("ch4_n_flux.svg failed deterministic byte-identity check".to_string());
    }
    let ch4_c_svg_b3 = format!("b3:{}", fs_blake3::hash_bytes(ch4_c_svg.as_bytes()).to_hex());
    let ch4_n_svg_b3 = format!("b3:{}", fs_blake3::hash_bytes(ch4_n_svg.as_bytes()).to_hex());

    // Ranked CO & NO ROP at end-of-ignition snapshot.
    let gri_ign_snap = gri_base
        .snapshots
        .iter()
        .min_by(|a, b| {
            (a.t_s - gri_tau0)
                .abs()
                .total_cmp(&(b.t_s - gri_tau0).abs())
        })
        .expect("nonempty GRI snapshots");
    let no_sp = gri_topo.species_index("NO").expect("NO");
    let gri_post_snap = gri_base.snapshots.last().expect("last GRI snapshot");
    let (no_create, no_destroy) =
        rank_species_rop_at_snapshot(&gri_mech, &gri_topo, gri_post_snap, no_sp, 5);
    let oh_sp = gri_topo.species_index("OH").expect("OH");
    let (oh_create, oh_destroy) =
        rank_species_rop_at_snapshot(&gri_mech, &gri_topo, gri_ign_snap, oh_sp, 5);

    // Pure physics-based screening -> top 15 ignition/CO + top 6 NO channels (union <= 21).
    let (ign_pick, no_pick, screened_union) = screen_gri_channels(&gri_topo, &gri_int_rop, 15, 6);
    let mut gri_sens: Vec<GriChannelSens> =
        parallel_map_ordered(&screened_union, n_threads, |&k| {
            let m_minus =
                scale_reaction_rate(&gri_mech, k, 1.0 - EPS_PRIMARY).expect("scale GRI minus");
            let m_plus =
                scale_reaction_rate(&gri_mech, k, 1.0 + EPS_PRIMARY).expect("scale GRI plus");
            let r_m = eval_gri_isobaric(
                &m_minus,
                &gri_topo,
                gri_phi,
                gri_t0_k,
                gri_p_pa,
                gri_t_end_s,
                false,
                gri_rtol,
            )
            .ok();
            let r_p = eval_gri_isobaric(
                &m_plus,
                &gri_topo,
                gri_phi,
                gri_t0_k,
                gri_p_pa,
                gri_t_end_s,
                false,
                gri_rtol,
            )
            .ok();
            GriChannelSens {
                rxn_idx: k,
                reaction_id: gri_topo.reaction_ids[k].clone(),
                equation: gri_topo.reaction_eqs[k].clone(),
                tau_ign: compute_central_fd(
                    Some(gri_tau0),
                    r_m.as_ref().and_then(|r| r.tau_ign_s),
                    r_p.as_ref().and_then(|r| r.tau_ign_s),
                    EPS_PRIMARY,
                    1e-12,
                ),
                t_peak: compute_central_fd(
                    Some(gri_base.t_peak_k),
                    r_m.as_ref().map(|r| r.t_peak_k),
                    r_p.as_ref().map(|r| r.t_peak_k),
                    EPS_PRIMARY,
                    1.0,
                ),
                x_co_end: compute_central_fd(
                    Some(gri_base.x_co_end),
                    r_m.as_ref().map(|r| r.x_co_end),
                    r_p.as_ref().map(|r| r.x_co_end),
                    EPS_PRIMARY,
                    1e-15,
                ),
                x_no_end: compute_central_fd(
                    Some(gri_base.x_no_end),
                    r_m.as_ref().map(|r| r.x_no_end),
                    r_p.as_ref().map(|r| r.x_no_end),
                    EPS_PRIMARY,
                    1e-15,
                ),
            }
        });

    // Step-size invariance check (eps=1e-2 vs 5e-3) on top-10 ranked `tau_ign` + top-3 `x_no_end`.
    let mut gri_tau_order: Vec<usize> = (0..gri_sens.len()).collect();
    gri_tau_order.sort_by(|&a, &b| {
        let va = gri_sens[a].tau_ign.s_eps.map_or(-1.0, f64::abs);
        let vb = gri_sens[b].tau_ign.s_eps.map_or(-1.0, f64::abs);
        vb.total_cmp(&va).then_with(|| a.cmp(&b))
    });
    let mut gri_no_order: Vec<usize> = (0..gri_sens.len()).collect();
    gri_no_order.sort_by(|&a, &b| {
        let va = gri_sens[a].x_no_end.s_eps.map_or(-1.0, f64::abs);
        let vb = gri_sens[b].x_no_end.s_eps.map_or(-1.0, f64::abs);
        vb.total_cmp(&va).then_with(|| a.cmp(&b))
    });
    let mut half_pos_set = BTreeSet::new();
    for &p in gri_tau_order.iter().take(10) {
        half_pos_set.insert(p);
    }
    for &p in gri_no_order.iter().take(3) {
        half_pos_set.insert(p);
    }
    let half_positions: Vec<usize> = half_pos_set.into_iter().collect();
    let gri_halves: Vec<(
        usize,
        ScalarSensitivity,
        ScalarSensitivity,
        ScalarSensitivity,
        ScalarSensitivity,
    )> = parallel_map_ordered(&half_positions, n_threads, |&pos| {
        let k = gri_sens[pos].rxn_idx;
        let m_minus = scale_reaction_rate(&gri_mech, k, 1.0 - EPS_HALF).expect("scale GRI -");
        let m_plus = scale_reaction_rate(&gri_mech, k, 1.0 + EPS_HALF).expect("scale GRI +");
        let r_m = eval_gri_isobaric(
            &m_minus,
            &gri_topo,
            gri_phi,
            gri_t0_k,
            gri_p_pa,
            gri_t_end_s,
            false,
            gri_rtol,
        )
        .ok();
        let r_p = eval_gri_isobaric(
            &m_plus,
            &gri_topo,
            gri_phi,
            gri_t0_k,
            gri_p_pa,
            gri_t_end_s,
            false,
            gri_rtol,
        )
        .ok();
        (
            pos,
            compute_central_fd(
                Some(gri_tau0),
                r_m.as_ref().and_then(|r| r.tau_ign_s),
                r_p.as_ref().and_then(|r| r.tau_ign_s),
                EPS_HALF,
                1e-12,
            ),
            compute_central_fd(
                Some(gri_base.t_peak_k),
                r_m.as_ref().map(|r| r.t_peak_k),
                r_p.as_ref().map(|r| r.t_peak_k),
                EPS_HALF,
                1.0,
            ),
            compute_central_fd(
                Some(gri_base.x_co_end),
                r_m.as_ref().map(|r| r.x_co_end),
                r_p.as_ref().map(|r| r.x_co_end),
                EPS_HALF,
                1e-15,
            ),
            compute_central_fd(
                Some(gri_base.x_no_end),
                r_m.as_ref().map(|r| r.x_no_end),
                r_p.as_ref().map(|r| r.x_no_end),
                EPS_HALF,
                1e-15,
            ),
        )
    });
    let mut gri_max_top10_tau_step_diff = 0.0_f64;
    let mut gri_max_top3_no_step_diff = 0.0_f64;
    for (pos, th, tph, coh, noh) in gri_halves {
        attach_step_halving(&mut gri_sens[pos].tau_ign, th);
        attach_step_halving(&mut gri_sens[pos].t_peak, tph);
        attach_step_halving(&mut gri_sens[pos].x_co_end, coh);
        attach_step_halving(&mut gri_sens[pos].x_no_end, noh);
        if gri_tau_order.iter().take(10).any(|&p| p == pos)
            && gri_sens[pos].tau_ign.status == SensitivityStatus::Ok
            && gri_sens[pos].tau_ign.s_eps.map_or(0.0, f64::abs) >= 1e-2
            && let Some(rd) = gri_sens[pos].tau_ign.step_rel_diff
        {
            gri_max_top10_tau_step_diff = gri_max_top10_tau_step_diff.max(rd);
        }
        if gri_no_order.iter().take(3).any(|&p| p == pos)
            && gri_sens[pos].x_no_end.status == SensitivityStatus::Ok
            && gri_sens[pos].x_no_end.s_eps.map_or(0.0, f64::abs) >= 1e-2
            && let Some(rd) = gri_sens[pos].x_no_end.step_rel_diff
        {
            gri_max_top3_no_step_diff = gri_max_top3_no_step_diff.max(rd);
        }
    }
    if gri_max_top10_tau_step_diff > STEP_INVARIANCE_LIMIT {
        return Err(format!(
            "GRI-3.0 top-10 tau_ign step invariance failed: {gri_max_top10_tau_step_diff:.4} > {STEP_INVARIANCE_LIMIT}"
        ));
    }

    // Confirm extended Zeldovich `N + NO <=> N2 + O` is among top NO-producing sensitivities!
    let mut gri_no_ranked: Vec<&GriChannelSens> = gri_sens.iter().collect();
    gri_no_ranked.sort_by(|a, b| {
        let va = a.x_no_end.s_eps.map_or(-1.0, f64::abs);
        let vb = b.x_no_end.s_eps.map_or(-1.0, f64::abs);
        vb.total_cmp(&va).then_with(|| a.rxn_idx.cmp(&b.rxn_idx))
    });
    let zeldovich_hit = gri_no_ranked
        .iter()
        .enumerate()
        .find(|(_, c)| {
            matches_unordered_net_stoich(
                &gri_mech.reactions()[c.rxn_idx],
                &[("N", 1), ("NO", 1)],
                &[("N2", 1), ("O", 1)],
            )
        })
        .ok_or("extended Zeldovich N+NO<=>N2+O was not surfaced by physics-based screening")?;
    let zeldovich_rank = zeldovich_hit.0 + 1;
    let zeldovich_s_no = zeldovich_hit
        .1
        .x_no_end
        .s_eps
        .ok_or("extended Zeldovich NO sensitivity is not finite")?;
    if zeldovich_rank > 3 || zeldovich_s_no <= 0.1 {
        return Err(format!(
            "expected extended Zeldovich N+NO<=>N2+O in top-3 NO sensitivities with S_NO > 0.1, got rank={zeldovich_rank}, S_NO={zeldovich_s_no:.4}"
        ));
    }
    let gri_zeldovich_id = zeldovich_hit.1.reaction_id.clone();

    let mut gri_tau_ranked: Vec<&GriChannelSens> = gri_sens.iter().collect();
    gri_tau_ranked.sort_by(|a, b| {
        let va = a.tau_ign.s_eps.map_or(-1.0, f64::abs);
        let vb = b.tau_ign.s_eps.map_or(-1.0, f64::abs);
        vb.total_cmp(&va).then_with(|| a.rxn_idx.cmp(&b.rxn_idx))
    });
    let gri_wall_s = t_gri.elapsed().as_secs_f64();
    let total_wall_s = t_total.elapsed().as_secs_f64();

    // -----------------------------------------------------------------------
    // 4. Emit canonical JSON report
    // -----------------------------------------------------------------------
    let rop_list_json = |items: &[RopChannelContribution]| -> String {
        let mut s = String::from("[");
        for (idx, it) in items.iter().enumerate() {
            if idx > 0 {
                s.push_str(", ");
            }
            let _ = write!(
                s,
                "{{\"reaction_id\": {}, \"equation\": {}, \"net_rop_mol_s\": {}, \"gross_creation_mol_s\": {}, \"gross_destruction_mol_s\": {}}}",
                json_escape(&it.reaction_id),
                json_escape(&it.equation),
                json_f64(it.net_rop),
                json_f64(it.gross_creation),
                json_f64(it.gross_destruction),
            );
        }
        s.push(']');
        s
    };

    let mut json = String::from("{\n");
    json.push_str("  \"bead\": \"FW-52.05\",\n");
    json.push_str("  \"schema\": \"fchem.rop_sensitivity_report.v1\",\n");
    json.push_str("  \"epistemic\": {\n");
    json.push_str("    \"label\": \"Estimated\",\n");
    json.push_str("    \"admitted\": false,\n");
    json.push_str("    \"grants\": [],\n");
    json.push_str("    \"writes_to_chemdb\": false,\n");
    json.push_str("    \"sensitivity_kind\": \"local_parametric_sensitivity\",\n");
    json.push_str("    \"is_statistical_uncertainty\": false,\n");
    json.push_str("    \"refusal_if_used_as_ci\": \"FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL\"\n");
    json.push_str("  },\n");
    let _ = writeln!(
        json,
        "  \"attribution\": {},",
        json_escape(CANTERA_ATTRIBUTION)
    );
    let _ = writeln!(
        json,
        "  \"sources\": {{\"ohmech_commit\": \"{}\", \"ohmech_blob\": \"{}\", \"gri30_commit\": \"{}\", \"gri30_blob\": \"{}\"}},",
        H2_COMMIT, H2_BLOB, GRI_COMMIT, GRI_BLOB
    );
    let _ = writeln!(
        json,
        "  \"timing_s\": {{\"n_threads\": {n_threads}, \"h2o2\": {}, \"gri30\": {}, \"total\": {}}},",
        json_f64(h2_wall_s),
        json_f64(gri_wall_s),
        json_f64(total_wall_s),
    );
    let _ = writeln!(
        json,
        "  \"perturbation\": {{\"eps_primary\": {}, \"eps_half\": {}, \"falloff_scaling\": \"uniform_k_inf_and_k_0_invariant_Pr\"}},",
        json_f64(EPS_PRIMARY),
        json_f64(EPS_HALF),
    );

    // H2/O2 section
    json.push_str("  \"h2o2_second_limit\": {\n");
    let _ = writeln!(
        json,
        "    \"operating_point\": {{\"t0_k\": {}, \"p_pa\": {}, \"bath_ratio_n2_per_o2\": {}, \"r_vessel_m\": {}, \"conductance_w_k\": {}, \"t_max_s\": {}}},",
        json_f64(h2_t0_k),
        json_f64(h2_p_pa),
        json_f64(H2_BATH_RATIO),
        json_f64(R_VESSEL_M),
        json_f64(BATH_CONDUCTANCE_W_K),
        json_f64(h2_t_max_s),
    );
    let _ = writeln!(
        json,
        "    \"baseline\": {{\"tau_ign_s\": {}, \"t_peak_k\": {}, \"snapshot_count\": {}, \"channels_evaluated\": {}}},",
        json_f64(h2_tau0),
        json_f64(h2_base.t_peak_k),
        h2_base.snapshots.len(),
        h2_sens.len(),
    );
    let _ = writeln!(
        json,
        "    \"identities\": {{\"max_inst_rop_rel_err\": {}, \"max_int_rop_rel_err\": {}, \"max_fwd_rev_split_rel_err\": {}, \"h_kirchhoff_inst_rel_err\": {}, \"h_kirchhoff_net_rel_err\": {}, \"o_kirchhoff_net_rel_err\": {}, \"top10_tau_max_step_rel_diff\": {}}},",
        json_f64(h2_max_inst_rop_rel),
        json_f64(h2_int_rop.max_rel_integrated_residual),
        json_f64(h2_max_split_rel),
        json_f64(h2_h_flux.max_inst_kirchhoff_rel_err),
        json_f64(h2_h_flux.max_int_kirchhoff_net_rel_err),
        json_f64(h2_o_flux.max_int_kirchhoff_net_rel_err),
        json_f64(h2_max_top10_step_diff),
    );
    let _ = writeln!(
        json,
        "    \"physics_check\": {{\"top_negative_id\": {}, \"top_negative_eq\": {}, \"top_negative_s_tau\": {}, \"top_negative_is_h_o2_branching\": {}, \"top_positive_id\": {}, \"top_positive_eq\": {}, \"top_positive_s_tau\": {}, \"top_positive_is_ho2_termination\": {}, \"sum_ho2_termination_s_tau\": {}}},",
        json_escape(&top_neg_id),
        json_escape(&top_neg_eq),
        json_f64(top_neg_s),
        top_neg_is_branch,
        json_escape(&top_pos_id),
        json_escape(&top_pos_eq),
        json_f64(top_pos_s),
        top_pos_is_term,
        json_f64(sum_ho2_term_s),
    );
    let _ = writeln!(
        json,
        "    \"h_radical_rop_at_tau\": {{\"t_s\": {}, \"temperature_k\": {}, \"top_creation\": {}, \"top_destruction\": {}}},",
        json_f64(h2_ign_snap.t_s),
        json_f64(h2_ign_snap.temperature_k),
        rop_list_json(&h_create),
        rop_list_json(&h_destroy),
    );
    let _ = writeln!(
        json,
        "    \"live_cliff_probe\": {{\"t0_k\": {}, \"p_cliff_pa\": {}, \"perturbed_reaction_id\": {}, \"base_ignited\": {}, \"minus_eps_ignited\": {}, \"plus_eps_ignited\": {}, \"result\": {}}},",
        json_f64(h2_t0_k),
        json_f64(p_cliff),
        json_escape(&h2_topo.reaction_ids[branch_idx]),
        cliff_base_ignited,
        cliff_minus_ignited,
        cliff_plus_ignited,
        scalar_sens_to_json(&live_cliff_sens),
    );
    json.push_str("    \"top15_tau_sensitivities\": [\n");
    let h2_take = h2_sens.len().min(15);
    for (idx, c) in h2_sens.iter().take(h2_take).enumerate() {
        let comma = if idx + 1 == h2_take { "" } else { "," };
        let _ = writeln!(
            json,
            "      {{\"rank\": {}, \"kind\": \"local_parametric_sensitivity\", \"reaction_id\": {}, \"equation\": {}, \"tau_ign\": {}, \"t_peak\": {}}}{comma}",
            idx + 1,
            json_escape(&c.reaction_id),
            json_escape(&c.equation),
            scalar_sens_to_json(&c.tau_ign),
            scalar_sens_to_json(&c.t_peak),
        );
    }
    json.push_str("    ],\n");
    json.push_str("    \"all_29_sensitivities\": [\n");
    for (idx, c) in h2_sens.iter().enumerate() {
        let comma = if idx + 1 == h2_sens.len() { "" } else { "," };
        let _ = writeln!(
            json,
            "      {{\"reaction_id\": {}, \"equation\": {}, \"s_tau_eps\": {}, \"s_tpeak_eps\": {}, \"status\": \"{}\"}}{comma}",
            json_escape(&c.reaction_id),
            json_escape(&c.equation),
            c.tau_ign
                .s_eps
                .map_or_else(|| "null".to_string(), json_f64),
            c.t_peak
                .s_eps
                .map_or_else(|| "null".to_string(), json_f64),
            c.tau_ign.status.as_str(),
        );
    }
    json.push_str("    ]\n  },\n");

    // CH4/air GRI-Mech 3.0 section
    json.push_str("  \"ch4_air_gri30\": {\n");
    json.push_str("    \"irreversible_channels_disclosure\": \"GRI-Mech 3.0 retains 16 originally irreversible channels; universal detailed balance does not hold.\",\n");
    let _ = writeln!(
        json,
        "    \"operating_point\": {{\"phi\": {}, \"t0_k\": {}, \"p_atm\": {}, \"t_end_s\": {}}},",
        json_f64(gri_phi),
        json_f64(gri_t0_k),
        json_f64(gri_p_pa / P_ATM),
        json_f64(gri_t_end_s),
    );
    let _ = writeln!(
        json,
        "    \"baseline\": {{\"tau_ign_s\": {}, \"t_peak_k\": {}, \"x_co_end\": {}, \"x_no_end\": {}, \"co_ppm_end\": {}, \"no_ppm_end\": {}, \"snapshot_count\": {}, \"max_rel_elem_err\": {}, \"rel_enthalpy_err\": {}}},",
        json_f64(gri_tau0),
        json_f64(gri_base.t_peak_k),
        json_f64(gri_base.x_co_end),
        json_f64(gri_base.x_no_end),
        json_f64(gri_base.x_co_end * 1e6),
        json_f64(gri_base.x_no_end * 1e6),
        gri_base.snapshots.len(),
        json_f64(gri_base.max_rel_elem_err),
        json_f64(gri_base.rel_enthalpy_err),
    );
    let _ = writeln!(
        json,
        "    \"screening\": {{\"method\": \"baseline_integrated_abs_heat_plus_normalized_radical_rop\", \"total_channels\": {}, \"top_ign_co_picked\": {}, \"top_no_picked\": {}, \"dedup_evaluated\": {}}},",
        gri_mech.reactions().len(),
        ign_pick.len(),
        no_pick.len(),
        screened_union.len(),
    );
    let _ = writeln!(
        json,
        "    \"identities\": {{\"max_inst_rop_rel_err\": {}, \"max_int_rop_rel_err\": {}, \"c_kirchhoff_inst_rel_err\": {}, \"c_kirchhoff_raw_rel_err\": {}, \"c_kirchhoff_net_rel_err\": {}, \"n_kirchhoff_inst_rel_err\": {}, \"n_kirchhoff_raw_rel_err\": {}, \"n_kirchhoff_net_rel_err\": {}, \"top10_tau_max_step_rel_diff\": {}, \"top3_no_max_step_rel_diff\": {}}},",
        json_f64(gri_max_inst_rop_rel),
        json_f64(gri_int_rop.max_rel_integrated_residual),
        json_f64(c_flux.max_inst_kirchhoff_rel_err),
        json_f64(c_flux.max_int_kirchhoff_raw_rel_err),
        json_f64(c_flux.max_int_kirchhoff_net_rel_err),
        json_f64(n_flux.max_inst_kirchhoff_rel_err),
        json_f64(n_flux.max_int_kirchhoff_raw_rel_err),
        json_f64(n_flux.max_int_kirchhoff_net_rel_err),
        json_f64(gri_max_top10_tau_step_diff),
        json_f64(gri_max_top3_no_step_diff),
    );
    let _ = writeln!(
        json,
        "    \"c_backbone_net_mol\": {{\"CH4_to_CH3\": {}, \"CH3_to_CH2O\": {}, \"CH3_to_CH3O\": {}, \"CH3O_to_CH2O\": {}, \"CH2O_to_HCO\": {}, \"HCO_to_CO\": {}, \"CO_to_CO2\": {}, \"complete_backbone_recovered\": true}},",
        json_f64(f_ch4_ch3),
        json_f64(f_ch3_ch2o),
        json_f64(f_ch3_ch3o),
        json_f64(f_ch3o_ch2o),
        json_f64(f_ch2o_hco),
        json_f64(f_hco_co),
        json_f64(f_co_co2),
    );
    let _ = writeln!(
        json,
        "    \"zeldovich_check\": {{\"reaction_id\": {}, \"equation\": {}, \"rank_in_x_no_end\": {zeldovich_rank}, \"s_x_no_end\": {}}},",
        json_escape(&gri_zeldovich_id),
        json_escape(&zeldovich_hit.1.equation),
        json_f64(zeldovich_s_no),
    );
    let _ = writeln!(
        json,
        "    \"oh_rop_at_tau\": {{\"t_s\": {}, \"top_creation\": {}, \"top_destruction\": {}}},",
        json_f64(gri_ign_snap.t_s),
        rop_list_json(&oh_create),
        rop_list_json(&oh_destroy),
    );
    let _ = writeln!(
        json,
        "    \"no_rop_post_flame\": {{\"t_s\": {}, \"top_creation\": {}, \"top_destruction\": {}}},",
        json_f64(gri_post_snap.t_s),
        rop_list_json(&no_create),
        rop_list_json(&no_destroy),
    );
    let _ = writeln!(
        json,
        "    \"svg_artifacts\": {{\"ch4_c_flux_svg_blake3\": \"{}\", \"ch4_c_flux_svg_bytes\": {}, \"ch4_c_flux_byte_identical\": true, \"ch4_n_flux_svg_blake3\": \"{}\", \"ch4_n_flux_svg_bytes\": {}, \"ch4_n_flux_byte_identical\": true}},",
        ch4_c_svg_b3,
        ch4_c_svg.len(),
        ch4_n_svg_b3,
        ch4_n_svg.len(),
    );
    json.push_str("    \"top15_tau_sensitivities\": [\n");
    let g_take = gri_tau_ranked.len().min(15);
    for (idx, c) in gri_tau_ranked.iter().take(g_take).enumerate() {
        let comma = if idx + 1 == g_take { "" } else { "," };
        let _ = writeln!(
            json,
            "      {{\"rank\": {}, \"kind\": \"local_parametric_sensitivity\", \"reaction_id\": {}, \"equation\": {}, \"tau_ign\": {}, \"t_peak\": {}, \"x_co_end\": {}, \"x_no_end\": {}}}{comma}",
            idx + 1,
            json_escape(&c.reaction_id),
            json_escape(&c.equation),
            scalar_sens_to_json(&c.tau_ign),
            scalar_sens_to_json(&c.t_peak),
            scalar_sens_to_json(&c.x_co_end),
            scalar_sens_to_json(&c.x_no_end),
        );
    }
    json.push_str("    ],\n");
    json.push_str("    \"top15_no_sensitivities\": [\n");
    let gn_take = gri_no_ranked.len().min(15);
    for (idx, c) in gri_no_ranked.iter().take(gn_take).enumerate() {
        let comma = if idx + 1 == gn_take { "" } else { "," };
        let _ = writeln!(
            json,
            "      {{\"rank\": {}, \"kind\": \"local_parametric_sensitivity\", \"reaction_id\": {}, \"equation\": {}, \"x_no_end\": {}, \"x_co_end\": {}, \"tau_ign\": {}}}{comma}",
            idx + 1,
            json_escape(&c.reaction_id),
            json_escape(&c.equation),
            scalar_sens_to_json(&c.x_no_end),
            scalar_sens_to_json(&c.x_co_end),
            scalar_sens_to_json(&c.tau_ign),
        );
    }
    json.push_str("    ],\n");
    let _ = writeln!(json, "    \"c_flux_graph\": {},", c_flux.to_json());
    let _ = writeln!(json, "    \"n_flux_graph\": {}", n_flux.to_json());
    json.push_str("  },\n");

    // Planted negatives & custom mech audit
    let mut hard_json = String::from("[");
    for (i, item) in custom_audit.hardening_refusals.iter().enumerate() {
        if i > 0 {
            hard_json.push_str(", ");
        }
        let _ = write!(hard_json, "{}", json_escape(item));
    }
    hard_json.push(']');
    json.push_str("  \"planted_negatives\": {\n");
    let _ = writeln!(
        json,
        "    \"as_confidence_interval_true\": \"{}\",",
        ci_refusal.code
    );
    let _ = writeln!(
        json,
        "    \"absent_element_cl_ohmech\": \"{}\",",
        cl_refusal_h2.code
    );
    let _ = writeln!(
        json,
        "    \"absent_element_cl_gri30\": \"{}\",",
        cl_refusal_gri.code
    );
    let _ = writeln!(json, "    \"zero_eps\": \"{}\",", bad_eps_refusal.code);
    let _ = writeln!(
        json,
        "    \"synthetic_step_cliff\": \"{}\"",
        syn_cliff.status.as_str()
    );
    json.push_str("  },\n");
    let _ = writeln!(
        json,
        "  \"custom_mech_and_parser_audit\": {{\"rop_max_rel_err\": {}, \"h_kirchhoff_rel_err\": {}, \"hardening_refusals\": {hard_json}, \"mini_json_surrogate_pair_ok\": {}}}",
        json_f64(custom_audit.rop_max_rel_err),
        json_f64(custom_audit.h_kirchhoff_rel_err),
        custom_audit.surrogate_pair_ok,
    );
    json.push_str("}\n");

    Ok(LabArtifacts {
        json,
        ch4_c_svg,
        ch4_n_svg,
        ch4_c_svg_b3,
        ch4_n_svg_b3,
        h2_wall_s,
        gri_wall_s,
        total_wall_s,
        h2_top_neg_id: top_neg_id,
        h2_top_neg_s: top_neg_s,
        h2_top_pos_id: top_pos_id,
        h2_top_pos_s: top_pos_s,
        gri_zeldovich_id,
        gri_zeldovich_s_no: zeldovich_s_no,
    })
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut out_json: Option<String> = None;
    let mut out_c_svg: Option<String> = None;
    let mut out_n_svg: Option<String> = None;
    let mut print_json = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => {
                print_json = true;
                i += 1;
            }
            "--out-json" if i + 1 < args.len() => {
                out_json = Some(args[i + 1].clone());
                i += 2;
            }
            "--out-c-svg" if i + 1 < args.len() => {
                out_c_svg = Some(args[i + 1].clone());
                i += 2;
            }
            "--out-n-svg" if i + 1 < args.len() => {
                out_n_svg = Some(args[i + 1].clone());
                i += 2;
            }
            other => {
                eprintln!("unknown argument '{other}'");
                process::exit(2);
            }
        }
    }
    let art = match run_rop_sensitivity_lab() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("FW-52.05 ROP/sensitivity lab failed: {e}");
            process::exit(1);
        }
    };
    if let Some(p) = out_json {
        fs::write(p, &art.json).expect("write JSON");
    }
    if let Some(p) = out_c_svg {
        fs::write(p, &art.ch4_c_svg).expect("write C SVG");
    }
    if let Some(p) = out_n_svg {
        fs::write(p, &art.ch4_n_svg).expect("write N SVG");
    }
    if print_json {
        println!("{}", art.json);
    } else {
        println!(
            "FW-52.05 ROP & Sensitivity Lab [Estimated, local_parametric_sensitivity] (H2={:.2}s, GRI={:.2}s, total={:.2}s)",
            art.h2_wall_s, art.gri_wall_s, art.total_wall_s
        );
        println!(
            "  H2/O2 2nd limit: top-={} (S={:.3}), top+={} (S={:.3})",
            art.h2_top_neg_id, art.h2_top_neg_s, art.h2_top_pos_id, art.h2_top_pos_s
        );
        println!(
            "  CH4/air Zeldovich: {} (S_NO={:.3}) | C-SVG={} | N-SVG={}",
            art.gri_zeldovich_id, art.gri_zeldovich_s_no, art.ch4_c_svg_b3, art.ch4_n_svg_b3
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fw52_05_rop_flux_and_sensitivity_lab() {
        let art = run_rop_sensitivity_lab().expect("FW-52.05 lab must pass every invariant");
        let parsed = mini_json::parse_json(&art.json).expect("output JSON must be valid RFC 8259");
        assert_eq!(
            parsed.get("bead").and_then(mini_json::JsonValue::as_str),
            Some("FW-52.05")
        );
        assert_eq!(
            parsed
                .get("epistemic")
                .and_then(|e| e.get("sensitivity_kind"))
                .and_then(mini_json::JsonValue::as_str),
            Some("local_parametric_sensitivity")
        );
        assert_eq!(
            parsed
                .get("planted_negatives")
                .and_then(|p| p.get("as_confidence_interval_true"))
                .and_then(mini_json::JsonValue::as_str),
            Some("FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL")
        );
        assert!(art.ch4_c_svg.starts_with("<svg ") && art.ch4_c_svg.trim_end().ends_with("</svg>"));
        assert!(art.ch4_n_svg.starts_with("<svg ") && art.ch4_n_svg.trim_end().ends_with("</svg>"));
        println!("<<<ARTIFACT:rop_sensitivity.json>>>");
        println!("{}", art.json);
        println!("<<<END:rop_sensitivity.json>>>");
        println!("<<<ARTIFACT:ch4_c_flux.svg>>>");
        println!("{}", art.ch4_c_svg);
        println!("<<<END:ch4_c_flux.svg>>>");
        println!("<<<ARTIFACT:ch4_n_flux.svg>>>");
        println!("{}", art.ch4_n_svg);
        println!("<<<END:ch4_n_flux.svg>>>");
    }

    #[test]
    fn fw52_05_planted_negatives_and_falloff_scaling_invariance() {
        let h2_mech = cantera_h2o2(HydrogenCalorics::ContinuousAt300K).expect("ohmech");
        // Find a falloff or third-body channel and confirm scaling by `s = 1.01` scales exact
        // net progress `q_k` by `1.01` to < 1e-13 across pressures!
        let factor = 1.01_f64;
        let scaled_idx = h2_mech
            .reactions()
            .iter()
            .position(|r| matches!(r.pressure_dependence(), PressureDependenceV1::Falloff { .. }))
            .expect("ohmech has a Falloff channel");
        let scaled = scale_reaction_rate(&h2_mech, scaled_idx, factor).expect("scale falloff");
        let mut w0 = KineticWorkspaceV1::new(&h2_mech).expect("w0");
        let mut w1 = KineticWorkspaceV1::new(&scaled).expect("w1");
        let conc = vec![0.1_f64; H2_SPECIES.len()];
        for temp in [760.0_f64, 1500.0_f64] {
            h2_mech
                .evaluate(Temperature::new(temp), &conc, &mut w0, || false)
                .expect("eval 0");
            scaled
                .evaluate(Temperature::new(temp), &conc, &mut w1, || false)
                .expect("eval 1");
            for k in 0..h2_mech.reactions().len() {
                let q0 = w0.reaction_rates()[k];
                let q1 = w1.reaction_rates()[k];
                let expected = if k == scaled_idx { q0 * factor } else { q0 };
                let rel = (q1 - expected).abs() / expected.abs().max(1e-30);
                assert!(
                    rel < 1e-13,
                    "rxn {k} at T={temp}: q1={q1:e} vs expected={expected:e} (rel={rel:e})"
                );
            }
        }
    }
}
