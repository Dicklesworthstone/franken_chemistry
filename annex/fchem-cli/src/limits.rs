//! Exact linear feasibility, exact ranges, extrema, and Farkas infeasibility certificates for
//! declared ingredient limits (`fc-bd-001-s5qlc`, FW-71.07).
//!
//! Solves over the exact mass-fraction simplex (`x >= 0`, `sum x_j = 1`) via
//! `fchem_formulation::simplex::feasibility::solve_feasibility`, computes exact ranges and
//! `--lowest` / `--highest` extrema using exact rational linear / Dinkelbach fractional
//! programming, and passes every primal recipe and every Farkas impossibility dual through
//! `fchem_admit::enclosure::farkas::{verify_primal_simplex, verify_farkas_certificate}` before
//! returning any answer.

mod rounded;
mod space;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use fchem_admit::enclosure::farkas::{
    FarkasVerification, verify_farkas_certificate, verify_primal_simplex,
};
use fchem_elements::{Rational, RefusalCode};
use fchem_formulation::MAX_SLOTS;
use fchem_formulation::recipe::toml::{self, Value as TomlValue};
use fchem_formulation::simplex::feasibility::{
    ConstraintId, DEFAULT_MAX_PIVOTS, FeasibilityVerdict, LinearConstraint, LinearRecipeFamily,
    RestoringOutcome, solve_feasibility,
};

use crate::envelope::{Outcome, Refused};
use crate::json;
use crate::sources::{Sources, unread};

pub(crate) const USAGE: &str = "fchem formulate limits FILE|- [--lowest NAME | --highest NAME]";
const SCHEMA_INPUT: &str = "fchem.formulation-limits.v1";
const SCHEMA_OUTPUT: &str = "fchem.formulate-limits.v1";
const LIMIT_BYTES: usize = 256 * 1024;
const MAX_DINKELBACH_ITERS: usize = 64;
const DEFAULT_SCOPE: &str = "declared linear formulation limits";
const ARITHMETIC_ONLY_NOTE: &str = "Exact linear arithmetic over the declared mass-fraction limits only; no claim that any listed recipe mixes, cures, stays stable, or performs in service.";
const LAYOUT: &str = "Write TOML with schema = \"fchem.formulation-limits.v1\", [ingredients.<name>] tables of amounts per gram, and [limits.<id>] tables of kind \"share\", \"average\", or \"ratio\".";

/// Whether `--lowest` or `--highest` was requested.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtremumSense {
    Lowest,
    Highest,
}

impl ExtremumSense {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Lowest => "lowest",
            Self::Highest => "highest",
        }
    }
}

/// A requested extremum query (`--lowest NAME` or `--highest NAME`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtremumQuery {
    pub sense: ExtremumSense,
    pub target: String,
}

/// Raw solver restoring entry handed to the independent `fchem-admit` verification gate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RawRestoringOutcome {
    Restorable {
        delta_star: Rational,
        witness: Vec<Rational>,
    },
    IndependentSecondaryConflict {
        secondary_dual_y: Vec<Rational>,
    },
}

/// Raw restoring record for one active constraint in an infeasible certificate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawRestoring {
    pub constraint_index: usize,
    pub outcome: RawRestoringOutcome,
}

/// Unchecked solver answer handed to [`finalize_raw`] for independent `fchem-admit` certification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RawAnswer {
    Feasible {
        witness: Vec<Rational>,
    },
    Infeasible {
        dual_y: Vec<Rational>,
        dual_objective: Rational,
        restoring: Vec<RawRestoring>,
    },
}

#[derive(Clone, Debug)]
struct IngredientSpec {
    name: String,
    amounts: BTreeMap<String, Rational>,
}

#[derive(Clone, Debug)]
enum LimitKind {
    Share {
        ingredient_index: usize,
    },
    Average {
        coeffs: Vec<Rational>,
    },
    Ratio {
        numerator: String,
        denominator: String,
        scale: Rational,
        num: Vec<Rational>,
        den: Vec<Rational>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BoundSpec {
    Min(Rational),
    Max(Rational),
    Range { min: Rational, max: Rational },
    Equal(Rational),
}

#[derive(Clone, Debug)]
struct LimitSpec {
    id: String,
    kind: LimitKind,
    bound: BoundSpec,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BoundSide {
    Min,
    Max,
    EqualMin,
    EqualMax,
}

impl BoundSide {
    const fn bound_label(self) -> &'static str {
        match self {
            Self::Min => "min",
            Self::Max => "max",
            Self::EqualMin | Self::EqualMax => "equal",
        }
    }

    const fn direction(self) -> &'static str {
        match self {
            Self::Min | Self::EqualMin => "lower",
            Self::Max | Self::EqualMax => "raise",
        }
    }

    const fn is_upper(self) -> bool {
        matches!(self, Self::Max | Self::EqualMax)
    }

    const fn is_equal(self) -> bool {
        matches!(self, Self::EqualMin | Self::EqualMax)
    }
}

#[derive(Clone, Copy, Debug)]
struct CompiledRow {
    limit_index: usize,
    side: BoundSide,
    current_bound: Rational,
}

#[derive(Clone, Debug)]
struct LimitsDoc {
    scope: String,
    ingredients: Vec<IngredientSpec>,
    universal_amounts: Vec<String>,
    limits: Vec<LimitSpec>,
    rows: Vec<CompiledRow>,
}

#[derive(Clone, Debug)]
enum TargetKind {
    Ingredient(usize),
    Amount(String),
    Ratio(usize),
}

impl TargetKind {
    const fn label(&self) -> &'static str {
        match self {
            Self::Ingredient(_) => "share",
            Self::Amount(_) => "average",
            Self::Ratio(_) => "ratio",
        }
    }
}

fn arithmetic(err: fchem_elements::Refusal) -> Refused {
    Refused::typed(err.code.as_str(), err.reason, err.next_actions.join(" "))
}

fn formulation_error(err: fchem_formulation::FormulationRefusal) -> Refused {
    Refused::typed(err.code.as_str(), err.reason, err.next_actions.join(" "))
}

fn admit_error(err: fchem_admit::refusal::Refusal) -> Refused {
    Refused::typed(err.code.as_str(), err.reason, err.next_actions.join(" "))
}

fn dot(a: &[Rational], x: &[Rational]) -> Result<Rational, Refused> {
    if a.len() != x.len() {
        return Err(Refused::internal(
            "mismatched vector lengths in linear dot product",
        ));
    }
    let mut acc = Rational::ZERO;
    for (&ai, &xi) in a.iter().zip(x.iter()) {
        if !ai.is_zero() && !xi.is_zero() {
            let prod = ai.checked_mul(xi).map_err(arithmetic)?;
            acc = acc.checked_add(prod).map_err(arithmetic)?;
        }
    }
    Ok(acc)
}

fn negate_vec(v: &[Rational]) -> Result<Vec<Rational>, Refused> {
    v.iter()
        .map(|&x| x.checked_neg().map_err(arithmetic))
        .collect()
}

fn linear_ratio_coeffs(
    num: &[Rational],
    den: &[Rational],
    scale: Rational,
    bound: Rational,
    upper: bool,
) -> Result<Vec<Rational>, Refused> {
    let mut out = Vec::with_capacity(num.len());
    for (&n, &d) in num.iter().zip(den.iter()) {
        let sn = scale.checked_mul(n).map_err(arithmetic)?;
        let bd = bound.checked_mul(d).map_err(arithmetic)?;
        let c = if upper {
            sn.checked_sub(bd).map_err(arithmetic)?
        } else {
            bd.checked_sub(sn).map_err(arithmetic)?
        };
        out.push(c);
    }
    Ok(out)
}

