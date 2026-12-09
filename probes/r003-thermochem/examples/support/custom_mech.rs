#![allow(dead_code)]
//! Reusable fail-closed JSON loader for user-supplied elementary ideal-gas mechanisms (`FW-52.04`).
//!
//! Enforces:
//! - Explicit `rate_units` (`"cm-mol-s-cal"` or `"m-mol-s-J"`) — missing/unknown refused with
//!   `FCHEM-CLM-UNIT-SENSITIVITY`.
//! - Exact thermochemical calorie `1 cal_th = 4.184 J` and exact reaction-order CGS -> SI
//!   conversion `A_SI = A_cgs * (1e-6)^(order - 1)` (adding `+1` to `order` for generic
//!   third-body `[M]` and falloff low-pressure `k_0` laws).
//! - Exact elemental and charge conservation checked against `IdealGasEquilibriumV1`'s
//!   `ElementalMatrix` and `ChargeVector` (`FCHEM-ID-COMPOSITION-UNCLOSED`).
//! - Hard channel cap `<= MAX_KINETIC_REACTIONS_V1` (`512`, `FCHEM-RUNG-CAPACITY-EXCEEDED`).
//! - Explicit tracking of irreversible reaction count (no silent reverse rate fabrication).

use crate::mini_json::{JsonValue, parse_json};

use fs_qty::Temperature;
use fs_qty::chemistry::{ReactionId, SpeciesId};
use fs_thermochem::equilibrium::composition::IdealGasEquilibriumV1;
use fs_thermochem::kinetics::{
    ArrheniusRateV1, ElementaryReactionV1, FalloffBroadeningV1, IdealGasKineticsV1,
    MAX_KINETIC_REACTIONS_V1, PressureDependenceV1, ReactionProgressRateQuantityV1,
    ThirdBodyEfficienciesV1, TroeFalloffV1,
};
use fs_thermochem::{MolarEnergyQuantityV1, UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K as R};

/// Exact thermochemical calorie in joules (`1 cal_th = 4.184 J`).
pub const CAL_TH_TO_J: f64 = 4.184;
/// Standard reference temperature used when converting `A * T^b * exp(-Ea / (R T))`
/// into `ArrheniusRateV1`'s overflow/underflow-safe reference-rate form.
pub const DEFAULT_REFERENCE_TEMP_K: f64 = 1000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RateUnitConvention {
    /// `A` in `(cm^3 / mol)^(order - 1) / s`, `Ea` in `cal_th / mol`.
    CmMolSCal,
    /// Coherent SI: `A` in `(m^3 / mol)^(order - 1) / s`, `Ea` in `J / mol`.
    MMolSJ,
}

