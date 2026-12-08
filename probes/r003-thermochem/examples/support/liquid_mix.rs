//! Nonideal liquid thermodynamics for the off-graph R003 workbench (FW-52.06).
//!
//! The pinned upstream owners evaluate all thermodynamic laws. NRTL/UNIQUAC
//! provide homogeneous properties and an optional binary LOCAL curvature test;
//! that test cannot establish global phase stability or a binodal. The separate
//! symmetric regular-solution owner supplies its complete binary liquid split.
//! Parameters and their temperature domain are caller declarations, not data
//! admission, polymer-network physics, or an electrolyte activity treatment.

use std::fmt::Write as _;

use fs_math::det::{exp, ln};
use fs_qty::Temperature;
use fs_qty::chemistry::SpeciesId;
use fs_thermochem::UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K as R;
use fs_thermochem::solution::nrtl::NrtlModelV1;
use fs_thermochem::solution::uniquac::{UniquacComponentV1, UniquacModelV1};
use fs_thermochem::solution::{
    BinaryCoexistenceOptionsV1, BinaryMixingStabilityV1, BinaryRegularSolutionV1,
    BinarySolutionErrorV1, ExcessGibbsErrorV1, ExcessGibbsEvaluationV1, ExcessGibbsModelV1,
};

pub const MAX_LIQUID_COMPONENTS: usize = 16;
const DOMAIN: &str = "FCHEM-CLM-OUT-OF-REGIME";
const BUDGET: &str = "FCHEM-WK-BUDGET";
const NONFINITE: &str = "FCHEM-NUM-NONFINITE";
const BALANCE: &str = "FCHEM-NUM-BALANCE";
const SOLVER: &str = "FCHEM-NUM-SOLVER-FAILURE";
const AUDIT_TOLERANCE: f64 = 4096.0 * f64::EPSILON;
const PHASE_TOLERANCE: f64 = 1e-10;
const SIMPLEX_TOLERANCE: f64 = 8.0 * f64::EPSILON;
const COEXISTENCE_RELATIVE_TOLERANCE: f64 = 8.0 * f64::EPSILON;
const COEXISTENCE_MAXIMUM_ITERATIONS: usize = 128;
const TEMPERATURE_DIFFERENCE_RELATIVE_STEP: f64 = 1e-4;
const TEMPERATURE_DIFFERENCE_FINE_SCALE: f64 = 0.5;
const TEMPERATURE_DIFFERENCE_DOMAIN_MARGIN_FRACTION: f64 = 0.5;
const TEMPERATURE_DIFFERENCE_MINIMUM_RELATIVE_STEP: f64 = 32.0 * f64::EPSILON;
const FINITE_DIFFERENCE_DIAGNOSTIC_TOLERANCE: f64 = 1e-6;

#[derive(Clone, Debug, PartialEq)]
pub struct LiquidMixError {
    pub code: &'static str,
    pub what: String,
    pub fix: &'static str,
}

impl std::fmt::Display for LiquidMixError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.what)
    }
}

impl std::error::Error for LiquidMixError {}

fn error(code: &'static str, what: impl Into<String>) -> LiquidMixError {
    LiquidMixError {
        code,
        what: what.into(),
        fix: match code {
            BUDGET => "Use a smaller declared work request within the shared run budget.",
            BALANCE | SOLVER | NONFINITE => {
                "Review the model parameters and numerical domain; no unresolved liquid equilibrium is published."
            }
            _ => {
                "Supply distinct components, a normalized nonnegative mole-fraction vector, explicit finite model parameters and their supported temperature interval."
            }
        },
    }
}

fn excess_error(value: ExcessGibbsErrorV1) -> LiquidMixError {
    let code = match value {
        ExcessGibbsErrorV1::Cancelled => BUDGET,
        ExcessGibbsErrorV1::Unrepresentable(_) => NONFINITE,
        ExcessGibbsErrorV1::ConvergenceFailed { .. } => SOLVER,
        _ => DOMAIN,
    };
    error(code, value.to_string())
}

fn regular_error(value: BinarySolutionErrorV1) -> LiquidMixError {
    let code = match value {
        BinarySolutionErrorV1::Cancelled => BUDGET,
        BinarySolutionErrorV1::Unrepresentable(_) => NONFINITE,
        BinarySolutionErrorV1::IterationLimit => SOLVER,
        _ => DOMAIN,
    };
    error(code, value.to_string())
}