fn check_name(kind: &str, name: &str) -> Result<(), Refused> {
    if name.is_empty() || name.trim() != name || name.chars().any(char::is_control) {
        return Err(Refused::usage(
            format!("{kind} name {name:?} must be non-blank and free of control characters"),
            LAYOUT,
        ));
    }
    Ok(())
}

fn parse_rational(value: &TomlValue, context: &str) -> Result<Rational, Refused> {
    let text = match value {
        TomlValue::Num { text, .. } | TomlValue::Str(text) => text.as_str(),
        other => {
            return Err(Refused::usage(
                format!(
                    "{context} must be a number or quoted rational, got {}",
                    other.kind()
                ),
                "Write an exact integer, decimal, or fraction such as 0.25 or \"1/4\".",
            ));
        }
    };
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed != text {
        return Err(Refused::usage(
            format!("{context}: invalid exact number {text:?}"),
            "Write an exact integer, decimal, or fraction such as 0.25 or \"1/4\", with no spaces.",
        ));
    }
    trimmed.parse::<Rational>().map_err(|err| {
        if err.code == RefusalCode::Overflow {
            arithmetic(err)
        } else {
            Refused::usage(
                format!(
                    "{context}: cannot read {text:?} as an exact rational ({})",
                    err.reason
                ),
                "Write an exact integer, decimal, or fraction such as 0.25 or \"1/4\".",
            )
        }
    })
}

fn require_str<'a>(
    table: &'a BTreeMap<String, TomlValue>,
    key: &str,
    context: &str,
) -> Result<&'a str, Refused> {
    match table.get(key) {
        Some(TomlValue::Str(s)) => Ok(s.as_str()),
        Some(other) => Err(Refused::usage(
            format!("{context}.{key} must be a string, got {}", other.kind()),
            LAYOUT,
        )),
        None => Err(Refused::usage(
            format!("{context} is missing required key `{key}`"),
            LAYOUT,
        )),
    }
}

fn reject_unknown_keys(
    table: &BTreeMap<String, TomlValue>,
    allowed: &[&str],
    context: &str,
) -> Result<(), Refused> {
    for key in table.keys() {
        if !allowed.contains(&key.as_str()) {
            return Err(Refused::usage(
                format!("{context} has unknown key `{key}`"),
                format!("Allowed keys in {context}: {}.", allowed.join(", ")),
            ));
        }
    }
    Ok(())
}