impl RateUnitConvention {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CmMolSCal => "cm-mol-s-cal",
            Self::MMolSJ => "m-mol-s-J",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomMechError {
    pub code: &'static str,
    pub message: String,
    pub remediation: &'static str,
}

impl CustomMechError {
    fn new(code: &'static str, message: impl Into<String>, remediation: &'static str) -> Self {
        Self {
            code,
            message: message.into(),
            remediation,
        }
    }
}

#[derive(Clone, Debug)]
pub struct LoadedCustomMechanism {
    pub mechanism: IdealGasKineticsV1,
    pub source_units: RateUnitConvention,
    pub reaction_count: usize,
    pub irreversible_count: usize,
    pub irreversible_ids: Vec<String>,
}

/// Convert modified-Arrhenius `(A, b, Ea)` into coherent SI `(A_SI, b, Ea_J_mol)` using
/// exact `1 cal_th = 4.184 J` and `A_SI = A_cgs * (1e-6)^(total_order - 1)`.
pub fn convert_arrhenius_to_si(
    a: f64,
    b: f64,
    ea: f64,
    total_order: u32,
    units: RateUnitConvention,
) -> Result<(f64, f64, f64), CustomMechError> {
    if !a.is_finite() || a < 0.0 || !b.is_finite() || !ea.is_finite() || total_order == 0 {
        return Err(CustomMechError::new(
            "FCHEM-CLM-INVALID-AMOUNT",
            format!("invalid Arrhenius parameters a={a}, b={b}, ea={ea}, order={total_order}"),
            "Supply finite nonnegative A, finite b and Ea, and total_order >= 1.",
        ));
    }
    match units {
        RateUnitConvention::MMolSJ => Ok((a, b, ea)),
        RateUnitConvention::CmMolSCal => {
            let exp_i32 = i32::try_from(total_order).map_err(|_| {
                CustomMechError::new(
                    "FCHEM-CLM-INVALID-AMOUNT",
                    "reaction order overflow",
                    "Keep elementary reaction order <= 32.",
                )
            })? - 1;
            let scale = 1e-6_f64.powi(exp_i32);
            let a_si = a * scale;
            let ea_si = ea * CAL_TH_TO_J;
            if !a_si.is_finite() || !ea_si.is_finite() || (a > 0.0 && a_si == 0.0) {
                return Err(CustomMechError::new(
                    "FCHEM-CLM-INVALID-AMOUNT",
                    "overflow or underflow during CGS->SI Arrhenius conversion",
                    "Verify pre-exponential A, reaction order, and activation energy Ea magnitudes.",
                ));
            }
            Ok((a_si, b, ea_si))
        }
    }
}

pub fn build_arrhenius_rate_v1(
    a: f64,
    b: f64,
    ea: f64,
    total_order: u32,
    units: RateUnitConvention,
    t_ref_k: f64,
) -> Result<ArrheniusRateV1, CustomMechError> {
    let (a_si, b_si, ea_si) = convert_arrhenius_to_si(a, b, ea, total_order, units)?;
    let q_ref = if a_si == 0.0 {
        0.0
    } else {
        let log_q = a_si.ln() + b_si * t_ref_k.ln() - ea_si / (R * t_ref_k);
        let q = log_q.exp();
        if !q.is_finite() || q <= 0.0 {
            return Err(CustomMechError::new(
                "FCHEM-CLM-INVALID-AMOUNT",
                format!("reference rate underflowed/overflowed at T_ref={t_ref_k} K (log_q={log_q})"),
                "Supply valid physical Arrhenius parameters or adjust reference temperature.",
            ));
        }
        q
    };
    ArrheniusRateV1::new(
        Temperature::new(t_ref_k),
        ReactionProgressRateQuantityV1::new(q_ref),
        b_si,
        MolarEnergyQuantityV1::new(ea_si),
    )
    .map_err(|e| {
        CustomMechError::new(
            "FCHEM-CLM-INVALID-AMOUNT",
            format!("ArrheniusRateV1 rejected: {e}"),
            "Ensure T_ref > 0, rate >= 0, and finite exponent/activation energy.",
        )
    })
}

fn parse_side(
    val: &JsonValue,
    known_species: &[SpeciesId],
    label: &str,
    rxn_id: &str,
) -> Result<Vec<(SpeciesId, u32)>, CustomMechError> {
    let entries = val.as_obj().ok_or_else(|| {
        CustomMechError::new(
            "FCHEM-CLM-INVALID-AMOUNT",
            format!("reaction '{rxn_id}' {label} must be a JSON object mapping species -> integer order"),
            "Use e.g. {\"H\": 1, \"O2\": 1}.",
        )
    })?;
    if entries.is_empty() {
        return Err(CustomMechError::new(
            "FCHEM-CLM-INVALID-AMOUNT",
            format!("reaction '{rxn_id}' has empty {label}"),
            "Every elementary side requires at least one species.",
        ));
    }
    let mut side = Vec::with_capacity(entries.len());
    for (sp_name, count_val) in entries {
        let sp = SpeciesId::new(sp_name).map_err(|_| {
            CustomMechError::new(
                "FCHEM-ID-UNKNOWN-SPECIES",
                format!("reaction '{rxn_id}' invalid species identifier '{sp_name}'"),
                "Use valid canonical species names.",
            )
        })?;
        if known_species.binary_search(&sp).is_err() {
            return Err(CustomMechError::new(
                "FCHEM-ID-UNKNOWN-SPECIES",
                format!("reaction '{rxn_id}' references unknown species '{sp_name}'"),
                "All reaction species must exist in the bound NASA-9 thermodynamic bank.",
            ));
        }
        let nu_f = count_val.as_f64().ok_or_else(|| {
            CustomMechError::new(
                "FCHEM-CLM-INVALID-AMOUNT",
                format!("reaction '{rxn_id}' stoichiometry for '{sp_name}' must be a positive integer"),
                "Provide positive integer u32 stoichiometric orders.",
            )
        })?;
        if !nu_f.is_finite() || nu_f <= 0.0 || nu_f.fract() != 0.0 || nu_f > 32.0 {
            return Err(CustomMechError::new(
                "FCHEM-CLM-INVALID-AMOUNT",
                format!("reaction '{rxn_id}' non-integer or out-of-range order {nu_f} for '{sp_name}'"),
                "ElementaryReactionV1 admits integer orders in 1..=32.",
            ));
        }
        side.push((sp, nu_f as u32));
    }
    Ok(side)
}

fn check_exact_stoichiometry(
    bank: &IdealGasEquilibriumV1,
    rxn_id: &str,
    reactants: &[(SpeciesId, u32)],
    products: &[(SpeciesId, u32)],
) -> Result<(), CustomMechError> {
    let mat = bank.elemental_matrix();
    let charges = bank.charge_vector();
    let species = mat.species();
    for row in 0..mat.row_count() {
        let mut lhs: i128 = 0;
        let mut rhs: i128 = 0;
        for (sp, nu) in reactants {
            let col = species.binary_search(sp).expect("validated species");
            lhs += mat.get(row, col).unwrap_or(0) * i128::from(*nu);
        }
        for (sp, nu) in products {
            let col = species.binary_search(sp).expect("validated species");
            rhs += mat.get(row, col).unwrap_or(0) * i128::from(*nu);
        }
        if lhs != rhs {
            let elem = mat.elements()[row].as_str();
            return Err(CustomMechError::new(
                "FCHEM-ID-COMPOSITION-UNCLOSED",
                format!("reaction '{rxn_id}' fails exact balance for element '{elem}': lhs={lhs}, rhs={rhs}"),
                "Balance every element exactly on reactant and product sides before submission.",
            ));
        }
    }
    let mut q_lhs: i128 = 0;
    let mut q_rhs: i128 = 0;
    for (sp, nu) in reactants {
        let col = species.binary_search(sp).expect("validated species");
        q_lhs += charges.get(col).unwrap_or(0) * i128::from(*nu);
    }
    for (sp, nu) in products {
        let col = species.binary_search(sp).expect("validated species");
        q_rhs += charges.get(col).unwrap_or(0) * i128::from(*nu);
    }
    if q_lhs != q_rhs {
        return Err(CustomMechError::new(
            "FCHEM-ID-COMPOSITION-UNCLOSED",
            format!("reaction '{rxn_id}' fails exact charge balance: lhs={q_lhs}, rhs={q_rhs}"),
            "Balance net electric charge exactly across reactants and products.",
        ));
    }
    Ok(())
}

fn parse_arrhenius_obj(obj: &JsonValue, ctx: &str) -> Result<(f64, f64, f64), CustomMechError> {
    let a = obj.get("a").and_then(JsonValue::as_f64).ok_or_else(|| {
        CustomMechError::new(
            "FCHEM-CLM-INVALID-AMOUNT",
            format!("{ctx}: missing numeric 'a'"),
            "Provide arrhenius object {\"a\": ..., \"b\": ..., \"ea\": ...}.",
        )
    })?;
    let b = obj.get("b").and_then(JsonValue::as_f64).ok_or_else(|| {
        CustomMechError::new(
            "FCHEM-CLM-INVALID-AMOUNT",
            format!("{ctx}: missing numeric 'b'"),
            "Provide arrhenius object {\"a\": ..., \"b\": ..., \"ea\": ...}.",
        )
    })?;
    let ea = obj.get("ea").and_then(JsonValue::as_f64).ok_or_else(|| {
        CustomMechError::new(
            "FCHEM-CLM-INVALID-AMOUNT",
            format!("{ctx}: missing numeric 'ea'"),
            "Provide arrhenius object {\"a\": ..., \"b\": ..., \"ea\": ...}.",
        )
    })?;
    Ok((a, b, ea))
}

fn parse_efficiencies(
    obj: &JsonValue,
    known_species: &[SpeciesId],
    rxn_id: &str,
) -> Result<ThirdBodyEfficienciesV1, CustomMechError> {
    let default_eff = match obj.get("default") {
        None => 1.0,
        Some(v) => v.as_f64().ok_or_else(|| {
            CustomMechError::new(
                "FCHEM-CLM-INVALID-AMOUNT",
                format!("reaction '{rxn_id}' third-body 'default' efficiency must be numeric"),
                "Supply a finite nonnegative float for 'default' collider efficiency.",
            )
        })?,
    };
    let mut overrides = Vec::new();
    if let Some(ov_val) = obj.get("efficiencies") {
        let entries = ov_val.as_obj().ok_or_else(|| {
            CustomMechError::new(
                "FCHEM-CLM-INVALID-AMOUNT",
                format!("reaction '{rxn_id}' efficiencies must be an object"),
                "Map species names to nonnegative efficiency floats.",
            )
        })?;
        for (sp_name, eff_val) in entries {
            let sp = SpeciesId::new(sp_name).map_err(|_| {
                CustomMechError::new(
                    "FCHEM-ID-UNKNOWN-SPECIES",
                    format!("reaction '{rxn_id}' invalid collider '{sp_name}'"),
                    "Use canonical species names.",
                )
            })?;
            if known_species.binary_search(&sp).is_err() {
                return Err(CustomMechError::new(
                    "FCHEM-ID-UNKNOWN-SPECIES",
                    format!("reaction '{rxn_id}' unknown collider '{sp_name}'"),
                    "All collider overrides must exist in the thermodynamic bank.",
                ));
            }
            let eff = eff_val.as_f64().ok_or_else(|| {
                CustomMechError::new(
                    "FCHEM-CLM-INVALID-AMOUNT",
                    format!("reaction '{rxn_id}' non-numeric efficiency for '{sp_name}'"),
                    "Supply finite nonnegative efficiency values.",
                )
            })?;
            overrides.push((sp, eff));
        }
    }
    ThirdBodyEfficienciesV1::new(default_eff, overrides).map_err(|e| {
        CustomMechError::new(
            "FCHEM-CLM-INVALID-AMOUNT",
            format!("reaction '{rxn_id}' invalid third-body efficiencies: {e}"),
            "Use finite nonnegative efficiencies with no duplicate species.",
        )
    })
}

/// Parse and validate a custom elementary mechanism JSON string against `bank`.
pub fn load_custom_mechanism_json(
    json_str: &str,
    bank: &IdealGasEquilibriumV1,
) -> Result<LoadedCustomMechanism, CustomMechError> {
    let root = parse_json(json_str).map_err(|e| {
        CustomMechError::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("invalid JSON syntax: {e}"),
            "Supply valid RFC 8259 JSON with no duplicate keys or trailing bytes.",
        )
    })?;
    let mech_id = root
        .get("mechanism_id")
        .and_then(JsonValue::as_str)
        .ok_or_else(|| {
            CustomMechError::new(
                "FCHEM-IO-SCHEMA-INVALID",
                "missing required string field 'mechanism_id'",
                "Provide an alphanumeric mechanism_id (1..=128 chars).",
            )
        })?;
    let mech_version = match root.get("mechanism_version") {
        None => 1.0,
        Some(v) => v.as_f64().ok_or_else(|| {
            CustomMechError::new(
                "FCHEM-IO-SCHEMA-INVALID",
                "optional field 'mechanism_version' must be a positive integer number",
                "Provide positive integer mechanism_version in 1..=u32::MAX.",
            )
        })?,
    };
    if !mech_version.is_finite()
        || mech_version < 1.0
        || mech_version > f64::from(u32::MAX)
        || mech_version.fract() != 0.0
    {
        return Err(CustomMechError::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("invalid mechanism_version {mech_version}"),
            "Provide positive integer mechanism_version in 1..=u32::MAX.",
        ));
    }

    // Mandatory explicit rate unit convention (never guess CGS vs SI!).
    let units_raw = root
        .get("rate_units")
        .and_then(JsonValue::as_str)
        .ok_or_else(|| {
            CustomMechError::new(
                "FCHEM-CLM-UNIT-SENSITIVITY",
                "missing mandatory 'rate_units' field; refusing to guess CGS vs SI Arrhenius units",
                "Explicitly declare \"rate_units\": \"cm-mol-s-cal\" or \"m-mol-s-J\".",
            )
        })?;
    let units = match units_raw {
        "cm-mol-s-cal" => RateUnitConvention::CmMolSCal,
        "m-mol-s-J" => RateUnitConvention::MMolSJ,
        other => {
            return Err(CustomMechError::new(
                "FCHEM-CLM-UNIT-SENSITIVITY",
                format!("unsupported rate_units '{other}'"),
                "Supported conventions are \"cm-mol-s-cal\" (1 cal_th = 4.184 J) and \"m-mol-s-J\".",
            ));
        }
    };

    let rel_mass_tol = match root.get("relative_mass_tolerance") {
        None => 1e-12,
        Some(v) => v.as_f64().ok_or_else(|| {
            CustomMechError::new(
                "FCHEM-IO-SCHEMA-INVALID",
                "optional field 'relative_mass_tolerance' must be a positive number",
                "Supply a finite positive relative_mass_tolerance (e.g. 1e-12).",
            )
        })?,
    };
    let rxn_arr = root
        .get("reactions")
        .and_then(JsonValue::as_arr)
        .ok_or_else(|| {
            CustomMechError::new(
                "FCHEM-IO-SCHEMA-INVALID",
                "missing required array field 'reactions'",
                "Provide 1..=512 elementary reaction entries.",
            )
        })?;
    if rxn_arr.is_empty() {
        return Err(CustomMechError::new(
            "FCHEM-IO-SCHEMA-INVALID",
            "mechanism must contain at least 1 reaction",
            "Supply between 1 and 512 elementary reactions.",
        ));
    }
    if rxn_arr.len() > MAX_KINETIC_REACTIONS_V1 {
        return Err(CustomMechError::new(
            "FCHEM-RUNG-CAPACITY-EXCEEDED",
            format!(
                "mechanism declares {} reactions, exceeding fs-thermochem hard limit {}",
                rxn_arr.len(),
                MAX_KINETIC_REACTIONS_V1
            ),
            "Reduce or skeletonize the mechanism to <= 512 elementary channels.",
        ));
    }

    let known = bank.elemental_matrix().species();
    let mut reactions = Vec::with_capacity(rxn_arr.len());
    let mut irrev_ids = Vec::new();
    for (idx, item) in rxn_arr.iter().enumerate() {
        let id_str = item.get("id").and_then(JsonValue::as_str).ok_or_else(|| {
            CustomMechError::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!("reactions[{idx}] missing string 'id'"),
                "Assign a unique identifier to every reaction.",
            )
        })?;
        let rxn_id = ReactionId::new(id_str).map_err(|e| {
            CustomMechError::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!("reactions[{idx}] invalid id '{id_str}': {e}"),
                "Use valid canonical reaction identifiers.",
            )
        })?;
        let reactants = parse_side(
            item.get("reactants").ok_or_else(|| {
                CustomMechError::new(
                    "FCHEM-IO-SCHEMA-INVALID",
                    format!("reaction '{id_str}' missing 'reactants'"),
                    "Provide reactants object.",
                )
            })?,
            known,
            "reactants",
            id_str,
        )?;
        let products = parse_side(
            item.get("products").ok_or_else(|| {
                CustomMechError::new(
                    "FCHEM-IO-SCHEMA-INVALID",
                    format!("reaction '{id_str}' missing 'products'"),
                    "Provide products object.",
                )
            })?,
            known,
            "products",
            id_str,
        )?;
        check_exact_stoichiometry(bank, id_str, &reactants, &products)?;

        let base_order: u32 = reactants.iter().try_fold(0u32, |acc, &(_, nu)| {
            acc.checked_add(nu).ok_or_else(|| {
                CustomMechError::new(
                    "FCHEM-CLM-INVALID-AMOUNT",
                    format!("reaction '{id_str}' total reactant order overflow"),
                    "Keep elementary reaction order <= 32.",
                )
            })
        })?;
        let arr_val = item.get("arrhenius").ok_or_else(|| {
            CustomMechError::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!("reaction '{id_str}' missing 'arrhenius'"),
                "Provide arrhenius {\"a\", \"b\", \"ea\"}.",
            )
        })?;
        let (a, b, ea) = parse_arrhenius_obj(arr_val, id_str)?;
        let reversible = match item.get("reversible") {
            None => true,
            Some(v) => v.as_bool().ok_or_else(|| {
                CustomMechError::new(
                    "FCHEM-IO-SCHEMA-INVALID",
                    format!("reaction '{id_str}' field 'reversible' must be a JSON boolean"),
                    "Use literal true or false (not a string).",
                )
            })?,
        };

        let (forward_order, pressure_dep) = match item.get("pressure_dependence") {
            None => (base_order, PressureDependenceV1::Independent),
            Some(pd) => {
                let kind = pd.get("kind").and_then(JsonValue::as_str).ok_or_else(|| {
                    CustomMechError::new(
                        "FCHEM-IO-SCHEMA-INVALID",
                        format!("reaction '{id_str}' pressure_dependence missing 'kind'"),
                        "Use \"independent\", \"third_body\", \"lindemann\", or \"troe\".",
                    )
                })?;
                match kind {
                    "independent" => (base_order, PressureDependenceV1::Independent),
                    "third_body" => {
                        let eff = parse_efficiencies(pd, known, id_str)?;
                        (base_order + 1, PressureDependenceV1::ThirdBody(eff))
                    }
                    "lindemann" | "troe" => {
                        let eff = parse_efficiencies(pd, known, id_str)?;
                        let low_obj = pd.get("low_pressure_arrhenius").ok_or_else(|| {
                            CustomMechError::new(
                                "FCHEM-IO-SCHEMA-INVALID",
                                format!("reaction '{id_str}' falloff missing 'low_pressure_arrhenius'"),
                                "Provide low_pressure_arrhenius {\"a\", \"b\", \"ea\"}.",
                            )
                        })?;
                        let (a0, b0, ea0) = parse_arrhenius_obj(low_obj, id_str)?;
                        let low_rate = build_arrhenius_rate_v1(
                            a0,
                            b0,
                            ea0,
                            base_order + 1,
                            units,
                            DEFAULT_REFERENCE_TEMP_K,
                        )?;
                        let broadening = if kind == "lindemann" {
                            FalloffBroadeningV1::Lindemann
                        } else {
                            let alpha = pd.get("alpha").and_then(JsonValue::as_f64).ok_or_else(|| {
                                CustomMechError::new("FCHEM-IO-SCHEMA-INVALID", format!("reaction '{id_str}' troe missing alpha"), "Supply alpha, t3_k, t1_k, optional t2_k.")
                            })?;
                            let t3 = pd.get("t3_k").and_then(JsonValue::as_f64).ok_or_else(|| {
                                CustomMechError::new("FCHEM-IO-SCHEMA-INVALID", format!("reaction '{id_str}' troe missing t3_k"), "Supply t3_k > 0.")
                            })?;
                            let t1 = pd.get("t1_k").and_then(JsonValue::as_f64).ok_or_else(|| {
                                CustomMechError::new("FCHEM-IO-SCHEMA-INVALID", format!("reaction '{id_str}' troe missing t1_k"), "Supply t1_k > 0.")
                            })?;
                            let t2 = match pd.get("t2_k") {
                                None | Some(JsonValue::Null) => None,
                                Some(v) => Some(Temperature::new(v.as_f64().ok_or_else(|| {
                                    CustomMechError::new(
                                        "FCHEM-IO-SCHEMA-INVALID",
                                        format!("reaction '{id_str}' troe 't2_k' must be numeric or null"),
                                        "Supply numeric t2_k > 0 or omit/set null.",
                                    )
                                })?)),
                            };
                            let troe = TroeFalloffV1::new(
                                alpha,
                                Temperature::new(t3),
                                Temperature::new(t1),
                                t2,
                            )
                            .map_err(|e| {
                                CustomMechError::new(
                                    "FCHEM-CLM-INVALID-AMOUNT",
                                    format!("reaction '{id_str}' invalid Troe parameters: {e}"),
                                    "Require alpha in [0, 1] and strictly positive temperatures.",
                                )
                            })?;
                            FalloffBroadeningV1::Troe(troe)
                        };
                        (
                            base_order,
                            PressureDependenceV1::Falloff {
                                low_pressure_rate: low_rate,
                                colliders: eff,
                                broadening,
                            },
                        )
                    }
                    other => {
                        return Err(CustomMechError::new(
                            "FCHEM-IO-SCHEMA-INVALID",
                            format!("reaction '{id_str}' unsupported pressure_dependence kind '{other}'"),
                            "Use \"independent\", \"third_body\", \"lindemann\", or \"troe\".",
                        ));
                    }
                }
            }
        };

        let fwd = build_arrhenius_rate_v1(
            a,
            b,
            ea,
            forward_order,
            units,
            DEFAULT_REFERENCE_TEMP_K,
        )?;
        let mut elem_rxn = ElementaryReactionV1::new(rxn_id, reactants, products, fwd)
            .map_err(|e| {
                CustomMechError::new(
                    "FCHEM-CLM-INVALID-AMOUNT",
                    format!("reaction '{id_str}' rejected: {e}"),
                    "Ensure distinct reactant/product sides and valid orders.",
                )
            })?
            .with_pressure_dependence(pressure_dep);
        if !reversible {
            elem_rxn = elem_rxn.irreversible();
            irrev_ids.push(id_str.to_owned());
        }
        reactions.push(elem_rxn);
    }

    let count = reactions.len();
    if !(0.0..=1e-6).contains(&rel_mass_tol) || !rel_mass_tol.is_finite() {
        return Err(CustomMechError::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("relative_mass_tolerance {rel_mass_tol} outside admitted [0.0, 1e-6]"),
            "Supply relative_mass_tolerance in [0.0, 1e-6].",
        ));
    }
    let mut seen_ids = std::collections::BTreeSet::new();
    for r in &reactions {
        if !seen_ids.insert(r.reaction().as_str()) {
            return Err(CustomMechError::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!("duplicate reaction id '{}' in mechanism '{mech_id}'", r.reaction().as_str()),
                "Assign a unique reaction id to every elementary reaction.",
            ));
        }
    }
    let mechanism = IdealGasKineticsV1::new(
        bank.clone(),
        mech_id,
        mech_version as u32,
        reactions,
        rel_mass_tol,
    )
    .map_err(|e| {
        let msg = e.to_string();
        let code = if msg.to_ascii_lowercase().contains("mass")
            || msg.to_ascii_lowercase().contains("balance")
            || msg.to_ascii_lowercase().contains("charge")
        {
            "FCHEM-ID-COMPOSITION-UNCLOSED"
        } else {
            "FCHEM-IO-SCHEMA-INVALID"
        };
        CustomMechError::new(
            code,
            format!("IdealGasKineticsV1 rejected mechanism '{mech_id}': {msg}"),
            "Check unique reaction IDs, mechanism identifier syntax, stoichiometry, and molecular mass consistency.",
        )
    })?;
    Ok(LoadedCustomMechanism {
        mechanism,
        source_units: units,
        reaction_count: count,
        irreversible_count: irrev_ids.len(),
        irreversible_ids: irrev_ids,
    })
}