fn poll(cancelled: &mut impl FnMut() -> bool) -> Result<(), LiquidMixError> {
    if cancelled() {
        Err(error(BUDGET, "liquid-mixture evaluation cancelled"))
    } else {
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum LiquidModel {
    /// Row-major matrices: tau_ij = a_ij + b_ij/T, G_ij = exp(-alpha_ij tau_ij).
    Nrtl {
        a: Vec<f64>,
        b_k: Vec<f64>,
        alpha: Vec<f64>,
    },
    /// Row-major matrices: tau_ij = exp(a_ij + b_ij/T); coordination z=10.
    Uniquac {
        a: Vec<f64>,
        b_k: Vec<f64>,
        r: Vec<f64>,
        q: Vec<f64>,
        q_prime: Option<Vec<f64>>,
    },
    /// Equal-size binary regular solution, chi(T) = A + B/T.
    Regular {
        chi_constant: f64,
        chi_inverse_k: f64,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct LiquidMixSpec {
    pub species: Vec<String>,
    pub mole_fractions: Vec<f64>,
    pub temperature_k: f64,
    pub temperature_range_k: [f64; 2],
    pub model: LiquidModel,
}

/// One canonical construction path for the pinned asymmetric liquid owners.
/// This enum only dispatches their existing trait; it adds no activity law.
#[derive(Clone, Debug)]
pub enum PreparedExcessModel {
    Nrtl(NrtlModelV1),
    Uniquac(UniquacModelV1),
}

impl PreparedExcessModel {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Nrtl(_) => "nrtl",
            Self::Uniquac(_) => "uniquac",
        }
    }
}

impl ExcessGibbsModelV1 for PreparedExcessModel {
    fn species(&self) -> &[SpeciesId] {
        match self {
            Self::Nrtl(model) => model.species(),
            Self::Uniquac(model) => model.species(),
        }
    }
    fn temperature_domain(&self) -> [Temperature; 2] {
        match self {
            Self::Nrtl(model) => ExcessGibbsModelV1::temperature_domain(model),
            Self::Uniquac(model) => ExcessGibbsModelV1::temperature_domain(model),
        }
    }
    fn evaluate(
        &self,
        temperature: Temperature,
        mole_fractions: &[f64],
    ) -> Result<ExcessGibbsEvaluationV1, ExcessGibbsErrorV1> {
        match self {
            Self::Nrtl(model) => model.evaluate(temperature, mole_fractions),
            Self::Uniquac(model) => model.evaluate(temperature, mole_fractions),
        }
    }
}

/// Sort components and both parameter axes before constructing the owner.
/// Vapor-pressure sources paired with this model must use this canonical axis.
pub fn prepare_excess_model(spec: &LiquidMixSpec) -> Result<PreparedExcessModel, LiquidMixError> {
    let canonical = spec.canonicalized()?;
    let ids = canonical
        .species
        .iter()
        .map(|s| SpeciesId::new(s).expect("validated identity"))
        .collect::<Vec<_>>();
    let [minimum, maximum] = canonical.temperature_range_k.map(Temperature::new);
    match &canonical.model {
        LiquidModel::Nrtl { a, b_k, alpha } => {
            NrtlModelV1::new(ids, a.clone(), b_k.clone(), alpha.clone(), minimum, maximum)
                .map(PreparedExcessModel::Nrtl)
                .map_err(excess_error)
        }
        LiquidModel::Uniquac {
            a,
            b_k,
            r,
            q,
            q_prime,
        } => {
            let components = ids
                .into_iter()
                .enumerate()
                .map(|(i, id)| {
                    UniquacComponentV1::modified(
                        id,
                        r[i],
                        q[i],
                        q_prime.as_ref().map_or(q[i], |v| v[i]),
                    )
                })
                .collect::<Result<Vec<_>, _>>()
                .map_err(excess_error)?;
            UniquacModelV1::new(components, a.clone(), b_k.clone(), minimum, maximum)
                .map(PreparedExcessModel::Uniquac)
                .map_err(excess_error)
        }
        LiquidModel::Regular { .. } => Err(error(
            DOMAIN,
            "the asymmetric excess-Gibbs adapter supports NRTL and UNIQUAC; use the existing regular-solution owner for a regular model",
        )),
    }
}

/// Prepared binary potential in canonical component order, reused by liquid
/// coexistence and vapor/liquid calculations. Ideal mixing is common arithmetic;
/// excess Gibbs energy and all activity derivatives come from the pinned owner.
#[derive(Clone, Debug)]
pub struct BinaryLiquid {
    pub spec: LiquidMixSpec,
    model: PreparedExcessModel,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BinaryLiquidPoint {
    pub x: f64,
    pub ln_gamma: [f64; 2],
    pub g_mix_over_rt: f64,
    pub chemical_potentials_over_rt: [Option<f64>; 2],
    pub dg_dx_over_rt: Option<f64>,
    pub d2g_dx2_over_rt: Option<f64>,
    pub thermodynamic_factor: f64,
}

impl BinaryLiquid {
    pub fn new(spec: &LiquidMixSpec) -> Result<Self, LiquidMixError> {
        let canonical = spec.canonicalized()?;
        if canonical.species.len() != 2 {
            return Err(error(
                DOMAIN,
                "binary phase analysis requires exactly two liquid components",
            ));
        }
        let model = prepare_excess_model(&canonical)?;
        Ok(Self {
            spec: canonical,
            model,
        })
    }

    pub fn at(&self, x: f64) -> Result<BinaryLiquidPoint, LiquidMixError> {
        if !x.is_finite() || !(0.0..=1.0).contains(&x) {
            return Err(error(DOMAIN, "binary composition must lie in [0,1]"));
        }
        let x = zero(x);
        let y = 1.0 - x;
        let e = self
            .model
            .evaluate(Temperature::new(self.spec.temperature_k), &[x, y])
            .map_err(excess_error)?;
        let gamma = [
            e.ln_activity_coefficients()[0],
            e.ln_activity_coefficients()[1],
        ];
        let g_mix_over_rt = ideal_reduced_gibbs(&[x, y]) + e.reduced_excess_gibbs();
        let chemical_potentials_over_rt = [
            (x > 0.0).then(|| ln(x) + gamma[0]),
            (y > 0.0).then(|| ln(y) + gamma[1]),
        ];
        let jacobian = e.d_ln_gamma_dx();
        let interaction = x * y * (jacobian[0] - jacobian[1] - jacobian[2] + jacobian[3]);
        let thermodynamic_factor = 1.0 + interaction;
        let dg_dx_over_rt = chemical_potentials_over_rt[0]
            .zip(chemical_potentials_over_rt[1])
            .map(|(a, b)| a - b);
        let d2g_dx2_over_rt = if x > 0.0 && y > 0.0 {
            Some(thermodynamic_factor / x / y)
        } else {
            None
        };
        if !g_mix_over_rt.is_finite()
            || !thermodynamic_factor.is_finite()
            || gamma.iter().any(|v| !v.is_finite())
            || chemical_potentials_over_rt
                .iter()
                .chain([&dg_dx_over_rt, &d2g_dx2_over_rt])
                .any(|v| v.is_some_and(|n| !n.is_finite()))
        {
            return Err(error(
                NONFINITE,
                "binary liquid potential or derivative cannot be represented",
            ));
        }
        let euler = x * gamma[0] + y * gamma[1] - e.reduced_excess_gibbs();
        audit(
            euler
                / (x * gamma[0])
                    .abs()
                    .max((y * gamma[1]).abs())
                    .max(e.reduced_excess_gibbs().abs())
                    .max(1.0),
            "binary Euler homogeneity",
        )?;
        for (j, residual) in e.gibbs_duhem_column_residuals().iter().enumerate() {
            let scale = (x * jacobian[j])
                .abs()
                .max((y * jacobian[2 + j]).abs())
                .max(1.0);
            audit(residual / scale, "binary Gibbs-Duhem columns")?;
        }
        Ok(BinaryLiquidPoint {
            x,
            ln_gamma: gamma,
            g_mix_over_rt,
            chemical_potentials_over_rt,
            dg_dx_over_rt,
            d2g_dx2_over_rt,
            thermodynamic_factor,
        })
    }
}

fn finite_slice(values: &[f64], count: usize) -> bool {
    values.len() == count && values.iter().all(|x| x.is_finite())
}

impl LiquidMixSpec {
    /// Sort species and consistently permute composition, vectors and BOTH
    /// matrix axes. Reject invalid simplex inputs; do not normalize bad feeds.
    pub fn canonicalized(&self) -> Result<Self, LiquidMixError> {
        let n = self.species.len();
        let [minimum, maximum] = self.temperature_range_k;
        if !(1..=MAX_LIQUID_COMPONENTS).contains(&n)
            || self.species.iter().any(|s| {
                s.is_empty() || s.len() > 128 || s.trim() != s || s.chars().any(char::is_control)
            })
            || !finite_slice(&self.mole_fractions, n)
            || self.mole_fractions.iter().any(|x| !(0.0..=1.0).contains(x))
            || (sum(self.mole_fractions.iter().copied()) - 1.0).abs() > SIMPLEX_TOLERANCE
            || ![minimum, maximum, self.temperature_k]
                .iter()
                .all(|x| x.is_finite() && *x > 0.0)
            || maximum < minimum
            || self.temperature_k < minimum
            || self.temperature_k > maximum
        {
            return Err(error(
                DOMAIN,
                "invalid liquid components, simplex or temperature domain",
            ));
        }
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|a, b| self.species[*a].cmp(&self.species[*b]));
        if order
            .windows(2)
            .any(|w| self.species[w[0]] == self.species[w[1]])
        {
            return Err(error(DOMAIN, "duplicate liquid component identity"));
        }
        for name in &self.species {
            SpeciesId::new(name).map_err(|e| error(DOMAIN, e.to_string()))?;
        }
        let vector = |v: &[f64]| order.iter().map(|i| zero(v[*i])).collect::<Vec<_>>();
        let matrix = |v: &[f64]| {
            order
                .iter()
                .flat_map(|i| order.iter().map(move |j| zero(v[i * n + j])))
                .collect::<Vec<_>>()
        };
        let model = match &self.model {
            LiquidModel::Nrtl { a, b_k, alpha } => {
                if ![a, b_k, alpha].iter().all(|m| finite_slice(m, n * n)) {
                    return Err(error(DOMAIN, "NRTL matrices must be finite n by n arrays"));
                }
                LiquidModel::Nrtl {
                    a: matrix(a),
                    b_k: matrix(b_k),
                    alpha: matrix(alpha),
                }
            }
            LiquidModel::Uniquac {
                a,
                b_k,
                r,
                q,
                q_prime,
            } => {
                if ![a, b_k].iter().all(|m| finite_slice(m, n * n))
                    || ![r, q].iter().all(|v| finite_slice(v, n))
                    || q_prime.as_ref().is_some_and(|v| !finite_slice(v, n))
                {
                    return Err(error(
                        DOMAIN,
                        "UNIQUAC arrays must match the declared component count",
                    ));
                }
                LiquidModel::Uniquac {
                    a: matrix(a),
                    b_k: matrix(b_k),
                    r: vector(r),
                    q: vector(q),
                    q_prime: q_prime.as_ref().map(|v| vector(v)),
                }
            }
            LiquidModel::Regular {
                chi_constant,
                chi_inverse_k,
            } => {
                if n != 2 || !chi_constant.is_finite() || !chi_inverse_k.is_finite() {
                    return Err(error(
                        DOMAIN,
                        "regular solution requires two species and finite chi parameters",
                    ));
                }
                LiquidModel::Regular {
                    chi_constant: zero(*chi_constant),
                    chi_inverse_k: zero(*chi_inverse_k),
                }
            }
        };
        Ok(Self {
            species: order.iter().map(|i| self.species[*i].clone()).collect(),
            mole_fractions: vector(&self.mole_fractions),
            temperature_k: self.temperature_k,
            temperature_range_k: self.temperature_range_k,
            model,
        })
    }

    /// Numerical-input identity. The CLI separately includes the caller's
    /// parameter-source declaration; this serialization makes no provenance grant.
    pub fn canonical_json(&self) -> Result<String, LiquidMixError> {
        let c = self.canonicalized()?;
        let model = match &c.model {
            LiquidModel::Nrtl { a, b_k, alpha } => object(&[
                ("kind", quote("nrtl")),
                ("a", numbers(a)),
                ("b_k", numbers(b_k)),
                ("alpha", numbers(alpha)),
            ]),
            LiquidModel::Uniquac {
                a,
                b_k,
                r,
                q,
                q_prime,
            } => object(&[
                ("kind", quote("uniquac")),
                ("a", numbers(a)),
                ("b_k", numbers(b_k)),
                ("r", numbers(r)),
                ("q", numbers(q)),
                (
                    "q_prime",
                    q_prime.as_ref().map_or("null".into(), |v| numbers(v)),
                ),
            ]),
            LiquidModel::Regular {
                chi_constant,
                chi_inverse_k,
            } => object(&[
                ("kind", quote("regular")),
                ("chi_constant", chi_constant.to_string()),
                ("chi_inverse_k", chi_inverse_k.to_string()),
            ]),
        };
        Ok(object(&[
            ("species", array(&c.species, |v| quote(v))),
            ("mole_fractions", numbers(&c.mole_fractions)),
            ("temperature_k", c.temperature_k.to_string()),
            ("temperature_range_k", numbers(&c.temperature_range_k)),
            ("model", model),
            ("solver_controls", controls_json()),
        ]))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HomogeneousProperties {
    pub reduced_excess_gibbs: f64,
    pub excess_gibbs_j_mol: f64,
    pub excess_enthalpy_j_mol: f64,
    pub excess_entropy_j_mol_k: f64,
    pub mixing_gibbs_j_mol: f64,
    pub mixing_entropy_j_mol_k: f64,
    pub ln_gamma: Vec<f64>,
    pub gamma: Vec<f64>,
    pub d_ln_gamma_dt: Option<Vec<f64>>,
    pub d_ln_gamma_dx: Option<Vec<f64>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FiniteDifferenceAudit {
    pub status: &'static str,
    pub step_k: Option<f64>,
    pub coarse_enthalpy_j_mol: Option<f64>,
    pub fine_enthalpy_j_mol: Option<f64>,
    pub normalized_error: Option<f64>,
    pub normalized_step_change: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ThermodynamicAudits {
    pub euler_quantity: &'static str,
    pub euler_residual_over_rt: f64,
    pub euler_normalized_residual: f64,
    /// Analytic composition Jacobian column audit, absent for the regular owner.
    pub gibbs_duhem_column_residuals: Option<Vec<f64>>,
    pub gibbs_duhem_max_normalized_residual: Option<f64>,
    pub gibbs_helmholtz_residual_over_rt: Option<f64>,
    pub gibbs_helmholtz_normalized_residual: Option<f64>,
    pub finite_difference_gibbs_helmholtz: FiniteDifferenceAudit,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BinaryLocalStability {
    pub classification: &'static str,
    /// x_A x_B d²(g_mix/RT)/dx_A², at this homogeneous composition only.
    pub thermodynamic_factor: f64,
    pub curvature_over_rt: Option<f64>,
    pub sign_resolution: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LiquidPhase {
    pub fraction_of_total_moles: f64,
    pub mole_fractions: [f64; 2],
}

#[derive(Clone, Debug, PartialEq)]
pub struct RegularCoexistence {
    pub lower_mole_fractions: [f64; 2],
    pub upper_mole_fractions: [f64; 2],
    pub spinodal_mole_fraction_a: [f64; 2],
    pub iterations: usize,
    pub log_odds_bracket: [f64; 2],
}

#[derive(Clone, Debug, PartialEq)]
pub struct RegularEquilibrium {
    pub chi: f64,
    pub feed_stability: &'static str,
    pub phases: Vec<LiquidPhase>,
    pub coexistence: Option<RegularCoexistence>,
    pub material_balance_residual: f64,
    pub chemical_potential_residual_over_rt: Option<f64>,
    pub common_tangent_residual_over_rt: Option<f64>,
    pub mixing_gibbs_j_mol: f64,
    pub mixing_enthalpy_j_mol: f64,
    pub mixing_entropy_j_mol_k: f64,
    pub gibbs_change_j_mol: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LiquidMixReport {
    pub model: &'static str,
    pub species: Vec<String>,
    pub mole_fractions: Vec<f64>,
    pub temperature_k: f64,
    pub temperature_range_k: [f64; 2],
    pub properties: HomogeneousProperties,
    pub audits: ThermodynamicAudits,
    pub binary_local_stability: Option<BinaryLocalStability>,
    pub equilibrium: Option<RegularEquilibrium>,
}

/// Evaluate one bounded liquid query. Cancellation is polled between the
/// bounded <=16-component evaluations and within the upstream coexistence solve.
pub fn evaluate(
    spec: &LiquidMixSpec,
    mut cancelled: impl FnMut() -> bool,
) -> Result<LiquidMixReport, LiquidMixError> {
    poll(&mut cancelled)?;
    let canonical = spec.canonicalized()?;
    let ids: Vec<SpeciesId> = canonical
        .species
        .iter()
        .map(|s| SpeciesId::new(s).expect("validated identity"))
        .collect();
    let [minimum, maximum] = canonical.temperature_range_k.map(Temperature::new);
    let result = match &canonical.model {
        LiquidModel::Nrtl { .. } | LiquidModel::Uniquac { .. } => {
            let model = prepare_excess_model(&canonical)?;
            evaluate_excess(&canonical, model.name(), &model, &mut cancelled)
        }
        LiquidModel::Regular {
            chi_constant,
            chi_inverse_k,
        } => {
            let pair = [ids[0].clone(), ids[1].clone()];
            let model =
                BinaryRegularSolutionV1::new(pair, *chi_constant, *chi_inverse_k, minimum, maximum)
                    .map_err(regular_error)?;
            evaluate_regular(&canonical, &model, &mut cancelled)
        }
    }?;
    poll(&mut cancelled)?;
    Ok(result)
}

fn evaluate_excess(
    spec: &LiquidMixSpec,
    name: &'static str,
    model: &impl ExcessGibbsModelV1,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<LiquidMixReport, LiquidMixError> {
    poll(cancelled)?;
    let e = model
        .evaluate(Temperature::new(spec.temperature_k), &spec.mole_fractions)
        .map_err(excess_error)?;
    poll(cancelled)?;
    let x = e.mole_fractions();
    let rt = R * spec.temperature_k;
    let ideal = ideal_reduced_gibbs(x);
    let properties = HomogeneousProperties {
        reduced_excess_gibbs: e.reduced_excess_gibbs(),
        excess_gibbs_j_mol: e.excess_gibbs_j_per_mol(),
        excess_enthalpy_j_mol: e.excess_enthalpy_j_per_mol(),
        excess_entropy_j_mol_k: e.excess_entropy_j_per_mol_k(),
        mixing_gibbs_j_mol: (ideal + e.reduced_excess_gibbs()) * rt,
        mixing_entropy_j_mol_k: e.excess_entropy_j_per_mol_k() - R * ideal,
        ln_gamma: e.ln_activity_coefficients().to_vec(),
        gamma: e.activity_coefficients().to_vec(),
        d_ln_gamma_dt: Some(e.d_ln_gamma_dt().to_vec()),
        d_ln_gamma_dx: Some(e.d_ln_gamma_dx().to_vec()),
    };
    validate_properties(&properties)?;
    let euler_terms: Vec<f64> = x
        .iter()
        .zip(e.ln_activity_coefficients())
        .map(|(x, l)| x * l)
        .collect();
    let euler = sum(euler_terms.iter().copied()) - e.reduced_excess_gibbs();
    let euler_normalized = euler
        / sum(euler_terms.iter().map(|v| v.abs()))
            .max(e.reduced_excess_gibbs().abs())
            .max(1.0);
    let columns = e.gibbs_duhem_column_residuals();
    let n = x.len();
    let mut gd_max: f64 = 0.0;
    for (j, residual) in columns.iter().enumerate() {
        let scale = sum((0..n).map(|i| (x[i] * e.d_ln_gamma_dx()[i * n + j]).abs())).max(1.0);
        if !residual.is_finite() || !scale.is_finite() {
            return Err(error(NONFINITE, "Gibbs-Duhem audit cannot be represented"));
        }
        gd_max = gd_max.max(residual.abs() / scale);
    }
    let enthalpy_over_rt = e.excess_enthalpy_j_per_mol() / rt;
    let thermal = spec.temperature_k * sum(x.iter().zip(e.d_ln_gamma_dt()).map(|(x, d)| x * d));
    let gh = enthalpy_over_rt + thermal;
    let gh_normalized = gh / enthalpy_over_rt.abs().max(thermal.abs()).max(1.0);
    audit(euler_normalized, "Euler homogeneity")?;
    audit(gd_max, "Gibbs-Duhem analytic columns")?;
    audit(gh_normalized, "analytic Gibbs-Helmholtz")?;
    let fd = temperature_audit(spec, e.excess_enthalpy_j_per_mol(), |temperature| {
        poll(cancelled)?;
        model
            .evaluate(Temperature::new(temperature), x)
            .map(|p| p.reduced_excess_gibbs())
            .map_err(excess_error)
    })?;
    let binary = binary_curvature(&e)?;
    Ok(LiquidMixReport {
        model: name,
        species: spec.species.clone(),
        mole_fractions: x.to_vec(),
        temperature_k: spec.temperature_k,
        temperature_range_k: spec.temperature_range_k,
        properties,
        audits: ThermodynamicAudits {
            euler_quantity: "excess_gibbs",
            euler_residual_over_rt: euler,
            euler_normalized_residual: euler_normalized,
            gibbs_duhem_column_residuals: Some(columns),
            gibbs_duhem_max_normalized_residual: Some(gd_max),
            gibbs_helmholtz_residual_over_rt: Some(gh),
            gibbs_helmholtz_normalized_residual: Some(gh_normalized),
            finite_difference_gibbs_helmholtz: fd,
        },
        binary_local_stability: binary,
        equilibrium: None,
    })
}

fn binary_curvature(
    e: &ExcessGibbsEvaluationV1,
) -> Result<Option<BinaryLocalStability>, LiquidMixError> {
    let x = e.mole_fractions();
    if x.len() != 2 {
        return Ok(None);
    }
    let j = e.d_ln_gamma_dx();
    let interaction = x[0] * x[1] * (j[0] - j[1] - j[2] + j[3]);
    let factor = 1.0 + interaction;
    if !factor.is_finite() {
        return Err(error(
            NONFINITE,
            "binary liquid composition curvature overflowed",
        ));
    }
    let resolution = AUDIT_TOLERANCE * interaction.abs().max(1.0);
    let curvature = factor / x[0] / x[1];
    Ok(Some(BinaryLocalStability {
        classification: if x.contains(&0.0) {
            "pure_endpoint"
        } else if factor < -resolution {
            "locally_unstable_spinodal"
        } else if factor > resolution {
            "locally_convex_global_stability_unresolved"
        } else {
            "marginal_curvature_unresolved"
        },
        thermodynamic_factor: factor,
        curvature_over_rt: curvature.is_finite().then_some(curvature),
        sign_resolution: resolution,
    }))
}

fn evaluate_regular(
    spec: &LiquidMixSpec,
    model: &BinaryRegularSolutionV1,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<LiquidMixReport, LiquidMixError> {
    let temperature = Temperature::new(spec.temperature_k);
    let options = BinaryCoexistenceOptionsV1 {
        relative_tolerance: COEXISTENCE_RELATIVE_TOLERANCE,
        maximum_iterations: COEXISTENCE_MAXIMUM_ITERATIONS,
    };
    let fractions = [spec.mole_fractions[0], spec.mole_fractions[1]];
    let result = model
        .equilibrate_composition(temperature, fractions, options, &mut *cancelled)
        .map_err(regular_error)?;
    poll(cancelled)?;
    let feed = result.feed();
    let x = feed.mole_fractions();
    let rt = R * spec.temperature_k;
    let ln_gamma = feed.log_activity_coefficients();
    let reduced_excess = sum(x.into_iter().zip(ln_gamma).map(|(x, l)| x * l));
    let properties = HomogeneousProperties {
        reduced_excess_gibbs: reduced_excess,
        excess_gibbs_j_mol: reduced_excess * rt,
        excess_enthalpy_j_mol: feed.mixing_enthalpy_j_per_mol(),
        excess_entropy_j_mol_k: feed.mixing_entropy_j_per_mol_k() + R * ideal_reduced_gibbs(&x),
        mixing_gibbs_j_mol: feed.mixing_gibbs_j_per_mol(),
        mixing_entropy_j_mol_k: feed.mixing_entropy_j_per_mol_k(),
        ln_gamma: ln_gamma.to_vec(),
        gamma: ln_gamma.into_iter().map(exp).collect(),
        d_ln_gamma_dt: None,
        d_ln_gamma_dx: None,
    };
    validate_properties(&properties)?;
    let chemical = feed.reduced_chemical_potentials();
    let chemical_sum = sum(x
        .into_iter()
        .zip(chemical)
        .map(|(x, mu)| x * mu.unwrap_or(0.0)));
    let reduced_mixing = feed.mixing_gibbs_j_per_mol() / rt;
    let euler = chemical_sum - reduced_mixing;
    let euler_normalized = euler / chemical_sum.abs().max(reduced_mixing.abs()).max(1.0);
    audit(euler_normalized, "regular-solution Euler homogeneity")?;
    let fd = temperature_audit(spec, feed.mixing_enthalpy_j_per_mol(), |temperature| {
        poll(cancelled)?;
        model
            .evaluate_composition(Temperature::new(temperature), x)
            .map(|p| p.mixing_gibbs_j_per_mol() / (R * temperature))
            .map_err(regular_error)
    })?;
    let phase_amount = sum(result.phases().iter().map(|p| p.fraction_of_total_moles()));
    let mut material_residual = (phase_amount - 1.0).abs();
    for i in 0..2 {
        let recovered = sum(result
            .phases()
            .iter()
            .map(|p| p.fraction_of_total_moles() * p.mole_fractions()[i]));
        material_residual = material_residual.max((recovered - x[i]).abs());
    }
    audit(
        material_residual,
        "regular-solution lever-rule material balance",
    )?;
    let coexistence = if let Some(c) = result.coexistence() {
        Some(*c)
    } else {
        model
            .coexistence(temperature, options, &mut *cancelled)
            .map_err(regular_error)?
    };
    poll(cancelled)?;
    let (mu_residual, tangent_residual) = if result.phases().len() == 2 {
        let a = result.phases()[0].state();
        let b = result.phases()[1].state();
        let ma = a.reduced_chemical_potentials();
        let mb = b.reduced_chemical_potentials();
        let mut residual: f64 = 0.0;
        for i in 0..2 {
            let (Some(u), Some(v)) = (ma[i], mb[i]) else {
                return Err(error(
                    SOLVER,
                    "liquid split contains a divergent chemical potential",
                ));
            };
            residual = residual.max((u - v).abs());
        }
        let slope = ma[0].unwrap() - ma[1].unwrap();
        let tangent = (b.mixing_gibbs_j_per_mol() - a.mixing_gibbs_j_per_mol()) / rt
            - slope * (b.mole_fraction_a() - a.mole_fraction_a());
        if !residual.is_finite()
            || residual > PHASE_TOLERANCE
            || !tangent.is_finite()
            || tangent.abs() > PHASE_TOLERANCE
        {
            return Err(error(
                BALANCE,
                "regular-solution coexistence does not close chemical potentials and common tangent",
            ));
        }
        (Some(residual), Some(tangent))
    } else {
        (None, None)
    };
    let equilibrium_g = result.mixing_gibbs_j_per_mol();
    let delta_g = equilibrium_g - feed.mixing_gibbs_j_per_mol();
    let gibbs_scale = equilibrium_g
        .abs()
        .max(feed.mixing_gibbs_j_per_mol().abs())
        .max(1.0);
    if !delta_g.is_finite() || delta_g > AUDIT_TOLERANCE * gibbs_scale {
        return Err(error(
            BALANCE,
            "liquid split raises the declared mixing Gibbs energy",
        ));
    }
    let factor = feed.thermodynamic_factor();
    let curvature = factor / x[0] / x[1];
    let equilibrium = RegularEquilibrium {
        chi: feed.chi(),
        feed_stability: match result.feed_stability() {
            BinaryMixingStabilityV1::Stable => "stable",
            BinaryMixingStabilityV1::Binodal => "binodal",
            BinaryMixingStabilityV1::Metastable => "metastable",
            BinaryMixingStabilityV1::SpinodalBoundary => "spinodal_boundary",
            BinaryMixingStabilityV1::Spinodal => "spinodal",
            BinaryMixingStabilityV1::Critical => "critical",
        },
        phases: result
            .phases()
            .iter()
            .map(|p| LiquidPhase {
                fraction_of_total_moles: p.fraction_of_total_moles(),
                mole_fractions: p.mole_fractions(),
            })
            .collect(),
        coexistence: coexistence.map(|c| RegularCoexistence {
            lower_mole_fractions: c.lower_a().mole_fractions(),
            upper_mole_fractions: c.upper_a().mole_fractions(),
            spinodal_mole_fraction_a: c.spinodal_mole_fractions(),
            iterations: c.iterations(),
            log_odds_bracket: c.log_odds_bracket(),
        }),
        material_balance_residual: material_residual,
        chemical_potential_residual_over_rt: mu_residual,
        common_tangent_residual_over_rt: tangent_residual,
        mixing_gibbs_j_mol: equilibrium_g,
        mixing_enthalpy_j_mol: result.mixing_enthalpy_j_per_mol(),
        mixing_entropy_j_mol_k: result.mixing_entropy_j_per_mol_k(),
        gibbs_change_j_mol: delta_g,
    };
    Ok(LiquidMixReport {
        model: "regular",
        species: spec.species.clone(),
        mole_fractions: x.to_vec(),
        temperature_k: spec.temperature_k,
        temperature_range_k: spec.temperature_range_k,
        properties,
        audits: ThermodynamicAudits {
            euler_quantity: "mixing_gibbs",
            euler_residual_over_rt: euler,
            euler_normalized_residual: euler_normalized,
            gibbs_duhem_column_residuals: None,
            gibbs_duhem_max_normalized_residual: None,
            gibbs_helmholtz_residual_over_rt: None,
            gibbs_helmholtz_normalized_residual: None,
            finite_difference_gibbs_helmholtz: fd,
        },
        binary_local_stability: Some(BinaryLocalStability {
            classification: if x.contains(&0.0) {
                "pure_endpoint"
            } else if factor < 0.0 {
                "locally_unstable_spinodal"
            } else if factor > 0.0 {
                "locally_convex"
            } else {
                "zero_curvature"
            },
            thermodynamic_factor: factor,
            curvature_over_rt: curvature.is_finite().then_some(curvature),
            sign_resolution: 0.0,
        }),
        equilibrium: Some(equilibrium),
    })
}

fn temperature_audit(
    spec: &LiquidMixSpec,
    enthalpy: f64,
    mut reduced_gibbs: impl FnMut(f64) -> Result<f64, LiquidMixError>,
) -> Result<FiniteDifferenceAudit, LiquidMixError> {
    let t = spec.temperature_k;
    let margin = (t - spec.temperature_range_k[0]).min(spec.temperature_range_k[1] - t);
    let step = (t * TEMPERATURE_DIFFERENCE_RELATIVE_STEP)
        .min(margin * TEMPERATURE_DIFFERENCE_DOMAIN_MARGIN_FRACTION);
    let unavailable = || FiniteDifferenceAudit {
        status: "unavailable_at_temperature_domain_boundary_or_unresolved_step",
        step_k: None,
        coarse_enthalpy_j_mol: None,
        fine_enthalpy_j_mol: None,
        normalized_error: None,
        normalized_step_change: None,
    };
    if step <= TEMPERATURE_DIFFERENCE_MINIMUM_RELATIVE_STEP * t || !step.is_finite() {
        return Ok(unavailable());
    }
    let mut estimates = [0.0; 2];
    for (index, h) in [step, step * TEMPERATURE_DIFFERENCE_FINE_SCALE]
        .into_iter()
        .enumerate()
    {
        let high = reduced_gibbs(t + h)?;
        let low = reduced_gibbs(t - h)?;
        // Work in H/(RT) to avoid forming T² before checking representability.
        estimates[index] = -((high - low) / (2.0 * h)) * t;
    }
    let rt = R * t;
    let target = enthalpy / rt;
    let scale = estimates[0]
        .abs()
        .max(estimates[1].abs())
        .max(target.abs())
        .max(1.0);
    let residual = (estimates[1] / scale - target / scale).abs();
    let change = (estimates[0] / scale - estimates[1] / scale).abs();
    if !estimates
        .iter()
        .all(|v| v.is_finite() && (v * rt).is_finite())
        || !residual.is_finite()
        || !change.is_finite()
    {
        return Ok(FiniteDifferenceAudit {
            status: "finite_difference_unrepresentable",
            ..unavailable()
        });
    }
    Ok(FiniteDifferenceAudit {
        status: if residual <= FINITE_DIFFERENCE_DIAGNOSTIC_TOLERANCE
            && change <= FINITE_DIFFERENCE_DIAGNOSTIC_TOLERANCE
        {
            "consistent"
        } else {
            "finite_difference_unresolved"
        },
        step_k: Some(step),
        coarse_enthalpy_j_mol: Some(estimates[0] * rt),
        fine_enthalpy_j_mol: Some(estimates[1] * rt),
        normalized_error: Some(residual),
        normalized_step_change: Some(change),
    })
}

fn validate_properties(p: &HomogeneousProperties) -> Result<(), LiquidMixError> {
    let scalars = [
        p.reduced_excess_gibbs,
        p.excess_gibbs_j_mol,
        p.excess_enthalpy_j_mol,
        p.excess_entropy_j_mol_k,
        p.mixing_gibbs_j_mol,
        p.mixing_entropy_j_mol_k,
    ];
    if !scalars
        .iter()
        .chain(&p.ln_gamma)
        .chain(&p.gamma)
        .all(|v| v.is_finite())
        || p.gamma.iter().any(|v| *v <= 0.0)
        || p.d_ln_gamma_dt
            .as_ref()
            .is_some_and(|v| v.iter().any(|x| !x.is_finite()))
        || p.d_ln_gamma_dx
            .as_ref()
            .is_some_and(|v| v.iter().any(|x| !x.is_finite()))
    {
        return Err(error(
            NONFINITE,
            "liquid properties are nonfinite or activity coefficients underflowed",
        ));
    }
    Ok(())
}

fn audit(normalized_residual: f64, name: &str) -> Result<(), LiquidMixError> {
    if !normalized_residual.is_finite() || normalized_residual.abs() > AUDIT_TOLERANCE {
        Err(error(
            BALANCE,
            format!("{name} residual {normalized_residual:e} exceeds {AUDIT_TOLERANCE:e}"),
        ))
    } else {
        Ok(())
    }
}

fn ideal_reduced_gibbs(x: &[f64]) -> f64 {
    sum(x.iter().filter(|v| **v > 0.0).map(|v| v * ln(*v)))
}

fn sum(values: impl IntoIterator<Item = f64>) -> f64 {
    let (mut total, mut correction) = (0.0_f64, 0.0);
    for value in values {
        let next = total + value;
        correction += if total.abs() >= value.abs() {
            (total - next) + value
        } else {
            (value - next) + total
        };
        total = next;
    }
    total + correction
}

fn zero(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value }
}
fn quote(value: &str) -> String {
    let mut output = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            c if c.is_control() => {
                let _ = write!(output, "\\u{:04x}", c as u32);
            }
            c => output.push(c),
        }
    }
    output.push('"');
    output
}
fn array<T>(values: &[T], f: impl Fn(&T) -> String) -> String {
    format!("[{}]", values.iter().map(f).collect::<Vec<_>>().join(","))
}
fn numbers(values: &[f64]) -> String {
    array(values, |v| zero(*v).to_string())
}
fn optional(value: Option<f64>) -> String {
    value.map_or("null".into(), |v| zero(v).to_string())
}
fn object(fields: &[(&str, String)]) -> String {
    format!(
        "{{{}}}",
        fields
            .iter()
            .map(|(k, v)| format!("{}:{v}", quote(k)))
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn controls_json() -> String {
    object(&[
        ("maximum_components", MAX_LIQUID_COMPONENTS.to_string()),
        ("input_simplex_tolerance", SIMPLEX_TOLERANCE.to_string()),
        ("analytic_normalized_tolerance", AUDIT_TOLERANCE.to_string()),
        (
            "binary_curvature_sign_resolution_multiplier",
            AUDIT_TOLERANCE.to_string(),
        ),
        (
            "phase_chemical_equilibrium_tolerance_over_rt",
            PHASE_TOLERANCE.to_string(),
        ),
        (
            "regular_coexistence_relative_tolerance",
            COEXISTENCE_RELATIVE_TOLERANCE.to_string(),
        ),
        (
            "regular_coexistence_maximum_iterations",
            COEXISTENCE_MAXIMUM_ITERATIONS.to_string(),
        ),
        (
            "finite_difference_relative_step",
            TEMPERATURE_DIFFERENCE_RELATIVE_STEP.to_string(),
        ),
        (
            "finite_difference_fine_scale",
            TEMPERATURE_DIFFERENCE_FINE_SCALE.to_string(),
        ),
        (
            "finite_difference_domain_margin_fraction",
            TEMPERATURE_DIFFERENCE_DOMAIN_MARGIN_FRACTION.to_string(),
        ),
        (
            "finite_difference_minimum_relative_step",
            TEMPERATURE_DIFFERENCE_MINIMUM_RELATIVE_STEP.to_string(),
        ),
        (
            "finite_difference_diagnostic_tolerance",
            FINITE_DIFFERENCE_DIAGNOSTIC_TOLERANCE.to_string(),
        ),
        (
            "finite_difference_step_policy",
            quote(
                "h=min(T*relative_step,min(T-Tmin,Tmax-T)*domain_margin_fraction); compare centered h and h*fine_scale; no extrapolation outside the declared domain",
            ),
        ),
    ])
}

impl LiquidMixReport {
    pub fn to_json(&self) -> String {
        let p = &self.properties;
        let a = &self.audits;
        let fd = &a.finite_difference_gibbs_helmholtz;
        let properties = object(&[
            ("reduced_excess_gibbs", p.reduced_excess_gibbs.to_string()),
            ("excess_gibbs_j_mol", p.excess_gibbs_j_mol.to_string()),
            ("excess_enthalpy_j_mol", p.excess_enthalpy_j_mol.to_string()),
            (
                "excess_entropy_j_mol_k",
                p.excess_entropy_j_mol_k.to_string(),
            ),
            ("mixing_gibbs_j_mol", p.mixing_gibbs_j_mol.to_string()),
            (
                "mixing_entropy_j_mol_k",
                p.mixing_entropy_j_mol_k.to_string(),
            ),
            ("ln_gamma", numbers(&p.ln_gamma)),
            ("gamma", numbers(&p.gamma)),
            (
                "d_ln_gamma_dt_per_k",
                p.d_ln_gamma_dt
                    .as_ref()
                    .map_or("null".into(), |v| numbers(v)),
            ),
            (
                "d_ln_gamma_dx_row_major",
                p.d_ln_gamma_dx
                    .as_ref()
                    .map_or("null".into(), |v| numbers(v)),
            ),
        ]);
        let audits = object(&[
            ("euler_quantity", quote(a.euler_quantity)),
            (
                "euler_residual_over_rt",
                a.euler_residual_over_rt.to_string(),
            ),
            (
                "euler_normalized_residual",
                a.euler_normalized_residual.to_string(),
            ),
            (
                "gibbs_duhem_column_residuals",
                a.gibbs_duhem_column_residuals
                    .as_ref()
                    .map_or("null".into(), |v| numbers(v)),
            ),
            (
                "gibbs_duhem_max_normalized_residual",
                optional(a.gibbs_duhem_max_normalized_residual),
            ),
            (
                "gibbs_helmholtz_residual_over_rt",
                optional(a.gibbs_helmholtz_residual_over_rt),
            ),
            (
                "gibbs_helmholtz_normalized_residual",
                optional(a.gibbs_helmholtz_normalized_residual),
            ),
            ("analytic_normalized_tolerance", AUDIT_TOLERANCE.to_string()),
            (
                "finite_difference_gibbs_helmholtz",
                object(&[
                    ("status", quote(fd.status)),
                    ("coarse_step_k", optional(fd.step_k)),
                    (
                        "fine_step_k",
                        optional(fd.step_k.map(|v| v * TEMPERATURE_DIFFERENCE_FINE_SCALE)),
                    ),
                    ("coarse_enthalpy_j_mol", optional(fd.coarse_enthalpy_j_mol)),
                    ("fine_enthalpy_j_mol", optional(fd.fine_enthalpy_j_mol)),
                    ("normalized_error", optional(fd.normalized_error)),
                    (
                        "normalized_step_change",
                        optional(fd.normalized_step_change),
                    ),
                    (
                        "diagnostic_tolerance",
                        FINITE_DIFFERENCE_DIAGNOSTIC_TOLERANCE.to_string(),
                    ),
                    (
                        "semantics",
                        quote(
                            "Independent central temperature differences at two steps; numerical diagnostic, not statistical uncertainty or an interval certificate. Boundary-domain unavailability is explicit.",
                        ),
                    ),
                ]),
            ),
        ]);
        let stability = self
            .binary_local_stability
            .as_ref()
            .map_or("null".into(), |s| {
                object(&[
                    ("classification", quote(s.classification)),
                    ("thermodynamic_factor", s.thermodynamic_factor.to_string()),
                    ("curvature_over_rt", optional(s.curvature_over_rt)),
                    ("sign_resolution", s.sign_resolution.to_string()),
                    ("global_stability_inferred", "false".into()),
                    (
                        "negative_factor_semantics",
                        quote("Local demixing instability; never a negative Fick diffusivity."),
                    ),
                ])
            });
        let equilibrium = self.equilibrium.as_ref().map_or("null".into(), |e| {
            object(&[
                ("model", quote("symmetric_binary_regular_solution")),
                ("chi", e.chi.to_string()),
                ("feed_stability", quote(e.feed_stability)),
                (
                    "phase_fraction_basis",
                    quote("fraction of total moles; not mass or volume"),
                ),
                (
                    "phases",
                    array(&e.phases, |p| {
                        object(&[
                            (
                                "fraction_of_total_moles",
                                p.fraction_of_total_moles.to_string(),
                            ),
                            ("mole_fractions", numbers(&p.mole_fractions)),
                        ])
                    }),
                ),
                (
                    "coexistence",
                    e.coexistence.as_ref().map_or("null".into(), |c| {
                        object(&[
                            ("lower_mole_fractions", numbers(&c.lower_mole_fractions)),
                            ("upper_mole_fractions", numbers(&c.upper_mole_fractions)),
                            (
                                "spinodal_mole_fraction_first_species",
                                numbers(&c.spinodal_mole_fraction_a),
                            ),
                            ("iterations", c.iterations.to_string()),
                            ("log_odds_bracket", numbers(&c.log_odds_bracket)),
                        ])
                    }),
                ),
                (
                    "material_balance_residual",
                    e.material_balance_residual.to_string(),
                ),
                (
                    "chemical_potential_residual_over_rt",
                    optional(e.chemical_potential_residual_over_rt),
                ),
                (
                    "common_tangent_residual_over_rt",
                    optional(e.common_tangent_residual_over_rt),
                ),
                (
                    "chemical_equilibrium_tolerance_over_rt",
                    PHASE_TOLERANCE.to_string(),
                ),
                ("mixing_gibbs_j_mol", e.mixing_gibbs_j_mol.to_string()),
                ("mixing_enthalpy_j_mol", e.mixing_enthalpy_j_mol.to_string()),
                (
                    "mixing_entropy_j_mol_k",
                    e.mixing_entropy_j_mol_k.to_string(),
                ),
                ("gibbs_change_j_mol", e.gibbs_change_j_mol.to_string()),
            ])
        });
        object(&[
            ("schema", quote("fchem.liquid-mixture.v1")),
            ("model", quote(self.model)),
            ("species", array(&self.species, |s| quote(s))),
            ("mole_fractions", numbers(&self.mole_fractions)),
            ("temperature_k", self.temperature_k.to_string()),
            ("temperature_range_k", numbers(&self.temperature_range_k)),
            ("solver_controls", controls_json()),
            (
                "composition_policy",
                quote(
                    "Input must already lie on the simplex within roundoff; output carries upstream roundoff normalization in canonical species order.",
                ),
            ),
            ("homogeneous_feed_properties", properties),
            ("thermodynamic_audits", audits),
            ("binary_local_stability", stability),
            ("regular_solution_equilibrium", equilibrium),
            (
                "caveats",
                array(
                    &[
                        "Caller-declared liquid parameters and temperature validity; no empirical validation or parameter-source admission is inferred.",
                        "NRTL/UNIQUAC calculations report homogeneous properties and binary local curvature only; no global LLE, binodal, azeotrope or vapor phase is inferred.",
                        "Regular-solution equilibrium is a separate symmetric equal-size binary model, not a surrogate NRTL/UNIQUAC solve.",
                        "No electrolyte ion-activity treatment, polymer chain-length entropy, network elasticity or swelling prediction.",
                    ],
                    |v| quote(v),
                ),
            ),
        ])
    }
}