fn parse_doc(text: &str) -> Result<LimitsDoc, Refused> {
    if text.len() > LIMIT_BYTES {
        return Err(Refused::resource(
            "FCHEM-WK-BUDGET",
            "the limits file is larger than 256 KiB",
            "Use one limits document up to 256 KiB.",
        ));
    }
    let root = toml::parse(text).map_err(|err| {
        Refused::usage(format!("cannot parse limits file: {}", err.reason), LAYOUT)
    })?;
    reject_unknown_keys(
        &root,
        &["schema", "scope", "ingredients", "limits"],
        "limits document",
    )?;
    let schema = require_str(&root, "schema", "limits document")?;
    if schema != SCHEMA_INPUT {
        return Err(Refused::usage(
            format!("expected schema {SCHEMA_INPUT:?}, got {schema:?}"),
            format!("Set schema = \"{SCHEMA_INPUT}\" at the top of the file."),
        ));
    }
    let scope = match root.get("scope") {
        None => DEFAULT_SCOPE.to_owned(),
        Some(TomlValue::Str(s)) => {
            if s.trim().is_empty() || s.chars().any(char::is_control) {
                return Err(Refused::usage(
                    "scope must be non-blank and free of control characters",
                    LAYOUT,
                ));
            }
            s.clone()
        }
        Some(other) => {
            return Err(Refused::usage(
                format!("scope must be a string, got {}", other.kind()),
                LAYOUT,
            ));
        }
    };

    let Some(TomlValue::Table(ing_table)) = root.get("ingredients") else {
        return Err(Refused::usage(
            "limits document requires an [ingredients.<name>] section",
            LAYOUT,
        ));
    };
    if ing_table.is_empty() {
        return Err(Refused::usage(
            "limits document must declare at least one ingredient",
            LAYOUT,
        ));
    }
    if ing_table.len() > MAX_SLOTS {
        return Err(Refused::typed(
            "FCHEM-GYM-WITNESS-SCOPE",
            format!(
                "limits document declares {} ingredients; at most {MAX_SLOTS} are supported",
                ing_table.len()
            ),
            format!("Keep at most {MAX_SLOTS} ingredients in one linear family."),
        ));
    }

    let mut ingredients = Vec::with_capacity(ing_table.len());
    let mut ingredient_index: BTreeMap<String, usize> = BTreeMap::new();
    let mut all_amount_names: BTreeSet<String> = BTreeSet::new();
    for (name, val) in ing_table {
        check_name("ingredient", name)?;
        let TomlValue::Table(fields) = val else {
            return Err(Refused::usage(
                format!("[ingredients.{name}] must be a table of amounts per gram"),
                LAYOUT,
            ));
        };
        let mut amounts = BTreeMap::new();
        for (amount_name, raw_val) in fields {
            check_name("amount", amount_name)?;
            let r = parse_rational(raw_val, &format!("ingredients.{name}.{amount_name}"))?;
            all_amount_names.insert(amount_name.clone());
            amounts.insert(amount_name.clone(), r);
        }
        ingredient_index.insert(name.clone(), ingredients.len());
        ingredients.push(IngredientSpec {
            name: name.clone(),
            amounts,
        });
    }

    for amount_name in &all_amount_names {
        if ingredient_index.contains_key(amount_name) {
            return Err(Refused::usage(
                format!(
                    "amount {amount_name:?} has the same name as an ingredient, which makes --lowest/--highest ambiguous"
                ),
                "Give ingredients and per-gram amounts distinct names.",
            ));
        }
    }

    let universal_amounts: Vec<String> = all_amount_names
        .iter()
        .filter(|amount| {
            ingredients
                .iter()
                .all(|ing| ing.amounts.contains_key(amount.as_str()))
        })
        .cloned()
        .collect();

    let extract_amount_vec = |amount: &str, limit_id: &str| -> Result<Vec<Rational>, Refused> {
        let missing: Vec<&str> = ingredients
            .iter()
            .filter(|ing| !ing.amounts.contains_key(amount))
            .map(|ing| ing.name.as_str())
            .collect();
        if !missing.is_empty() {
            return Err(Refused::typed(
                "FCHEM-ID-MISSING-AXIS",
                format!(
                    "limit `{limit_id}` needs amount `{amount}`, which is not stated for ingredient(s): {}",
                    missing.join(", ")
                ),
                format!(
                    "Add `{amount} = ...` to [ingredients.<name>] for every ingredient (use \"0\" if it brings none)."
                ),
            ));
        }
        Ok(ingredients.iter().map(|ing| ing.amounts[amount]).collect())
    };

    let mut limits = Vec::new();
    let mut rows = Vec::new();
    if let Some(raw_limits) = root.get("limits") {
        let TomlValue::Table(lim_table) = raw_limits else {
            return Err(Refused::usage(
                "[limits] must be a table of [limits.<id>] entries",
                LAYOUT,
            ));
        };
        for (id, val) in lim_table {
            check_name("limit", id)?;
            let TomlValue::Table(fields) = val else {
                return Err(Refused::usage(
                    format!("[limits.{id}] must be a table"),
                    LAYOUT,
                ));
            };
            let ctx = format!("limits.{id}");
            let kind_str = require_str(fields, "kind", &ctx)?;
            let kind = match kind_str {
                "share" => {
                    reject_unknown_keys(
                        fields,
                        &["kind", "ingredient", "min", "max", "equal"],
                        &ctx,
                    )?;
                    let ing_name = require_str(fields, "ingredient", &ctx)?;
                    let Some(&idx) = ingredient_index.get(ing_name) else {
                        return Err(Refused::typed(
                            "FCHEM-ID-MISSING-AXIS",
                            format!("limit `{id}` names unknown ingredient `{ing_name}`"),
                            format!(
                                "Declare [ingredients.{ing_name}] or use one of: {}.",
                                ingredients
                                    .iter()
                                    .map(|i| i.name.as_str())
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            ),
                        ));
                    };
                    LimitKind::Share {
                        ingredient_index: idx,
                    }
                }
                "average" => {
                    reject_unknown_keys(fields, &["kind", "amount", "min", "max", "equal"], &ctx)?;
                    let amount = require_str(fields, "amount", &ctx)?;
                    let coeffs = extract_amount_vec(amount, id)?;
                    LimitKind::Average { coeffs }
                }
                "ratio" => {
                    reject_unknown_keys(
                        fields,
                        &[
                            "kind",
                            "numerator",
                            "denominator",
                            "scale",
                            "min",
                            "max",
                            "equal",
                        ],
                        &ctx,
                    )?;
                    if ingredient_index.contains_key(id) || all_amount_names.contains(id) {
                        return Err(Refused::usage(
                            format!(
                                "ratio limit `{id}` shares its name with an ingredient or amount, which makes --lowest/--highest ambiguous"
                            ),
                            "Give each ratio limit a name distinct from every ingredient and amount.",
                        ));
                    }
                    let numerator = require_str(fields, "numerator", &ctx)?;
                    let denominator = require_str(fields, "denominator", &ctx)?;
                    let scale = match fields.get("scale") {
                        None => Rational::ONE,
                        Some(raw) => parse_rational(raw, &format!("{ctx}.scale"))?,
                    };
                    if scale <= Rational::ZERO {
                        return Err(Refused::typed(
                            "FCHEM-RUNG-OUT-OF-DOMAIN",
                            format!("ratio limit `{id}` has non-positive scale {scale}"),
                            "Set scale to a strictly positive rational number (or omit it for 1).",
                        ));
                    }
                    let num = extract_amount_vec(numerator, id)?;
                    let den = extract_amount_vec(denominator, id)?;
                    for (ing, &d) in ingredients.iter().zip(&den) {
                        if d < Rational::ZERO {
                            return Err(Refused::typed(
                                "FCHEM-RUNG-OUT-OF-DOMAIN",
                                format!(
                                    "ratio limit `{id}` denominator `{denominator}` is negative ({d}) on ingredient `{}`",
                                    ing.name
                                ),
                                "Linearizing a ratio requires a nonnegative denominator on every ingredient.",
                            ));
                        }
                    }
                    if den.iter().all(|d| d.is_zero()) {
                        return Err(Refused::typed(
                            "FCHEM-RUNG-OUT-OF-DOMAIN",
                            format!(
                                "ratio limit `{id}` has denominator `{denominator}` equal to zero on every ingredient, so its second sum is always zero"
                            ),
                            format!(
                                "Give at least one ingredient a strictly positive `{denominator}` amount, or remove ratio limit `{id}`."
                            ),
                        ));
                    }
                    LimitKind::Ratio {
                        numerator: numerator.to_owned(),
                        denominator: denominator.to_owned(),
                        scale,
                        num,
                        den,
                    }
                }
                other => {
                    return Err(Refused::usage(
                        format!("{ctx}.kind {other:?} is not \"share\", \"average\", or \"ratio\""),
                        "Set kind = \"share\", \"average\", or \"ratio\".",
                    ));
                }
            };

            let min = fields
                .get("min")
                .map(|v| parse_rational(v, &format!("{ctx}.min")))
                .transpose()?;
            let max = fields
                .get("max")
                .map(|v| parse_rational(v, &format!("{ctx}.max")))
                .transpose()?;
            let equal = fields
                .get("equal")
                .map(|v| parse_rational(v, &format!("{ctx}.equal")))
                .transpose()?;

            let bound = match (min, max, equal) {
                (None, None, Some(eq)) => BoundSpec::Equal(eq),
                (Some(_), _, Some(_)) | (_, Some(_), Some(_)) => {
                    return Err(Refused::usage(
                        format!("{ctx} cannot set `equal` together with `min` or `max`"),
                        "Use either `equal` alone or one/both of `min` and `max`.",
                    ));
                }
                (Some(lo), Some(hi), None) => {
                    if lo > hi {
                        return Err(Refused::usage(
                            format!("{ctx} has min ({lo}) greater than max ({hi})"),
                            "Write min <= max, or split conflicting limits into separate entries.",
                        ));
                    }
                    BoundSpec::Range { min: lo, max: hi }
                }
                (Some(lo), None, None) => BoundSpec::Min(lo),
                (None, Some(hi), None) => BoundSpec::Max(hi),
                (None, None, None) => {
                    return Err(Refused::usage(
                        format!("{ctx} must set at least one of `min`, `max`, or `equal`"),
                        "Add min = ..., max = ..., or equal = ... to this limit.",
                    ));
                }
            };

            if matches!(kind, LimitKind::Share { .. }) {
                for share in [min, max, equal].into_iter().flatten() {
                    if share.is_negative() || share > Rational::ONE {
                        return Err(Refused::usage(
                            format!(
                                "{ctx} asks for a share of {share}, and a share lies between 0 and 1"
                            ),
                            "Write the share as a fraction of the whole mass: 0.25 or \"1/4\" for 25%.",
                        ));
                    }
                }
            }

            let limit_index = limits.len();
            match bound {
                BoundSpec::Min(lo) => rows.push(CompiledRow {
                    limit_index,
                    side: BoundSide::Min,
                    current_bound: lo,
                }),
                BoundSpec::Max(hi) => rows.push(CompiledRow {
                    limit_index,
                    side: BoundSide::Max,
                    current_bound: hi,
                }),
                BoundSpec::Range { min: lo, max: hi } => {
                    rows.push(CompiledRow {
                        limit_index,
                        side: BoundSide::Min,
                        current_bound: lo,
                    });
                    rows.push(CompiledRow {
                        limit_index,
                        side: BoundSide::Max,
                        current_bound: hi,
                    });
                }
                BoundSpec::Equal(eq) => {
                    rows.push(CompiledRow {
                        limit_index,
                        side: BoundSide::EqualMin,
                        current_bound: eq,
                    });
                    rows.push(CompiledRow {
                        limit_index,
                        side: BoundSide::EqualMax,
                        current_bound: eq,
                    });
                }
            }
            limits.push(LimitSpec {
                id: id.clone(),
                kind,
                bound,
            });
        }
    }

    Ok(LimitsDoc {
        scope,
        ingredients,
        universal_amounts,
        limits,
        rows,
    })
}

impl LimitsDoc {
    fn slot_names(&self) -> Vec<String> {
        self.ingredients.iter().map(|i| i.name.clone()).collect()
    }

    fn constraint_for(
        &self,
        row: CompiledRow,
        bound_override: Option<Rational>,
    ) -> Result<LinearConstraint, Refused> {
        let limit = &self.limits[row.limit_index];
        let bound = bound_override.unwrap_or(row.current_bound);
        let n = self.ingredients.len();
        let cid_str = match limit.bound {
            BoundSpec::Min(_) | BoundSpec::Max(_) => limit.id.clone(),
            BoundSpec::Range { .. } | BoundSpec::Equal(_) => {
                format!(
                    "{}:{}",
                    limit.id,
                    if row.side.is_upper() { "max" } else { "min" }
                )
            }
        };
        let cid = ConstraintId::new(cid_str).map_err(formulation_error)?;
        let (coeffs, rhs) = match &limit.kind {
            LimitKind::Share {
                ingredient_index, ..
            } => {
                let mut c = vec![Rational::ZERO; n];
                if row.side.is_upper() {
                    c[*ingredient_index] = Rational::ONE;
                    (c, bound)
                } else {
                    c[*ingredient_index] = Rational::integer(-1);
                    (c, bound.checked_neg().map_err(arithmetic)?)
                }
            }
            LimitKind::Average { coeffs, .. } => {
                if row.side.is_upper() {
                    (coeffs.clone(), bound)
                } else {
                    (
                        negate_vec(coeffs)?,
                        bound.checked_neg().map_err(arithmetic)?,
                    )
                }
            }
            LimitKind::Ratio {
                scale, num, den, ..
            } => (
                linear_ratio_coeffs(num, den, *scale, bound, row.side.is_upper())?,
                Rational::ZERO,
            ),
        };
        LinearConstraint::new(cid, coeffs, rhs).map_err(formulation_error)
    }

    fn build_family(&self) -> Result<LinearRecipeFamily, Refused> {
        let mut constraints = Vec::with_capacity(self.rows.len());
        for &row in &self.rows {
            constraints.push(self.constraint_for(row, None)?);
        }
        LinearRecipeFamily::new(&self.scope, self.slot_names(), constraints)
            .map_err(formulation_error)
    }

    fn build_family_without_row(&self, drop_index: usize) -> Result<LinearRecipeFamily, Refused> {
        let dropped = self.rows[drop_index];
        let mut constraints = Vec::with_capacity(self.rows.len());
        for (idx, &row) in self.rows.iter().enumerate() {
            let skip = if dropped.side.is_equal() {
                row.limit_index == dropped.limit_index
            } else {
                idx == drop_index
            };
            if !skip {
                constraints.push(self.constraint_for(row, None)?);
            }
        }
        LinearRecipeFamily::new(&self.scope, self.slot_names(), constraints)
            .map_err(formulation_error)
    }

    fn build_family_with_restored(
        &self,
        row_index: usize,
        restored_bound: Rational,
    ) -> Result<LinearRecipeFamily, Refused> {
        let target = self.rows[row_index];
        let mut constraints = Vec::with_capacity(self.rows.len());
        for (idx, &row) in self.rows.iter().enumerate() {
            let override_bound = if target.side.is_equal() {
                (row.limit_index == target.limit_index).then_some(restored_bound)
            } else {
                (idx == row_index).then_some(restored_bound)
            };
            constraints.push(self.constraint_for(row, override_bound)?);
        }
        LinearRecipeFamily::new(&self.scope, self.slot_names(), constraints)
            .map_err(formulation_error)
    }

    fn resolve_target(&self, name: &str) -> Result<TargetKind, Refused> {
        if let Some(idx) = self.ingredients.iter().position(|i| i.name == name) {
            return Ok(TargetKind::Ingredient(idx));
        }
        if self.universal_amounts.iter().any(|a| a == name) {
            return Ok(TargetKind::Amount(name.to_owned()));
        }
        if let Some(idx) = self
            .limits
            .iter()
            .position(|l| l.id == name && matches!(l.kind, LimitKind::Ratio { .. }))
        {
            return Ok(TargetKind::Ratio(idx));
        }
        // Check if `name` is an amount declared on only a subset of ingredients.
        if self
            .ingredients
            .iter()
            .any(|i| i.amounts.contains_key(name))
        {
            let missing: Vec<&str> = self
                .ingredients
                .iter()
                .filter(|i| !i.amounts.contains_key(name))
                .map(|i| i.name.as_str())
                .collect();
            return Err(Refused::typed(
                "FCHEM-ID-MISSING-AXIS",
                format!(
                    "target `{name}` is not stated for ingredient(s): {}",
                    missing.join(", ")
                ),
                format!(
                    "Add `{name} = ...` to [ingredients.<name>] for every ingredient before asking for --lowest/--highest {name}."
                ),
            ));
        }
        let mut choices: Vec<&str> = self.ingredients.iter().map(|i| i.name.as_str()).collect();
        choices.extend(self.universal_amounts.iter().map(String::as_str));
        choices.extend(
            self.limits
                .iter()
                .filter(|l| matches!(l.kind, LimitKind::Ratio { .. }))
                .map(|l| l.id.as_str()),
        );
        Err(Refused::usage(
            format!("unknown target {name:?} for --lowest/--highest"),
            format!("Choose one of: {}.", choices.join(", ")),
        ))
    }

    fn ratio_limits(&self) -> Vec<(usize, &LimitSpec)> {
        self.limits
            .iter()
            .enumerate()
            .filter(|(_, l)| matches!(l.kind, LimitKind::Ratio { .. }))
            .collect()
    }

    fn format_recipe_summary(&self, x: &[Rational]) -> String {
        self.ingredients
            .iter()
            .zip(x)
            .filter(|(_, share)| !share.is_zero())
            .map(|(ing, share)| format!("{}={share}", ing.name))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// Independently verify a primal simplex recipe via `fchem-admit`.
pub fn check_primal_witness(
    family: &LinearRecipeFamily,
    x: &[Rational],
) -> Result<FarkasVerification, Refused> {
    let (m, d) = family.canonical_matrix();
    verify_primal_simplex(family.scope_label(), &m, &d, x).map_err(admit_error)
}

/// Independently verify a Farkas impossibility dual certificate via `fchem-admit`.
pub fn check_farkas_certificate(
    family: &LinearRecipeFamily,
    y: &[Rational],
) -> Result<FarkasVerification, Refused> {
    let (m, d) = family.canonical_matrix();
    verify_farkas_certificate(family.scope_label(), &m, &d, y).map_err(admit_error)
}

/// Independently verify a secondary Farkas dual certificate claiming dropping `dropped_row`
/// still leaves an independent conflict.
pub fn check_secondary_farkas_certificate(
    family: &LinearRecipeFamily,
    dropped_row: usize,
    y: &[Rational],
) -> Result<FarkasVerification, Refused> {
    let Some(&dropped_weight) = y.get(dropped_row) else {
        return Err(Refused::typed(
            "FCHEM-CLM-VERIFIER-DENY",
            format!(
                "secondary Farkas dual length {} does not cover dropped row {dropped_row}",
                y.len()
            ),
            "Supply a full-length Farkas dual with zero weight on the dropped constraint.",
        ));
    };
    if !dropped_weight.is_zero() {
        return Err(Refused::typed(
            "FCHEM-CLM-VERIFIER-DENY",
            format!(
                "secondary Farkas dual assigns nonzero weight {dropped_weight} to dropped row {dropped_row}"
            ),
            "A secondary independent conflict certificate must have zero weight on the dropped constraint.",
        ));
    }
    check_farkas_certificate(family, y)
}

fn from_verdict(verdict: FeasibilityVerdict) -> RawAnswer {
    match verdict {
        FeasibilityVerdict::Feasible(w) => RawAnswer::Feasible {
            witness: w.witness().to_vec(),
        },
        FeasibilityVerdict::Infeasible(cert) => RawAnswer::Infeasible {
            dual_y: cert.dual_y().to_vec(),
            dual_objective: cert.dual_objective(),
            restoring: cert
                .restoring_deltas()
                .iter()
                .map(|r| RawRestoring {
                    constraint_index: r.constraint_index(),
                    outcome: match r.outcome() {
                        RestoringOutcome::Restorable {
                            delta_star,
                            witness,
                        } => RawRestoringOutcome::Restorable {
                            delta_star: *delta_star,
                            witness: witness.clone(),
                        },
                        RestoringOutcome::IndependentSecondaryConflict { secondary_dual_y } => {
                            RawRestoringOutcome::IndependentSecondaryConflict {
                                secondary_dual_y: secondary_dual_y.clone(),
                            }
                        }
                    },
                })
                .collect(),
        },
    }
}

/// Parse a limits TOML document and run the exact solver, returning the raw unchecked answer
/// (exposed so tests can verify that tampering with certificates before [`finalize_raw`] is refused).
pub fn solve_raw(text: &str) -> Result<RawAnswer, Refused> {
    let doc = parse_doc(text)?;
    let family = doc.build_family()?;
    let verdict = solve_feasibility(&family, DEFAULT_MAX_PIVOTS).map_err(formulation_error)?;
    Ok(from_verdict(verdict))
}

/// Run the full `fchem-admit` verification gate and payload renderer on a raw solver answer.
pub fn finalize_raw(text: &str, query: Option<&ExtremumQuery>, raw: RawAnswer) -> Outcome {
    let doc = parse_doc(text)?;
    let family = doc.build_family()?;
    finalize_answer(&doc, &family, query, raw)
}

/// Exact linear minimization `min_{x in family} (c · x)` on an already-feasible polytope, using
/// `solve_feasibility`'s exact Bland Phase-II restoring LP and independently certifying the
/// returned optimal recipe through `fchem-admit`.
fn minimize_linear_over_feasible(
    family: &LinearRecipeFamily,
    any_feasible: &[Rational],
    c: &[Rational],
    recipes_checked: &mut usize,
) -> Result<(Rational, Vec<Rational>), Refused> {
    if c.is_empty() || c.len() != family.slot_names().len() {
        return Err(Refused::internal(
            "linear objective length does not match ingredient count",
        ));
    }
    if c.iter().all(|&v| v == c[0]) {
        check_primal_witness(family, any_feasible)?;
        *recipes_checked += 1;
        return Ok((c[0], any_feasible.to_vec()));
    }
    let min_c = c.iter().copied().min().unwrap_or(Rational::ZERO);
    let floor_int = min_c.numerator().div_euclid(min_c.denominator());
    let probe_rhs = Rational::integer(floor_int)
        .checked_sub(Rational::ONE)
        .map_err(arithmetic)?;
    let probe_idx = family.constraints().len();
    let mut constraints = family.constraints().to_vec();
    constraints.push(
        LinearConstraint::new(
            ConstraintId::new("__probe_min__").map_err(formulation_error)?,
            c.to_vec(),
            probe_rhs,
        )
        .map_err(formulation_error)?,
    );
    let probe_family = LinearRecipeFamily::new(
        family.scope_label(),
        family.slot_names().to_vec(),
        constraints,
    )
    .map_err(formulation_error)?;
    let verdict =
        solve_feasibility(&probe_family, DEFAULT_MAX_PIVOTS).map_err(formulation_error)?;
    let FeasibilityVerdict::Infeasible(cert) = verdict else {
        return Err(Refused::internal(
            "linear probe below simplex lower bound unexpectedly reported feasible",
        ));
    };
    check_farkas_certificate(&probe_family, cert.dual_y())?;
    let probe_restore = cert
        .restoring_deltas()
        .iter()
        .find(|r| r.constraint_index() == probe_idx)
        .ok_or_else(|| {
            Refused::internal("linear probe constraint missing from Farkas restoring deltas")
        })?;
    let RestoringOutcome::Restorable { witness, .. } = probe_restore.outcome() else {
        return Err(Refused::internal(
            "dropping linear probe from feasible family reported secondary conflict",
        ));
    };
    check_primal_witness(family, witness)?;
    *recipes_checked += 1;
    let val = dot(c, witness)?;
    Ok((val, witness.clone()))
}

fn maximize_linear_over_feasible(
    family: &LinearRecipeFamily,
    any_feasible: &[Rational],
    c: &[Rational],
    recipes_checked: &mut usize,
) -> Result<(Rational, Vec<Rational>), Refused> {
    let neg_c = negate_vec(c)?;
    let (_, witness) =
        minimize_linear_over_feasible(family, any_feasible, &neg_c, recipes_checked)?;
    let val = dot(c, &witness)?;
    Ok((val, witness))
}

/// Exact rational Dinkelbach fractional optimization of `scale * (num · x) / (den · x)` over a
/// feasible polytope starting from `x0` with `den · x0 > 0`.
fn optimize_ratio_over_feasible(
    family: &LinearRecipeFamily,
    x0: &[Rational],
    num: &[Rational],
    den: &[Rational],
    scale: Rational,
    maximize: bool,
    recipes_checked: &mut usize,
) -> Result<(Rational, Vec<Rational>), Refused> {
    let mut cur_x = x0.to_vec();
    check_primal_witness(family, &cur_x)?;
    *recipes_checked += 1;
    for _ in 0..MAX_DINKELBACH_ITERS {
        let num_v = dot(num, &cur_x)?;
        let den_v = dot(den, &cur_x)?;
        if den_v <= Rational::ZERO {
            return Err(Refused::typed(
                "FCHEM-RUNG-OUT-OF-DOMAIN",
                "ratio denominator reached zero during exact fractional optimization",
                "Add a positive lower bound on the denominator sum or an ingredient carrying it.",
            ));
        }
        let lambda = scale
            .checked_mul(num_v)
            .map_err(arithmetic)?
            .checked_div(den_v)
            .map_err(arithmetic)?;
        let obj = linear_ratio_coeffs(num, den, scale, lambda, !maximize)?;
        let (opt_val, next_x) =
            minimize_linear_over_feasible(family, &cur_x, &obj, recipes_checked)?;
        if opt_val >= Rational::ZERO {
            return Ok((lambda, cur_x));
        }
        let next_den = dot(den, &next_x)?;
        if next_den <= Rational::ZERO {
            return Err(Refused::typed(
                "FCHEM-RUNG-OUT-OF-DOMAIN",
                "ratio denominator reached zero on a feasible recipe",
                "Add a positive lower bound on the denominator sum or an ingredient carrying it.",
            ));
        }
        cur_x = next_x;
    }
    Err(Refused::typed(
        "FCHEM-NUM-OVERFLOW",
        format!(
            "exact fractional optimization exceeded {MAX_DINKELBACH_ITERS} Dinkelbach iterations"
        ),
        "Simplify or tighten the linear limits.",
    ))
}

fn zero_denominator(limit: &str, denominator: &str, recipe: &str) -> Refused {
    Refused::typed(
        "FCHEM-RUNG-OUT-OF-DOMAIN",
        format!(
            "ratio limit `{limit}` allows a recipe where the second sum `{denominator}` is zero ({recipe})"
        ),
        format!(
            "Add a positive lower bound on `{denominator}` or on an ingredient carrying it so its sum stays strictly positive."
        ),
    )
}

/// Confirm every declared ratio limit keeps a positive denominator somewhere on the restored
/// polytope; otherwise record a note naming the ratio whose denominator stays zero.
fn restored_ratios_have_positive_denominators(
    doc: &LimitsDoc,
    restored_family: &LinearRecipeFamily,
    witness: &[Rational],
    relaxed_limit_id: &str,
    recipes_checked: &mut usize,
    extra_notes: &mut Vec<String>,
) -> Result<bool, Refused> {
    for (_, ratio_limit) in doc.ratio_limits() {
        let LimitKind::Ratio {
            denominator, den, ..
        } = &ratio_limit.kind
        else {
            continue;
        };
        if dot(den, witness)? <= Rational::ZERO {
            let (max_den, _) =
                maximize_linear_over_feasible(restored_family, witness, den, recipes_checked)?;
            if max_den <= Rational::ZERO {
                extra_notes.push(format!(
                    "Relaxing `{relaxed_limit_id}` alone leaves ratio `{}` with zero denominator `{denominator}` everywhere.",
                    ratio_limit.id
                ));
                return Ok(false);
            }
        }
    }
    Ok(true)
}

fn render_recipe_array(doc: &LimitsDoc, x: &[Rational]) -> String {
    let entries: Vec<String> = doc
        .ingredients
        .iter()
        .zip(x)
        .map(|(ing, share)| {
            format!(
                "{{\"ingredient\":{},\"share\":\"{share}\"}}",
                json::string(&ing.name)
            )
        })
        .collect();
    format!("[{}]", entries.join(","))
}

fn finalize_answer(
    doc: &LimitsDoc,
    family: &LinearRecipeFamily,
    query: Option<&ExtremumQuery>,
    raw: RawAnswer,
) -> Outcome {
    // Validate the requested --lowest / --highest target before branching on feasibility so typos
    // or missing-axis targets are always reported cleanly.
    let resolved_query = match query {
        Some(q) => Some((q, doc.resolve_target(&q.target)?)),
        None => None,
    };

    match raw {
        RawAnswer::Feasible { witness } => {
            let verified = check_primal_witness(family, &witness)?;
            let mut recipes_checked: usize = 1;

            // Zero-denominator soundness check on every declared ratio limit.
            for (_, ratio_limit) in doc.ratio_limits() {
                let LimitKind::Ratio {
                    denominator, den, ..
                } = &ratio_limit.kind
                else {
                    continue;
                };
                let (min_den, x_min_den) =
                    minimize_linear_over_feasible(family, &witness, den, &mut recipes_checked)?;
                if min_den <= Rational::ZERO {
                    return Err(zero_denominator(
                        &ratio_limit.id,
                        denominator,
                        &doc.format_recipe_summary(&x_min_den),
                    ));
                }
            }

            let n = doc.ingredients.len();
            let mut ingredient_ranges = Vec::with_capacity(n);
            let mut ingredient_extremum: Option<(Rational, Vec<Rational>)> = None;
            for (idx, ing) in doc.ingredients.iter().enumerate() {
                let mut e = vec![Rational::ZERO; n];
                e[idx] = Rational::ONE;
                let (lo, x_lo) =
                    minimize_linear_over_feasible(family, &witness, &e, &mut recipes_checked)?;
                let (hi, x_hi) =
                    maximize_linear_over_feasible(family, &witness, &e, &mut recipes_checked)?;
                if let Some((q, TargetKind::Ingredient(t_idx))) = &resolved_query
                    && *t_idx == idx
                {
                    ingredient_extremum = Some(match q.sense {
                        ExtremumSense::Lowest => (lo, x_lo),
                        ExtremumSense::Highest => (hi, x_hi),
                    });
                }
                ingredient_ranges.push(format!(
                    "{{\"name\":{},\"range\":{{\"lo\":\"{lo}\",\"hi\":\"{hi}\"}}}}",
                    json::string(&ing.name)
                ));
            }

            let mut amount_ranges = Vec::with_capacity(doc.universal_amounts.len());
            let mut amount_extremum: Option<(Rational, Vec<Rational>)> = None;
            for amount_name in &doc.universal_amounts {
                let coeffs: Vec<Rational> = doc
                    .ingredients
                    .iter()
                    .map(|ing| ing.amounts[amount_name])
                    .collect();
                let (lo, x_lo) =
                    minimize_linear_over_feasible(family, &witness, &coeffs, &mut recipes_checked)?;
                let (hi, x_hi) =
                    maximize_linear_over_feasible(family, &witness, &coeffs, &mut recipes_checked)?;
                if let Some((q, TargetKind::Amount(t_name))) = &resolved_query
                    && t_name == amount_name
                {
                    amount_extremum = Some(match q.sense {
                        ExtremumSense::Lowest => (lo, x_lo),
                        ExtremumSense::Highest => (hi, x_hi),
                    });
                }
                amount_ranges.push(format!(
                    "{{\"name\":{},\"range\":{{\"lo\":\"{lo}\",\"hi\":\"{hi}\"}}}}",
                    json::string(amount_name)
                ));
            }

            let mut ratio_ranges = Vec::new();
            let mut ratio_extremum: Option<(Rational, Vec<Rational>)> = None;
            for (limit_idx, ratio_limit) in doc.ratio_limits() {
                let LimitKind::Ratio {
                    numerator,
                    denominator,
                    scale,
                    num,
                    den,
                } = &ratio_limit.kind
                else {
                    continue;
                };
                let (lo, x_lo) = optimize_ratio_over_feasible(
                    family,
                    &witness,
                    num,
                    den,
                    *scale,
                    false,
                    &mut recipes_checked,
                )?;
                let (hi, x_hi) = optimize_ratio_over_feasible(
                    family,
                    &witness,
                    num,
                    den,
                    *scale,
                    true,
                    &mut recipes_checked,
                )?;
                if let Some((q, TargetKind::Ratio(t_idx))) = &resolved_query
                    && *t_idx == limit_idx
                {
                    ratio_extremum = Some(match q.sense {
                        ExtremumSense::Lowest => (lo, x_lo),
                        ExtremumSense::Highest => (hi, x_hi),
                    });
                }
                ratio_ranges.push(format!(
                    "{{\"name\":{},\"numerator\":{},\"denominator\":{},\"scale\":\"{scale}\",\"range\":{{\"lo\":\"{lo}\",\"hi\":\"{hi}\"}}}}",
                    json::string(&ratio_limit.id),
                    json::string(numerator),
                    json::string(denominator)
                ));
            }

            let extremum_field = match resolved_query {
                None => String::new(),
                Some((q, kind)) => {
                    let (val, ext_x) = ingredient_extremum
                        .or(amount_extremum)
                        .or(ratio_extremum)
                        .ok_or_else(|| {
                        Refused::internal("resolved extremum target produced no witness")
                    })?;
                    check_primal_witness(family, &ext_x)?;
                    recipes_checked += 1;
                    format!(
                        ",\"extremum\":{{\"sense\":{},\"target\":{},\"kind\":{},\"value\":\"{val}\",\"recipe\":{}}}",
                        json::string(q.sense.as_str()),
                        json::string(&q.target),
                        json::string(kind.label()),
                        render_recipe_array(doc, &ext_x)
                    )
                }
            };

            let notes = json::strings(&[ARITHMETIC_ONLY_NOTE]);
            Ok(format!(
                "{{\"schema\":\"{SCHEMA_OUTPUT}\",\"ok\":true,\"status\":\"feasible\",\"scope\":{},\"recipe\":{}{extremum_field},\"ingredient_ranges\":[{}],\"amount_ranges\":[{}],\"ratio_ranges\":[{}],\"certificate\":{{\"kind\":\"primal_simplex\",\"checked_by\":\"fchem-admit::enclosure::farkas::verify_primal_simplex\",\"recipes_checked\":{recipes_checked},\"rows\":{},\"cols\":{}}},\"notes\":{notes}}}",
                json::string(&doc.scope),
                render_recipe_array(doc, &witness),
                ingredient_ranges.join(","),
                amount_ranges.join(","),
                ratio_ranges.join(","),
                verified.rows(),
                verified.cols()
            ))
        }
        RawAnswer::Infeasible {
            dual_y,
            dual_objective,
            restoring,
        } => {
            let verified = check_farkas_certificate(family, &dual_y)?;
            if verified.dual_objective() != Some(dual_objective) {
                return Err(Refused::typed(
                    "FCHEM-CLM-VERIFIER-DENY",
                    format!(
                        "Farkas dual objective {dual_objective} disagrees with fchem-admit verified objective {:?}",
                        verified.dual_objective()
                    ),
                    "Recompute the Farkas certificate from the declared family.",
                ));
            }
            let expected_active: Vec<usize> = (0..doc.rows.len())
                .filter(|&i| dual_y[i] > Rational::ZERO)
                .collect();
            let got_active: Vec<usize> = restoring.iter().map(|r| r.constraint_index).collect();
            if expected_active.is_empty() || expected_active != got_active {
                return Err(Refused::typed(
                    "FCHEM-CLM-VERIFIER-DENY",
                    "restoring records do not match the positive support of the verified Farkas dual",
                    "Every active constraint in supp(y) must have a verified restoring record.",
                ));
            }

            let mut secondary_duals_checked: usize = 0;
            let mut restoring_recipes_checked: usize = 0;
            let mut conflict_entries = Vec::with_capacity(restoring.len());
            let mut extra_notes: Vec<String> = Vec::new();

            for entry in &restoring {
                let row_idx = entry.constraint_index;
                let row = doc.rows[row_idx];
                let limit = &doc.limits[row.limit_index];
                let mut required_change: Option<Rational> = None;
                let mut restored_bound: Option<Rational> = None;
                let mut enough = false;
                let mut secondary_conflict: Vec<String> = Vec::new();

                match &entry.outcome {
                    RawRestoringOutcome::IndependentSecondaryConflict { secondary_dual_y } => {
                        check_secondary_farkas_certificate(family, row_idx, secondary_dual_y)?;
                        secondary_duals_checked += 1;
                        let mut seen = BTreeSet::new();
                        for (k, r) in doc.rows.iter().enumerate() {
                            if secondary_dual_y[k] > Rational::ZERO {
                                let name = doc.limits[r.limit_index].id.clone();
                                if seen.insert(name.clone()) {
                                    secondary_conflict.push(name);
                                }
                            }
                        }
                    }
                    RawRestoringOutcome::Restorable {
                        delta_star,
                        witness,
                    } => {
                        if *delta_star <= Rational::ZERO {
                            return Err(Refused::typed(
                                "FCHEM-CLM-VERIFIER-DENY",
                                format!(
                                    "restoring change for active limit `{}` must be strictly positive, got {delta_star}",
                                    limit.id
                                ),
                                "Recompute the exact 1-variable restoring LP.",
                            ));
                        }
                        match &limit.kind {
                            LimitKind::Share { .. } | LimitKind::Average { .. } => {
                                let new_bound = if row.side.is_upper() {
                                    row.current_bound
                                        .checked_add(*delta_star)
                                        .map_err(arithmetic)?
                                } else {
                                    row.current_bound
                                        .checked_sub(*delta_star)
                                        .map_err(arithmetic)?
                                };
                                let restored_family =
                                    doc.build_family_with_restored(row_idx, new_bound)?;
                                check_primal_witness(&restored_family, witness)?;
                                restoring_recipes_checked += 1;

                                // Confirm every declared ratio limit keeps a positive denominator
                                // on the restored polytope.
                                if restored_ratios_have_positive_denominators(
                                    doc,
                                    &restored_family,
                                    witness,
                                    &limit.id,
                                    &mut restoring_recipes_checked,
                                    &mut extra_notes,
                                )? {
                                    required_change = Some(*delta_star);
                                    restored_bound = Some(new_bound);
                                    enough = true;
                                }
                            }
                            LimitKind::Ratio {
                                denominator,
                                scale,
                                num,
                                den,
                                ..
                            } => {
                                // First certify the raw solver witness on the RHS-relaxed matrix so
                                // tampered restoring witnesses are caught even for ratio constraints.
                                let mut rhs_relaxed_constraints = family.constraints().to_vec();
                                let orig = &rhs_relaxed_constraints[row_idx];
                                let relaxed_rhs =
                                    orig.rhs().checked_add(*delta_star).map_err(arithmetic)?;
                                rhs_relaxed_constraints[row_idx] = LinearConstraint::new(
                                    orig.id().clone(),
                                    orig.coeffs().to_vec(),
                                    relaxed_rhs,
                                )
                                .map_err(formulation_error)?;
                                let rhs_relaxed_family = LinearRecipeFamily::new(
                                    family.scope_label(),
                                    family.slot_names().to_vec(),
                                    rhs_relaxed_constraints,
                                )
                                .map_err(formulation_error)?;
                                check_primal_witness(&rhs_relaxed_family, witness)?;
                                restoring_recipes_checked += 1;

                                // Now compute the exact restoring move of the ratio bound itself via
                                // exact Dinkelbach over the family without this ratio bound.
                                let reduced = doc.build_family_without_row(row_idx)?;
                                match solve_feasibility(&reduced, DEFAULT_MAX_PIVOTS)
                                    .map_err(formulation_error)?
                                {
                                    FeasibilityVerdict::Infeasible(sec_cert) => {
                                        check_farkas_certificate(&reduced, sec_cert.dual_y())?;
                                        secondary_duals_checked += 1;
                                        let mut seen = BTreeSet::new();
                                        for cid in sec_cert.active_constraints() {
                                            let base = cid
                                                .as_str()
                                                .split(':')
                                                .next()
                                                .unwrap_or(cid.as_str())
                                                .to_owned();
                                            if seen.insert(base.clone()) {
                                                secondary_conflict.push(base);
                                            }
                                        }
                                    }
                                    FeasibilityVerdict::Feasible(w_red) => {
                                        check_primal_witness(&reduced, w_red.witness())?;
                                        restoring_recipes_checked += 1;
                                        let (max_den, x_pos) = maximize_linear_over_feasible(
                                            &reduced,
                                            w_red.witness(),
                                            den,
                                            &mut restoring_recipes_checked,
                                        )?;
                                        if max_den <= Rational::ZERO {
                                            extra_notes.push(format!(
                                                "Even without `{}`, the remaining limits force denominator `{denominator}` to zero.",
                                                limit.id
                                            ));
                                        } else {
                                            let (opt_ratio, x_star) = optimize_ratio_over_feasible(
                                                &reduced,
                                                &x_pos,
                                                num,
                                                den,
                                                *scale,
                                                !row.side.is_upper(),
                                                &mut restoring_recipes_checked,
                                            )?;
                                            let change = if row.side.is_upper() {
                                                opt_ratio
                                                    .checked_sub(row.current_bound)
                                                    .map_err(arithmetic)?
                                            } else {
                                                row.current_bound
                                                    .checked_sub(opt_ratio)
                                                    .map_err(arithmetic)?
                                            };
                                            let restored_family =
                                                doc.build_family_with_restored(row_idx, opt_ratio)?;
                                            check_primal_witness(&restored_family, &x_star)?;
                                            restoring_recipes_checked += 1;
                                            if restored_ratios_have_positive_denominators(
                                                doc,
                                                &restored_family,
                                                &x_star,
                                                &limit.id,
                                                &mut restoring_recipes_checked,
                                                &mut extra_notes,
                                            )? {
                                                required_change = Some(change);
                                                restored_bound = Some(opt_ratio);
                                                enough = true;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                let req_json =
                    required_change.map_or_else(|| "null".to_owned(), |v| format!("\"{v}\""));
                let rest_json =
                    restored_bound.map_or_else(|| "null".to_owned(), |v| format!("\"{v}\""));
                conflict_entries.push(format!(
                    "{{\"limit\":{},\"bound\":{},\"current_bound\":\"{}\",\"direction\":{},\"required_change\":{req_json},\"restored_bound\":{rest_json},\"enough\":{enough},\"secondary_conflict\":{}}}",
                    json::string(&limit.id),
                    json::string(row.side.bound_label()),
                    row.current_bound,
                    json::string(row.side.direction()),
                    json::strings(&secondary_conflict)
                ));
            }

            let dual_y_json: Vec<String> = dual_y.iter().map(|v| format!("\"{v}\"")).collect();
            let mut notes = vec![
                "No recipe on the mass-fraction simplex meets all declared limits together."
                    .to_owned(),
            ];
            if let Some((q, _)) = resolved_query {
                let mut msg = String::new();
                let _ = write!(
                    msg,
                    "No recipe exists to evaluate --{} `{}`.",
                    q.sense.as_str(),
                    q.target
                );
                notes.push(msg);
            }
            notes.extend(extra_notes);
            notes.push(ARITHMETIC_ONLY_NOTE.to_owned());

            Ok(format!(
                "{{\"schema\":\"{SCHEMA_OUTPUT}\",\"ok\":true,\"status\":\"infeasible\",\"scope\":{},\"conflicts\":[{}],\"certificate\":{{\"kind\":\"farkas_dual\",\"checked_by\":\"fchem-admit::enclosure::farkas::verify_farkas_certificate\",\"dual_objective\":\"{dual_objective}\",\"dual_y\":[{}],\"rows\":{},\"cols\":{},\"secondary_duals_checked\":{secondary_duals_checked},\"restoring_recipes_checked\":{restoring_recipes_checked}}},\"notes\":{}}}",
                json::string(&doc.scope),
                conflict_entries.join(","),
                dual_y_json.join(","),
                verified.rows(),
                verified.cols(),
                json::strings(&notes)
            ))
        }
    }
}

/// The answer with rounded ranges, which the command gives when the exact fractions are too long. `None` if a recipe, a bound
/// or a conflict could not be checked.
pub fn answer_rounded(text: &str, query: Option<&ExtremumQuery>) -> Option<Outcome> {
    let family = parse_doc(text).and_then(|doc| Ok((doc.build_family()?, doc)));
    match family {
        Ok((family, doc)) => rounded_answer(&doc, &family, query).transpose(),
        Err(why) => Some(Err(why)),
    }
}

fn rounded_answer(
    doc: &LimitsDoc,
    family: &LinearRecipeFamily,
    query: Option<&ExtremumQuery>,
) -> Result<Option<String>, Refused> {
    let rows = family.constraints().iter().map(|row| space::Row {
        of: row.coeffs().to_vec(),
        at_most: row.rhs(),
    });
    rounded::answer(doc, rows.collect(), query)
}

pub(crate) fn request(args: &[String]) -> Result<(&str, Option<ExtremumQuery>), Refused> {
    let usage = |why: &str| Refused::usage(why, format!("Usage: {USAGE}"));
    let Some((path, flags)) = args.split_first() else {
        return Err(usage("expected a limits file or - for standard input"));
    };
    if path.starts_with("--") {
        if matches!(path.as_str(), "--lowest" | "--highest") {
            return Err(usage("put FILE or - before --lowest or --highest"));
        }
        return Err(Refused::usage(
            format!("unknown option {path}"),
            format!("Usage: {USAGE}"),
        ));
    }

    let mut query: Option<ExtremumQuery> = None;
    let mut i = 0;
    while i < flags.len() {
        match flags[i].as_str() {
            "--lowest" | "--highest" => {
                if query.is_some() {
                    return Err(usage("pass at most one of --lowest or --highest"));
                }
                let sense = if flags[i] == "--lowest" {
                    ExtremumSense::Lowest
                } else {
                    ExtremumSense::Highest
                };
                let Some(name) = flags.get(i + 1) else {
                    return Err(Refused::usage(
                        format!("{} needs a target name", flags[i]),
                        format!("Usage: {USAGE}"),
                    ));
                };
                if name.is_empty() || name.starts_with("--") {
                    return Err(Refused::usage(
                        format!("{} needs a target name, not {name:?}", flags[i]),
                        format!("Usage: {USAGE}"),
                    ));
                }
                query = Some(ExtremumQuery {
                    sense,
                    target: name.clone(),
                });
                i += 2;
            }
            other if other.starts_with("--") => {
                return Err(Refused::usage(
                    format!("unknown option {other}"),
                    format!("Usage: {USAGE}"),
                ));
            }
            other => {
                return Err(Refused::usage(
                    format!("unexpected argument {other:?}"),
                    format!("Usage: {USAGE}"),
                ));
            }
        }
    }
    Ok((path, query))
}

pub(crate) fn limits(args: &[String], sources: &Sources) -> Outcome {
    if matches!(args, [only] if only == "--help") {
        return Ok(format!(
            "{{\"usage\":{},\"input\":{},\"options\":[\"FILE|- reads a TOML limits file from a path or standard input (-).\",\"--lowest NAME gives the exact recipe inside the limits with the lowest value of ingredient, amount, or ratio NAME.\",\"--highest NAME gives the exact recipe inside the limits with the highest value of ingredient, amount, or ratio NAME.\"]}}",
            json::string(USAGE),
            json::string(LAYOUT)
        ));
    }
    let (path, query) = request(args)?;

    let text = sources.text(path).map_err(|e| unread(path, &e, LAYOUT))?;
    let doc = parse_doc(text)?;
    let family = doc.build_family()?;
    let exact = solve_feasibility(&family, DEFAULT_MAX_PIVOTS)
        .map_err(formulation_error)
        .and_then(|verdict| finalize_answer(&doc, &family, query.as_ref(), from_verdict(verdict)));
    let too_long = |why: &Refused| why.code == "FCHEM-NUM-OVERFLOW";
    match exact {
        Err(why) if too_long(&why) => match rounded_answer(&doc, &family, query.as_ref()) {
            Ok(Some(rounded)) => Ok(rounded),
            Err(other) if !too_long(&other) => Err(other),
            _ => Err(why),
        },
        exact => exact,
    }
}
