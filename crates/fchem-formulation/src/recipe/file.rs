//! The `fchem.recipe.v1` reader (§31.5, §31.6): the parsed TOML subset to a typed [`RecipeDecl`].
//!
//! The reader is strict. Unknown keys refuse, and so do: a commanded amount or target index written as an unquoted
//! number (a generic TOML reader would make it a binary float, the G-DATA-15 "f64 sums" plant); a slot that names no
//! ingredient (only a water slot defaults to H₂O); an opaque grade without its spec hash, revision and licence tier;
//! and a `nominal` that is ambiguous or lies outside its range. Datasheet numbers are read from their source text as
//! exact decimals. [U] defaults (BD-041.01), each refusing rather than guessing:
//!
//! - `values = "illustrative" | "specification"` is required and sets the `InputKind` of every datasheet range.
//! - A slot without `supplier` records that the spec names none (`Supplier::NOT_NAMED_BY_SPEC`).
//! - A water slot without an ingredient key is H₂O (`smiles = "O"`); every other slot must name its ingredient.
//! - Molecules and polymers get licence tier `T-OPEN` on their card (structures are facts); grades take their spec's.

use super::toml::{self, Value};
use super::{AmountDecl, BasisDecl, RecipeDecl, Slot, SlotDecl, TargetIndex};
use crate::equivalents::CONVENTION;
use crate::formulation::{
    IngredientCard, IngredientRef, LicenseTier, OpaqueGrade, Role, SemanticValue, SpecRevisionRef,
    Supplier,
};
use crate::refusal::{FormulationRefusal, FormulationResult};
use crate::route::ProcessRoute;
use crate::units::{
    AcidNumber, CoreMassFraction, Density, EquivalentWeight, IsocyanateIndex, NcoContent, OhNumber,
    QuantityInput,
};
use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_molgraph::{MoleculeId, read_smiles};
use fchem_polymer::PolymerSpecId;
use fs_blake3::ContentHash;
use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

impl From<fchem_molgraph::Refusal> for FormulationRefusal {
    fn from(refusal: fchem_molgraph::Refusal) -> Self {
        // The code has a field of its own, so the reason does not repeat it.
        let code = refusal.code.as_str();
        let said = refusal.to_string();
        let reason = said.strip_prefix(&format!("{code}: ")).unwrap_or(&said);
        Self::new(
            crate::refusal::FormulationCode::Io(code),
            reason,
            "Correct the SMILES of the named ingredient, or name it by its MoleculeId display form.",
        )
    }
}

/// The schema string every recipe file declares.
pub const RECIPE_SCHEMA: &str = "fchem.recipe.v1";

/// Whether a recipe file's datasheet values are illustrative or quoted from specification documents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueOrigin {
    Illustrative,
    Specification,
}

const ROOT_KEYS: [&str; 9] = [
    "schema",
    "values",
    "entry_basis",
    "conversions",
    "target_index",
    "slot",
    "subassembly",
    "route",
    "totals",
];
const SLOT_KEYS: [&str; 26] = [
    "name",
    "role",
    "package",
    "stage",
    "volatile",
    "amount",
    "grade",
    "supplier",
    "spec",
    "spec_revision",
    "tier",
    "molecule",
    "smiles",
    "polymer",
    "subassembly",
    "oh_number",
    "acid_number",
    "nco_pct",
    "eq_weight",
    "density",
    "density_temperature_k",
    "nominal",
    "oh_number_nominal",
    "nco_pct_nominal",
    "acid_number_nominal",
    "eq_weight_nominal",
];
const IDENTITY_KEYS: [&str; 5] = ["grade", "molecule", "smiles", "polymer", "subassembly"];
const RANGE_KEYS: [&str; 3] = ["oh_number", "acid_number", "nco_pct"];
const SUBASSEMBLY_KEYS: [&str; 4] = [
    "core",
    "shell",
    "core_mass_fraction",
    "core_mass_fraction_nominal",
];

fn refuse(where_: &str, reason: impl Into<String>) -> FormulationRefusal {
    FormulationRefusal::core(
        RefusalCode::CompositionUnclosed,
        format!("{where_}: {}", reason.into()),
        "Correct the recipe file; the reader never fills in or repairs a value.",
    )
}
fn missing(where_: &str, reason: impl Into<String>, repair: &str) -> FormulationRefusal {
    FormulationRefusal::core(
        RefusalCode::MissingAxis,
        format!("{where_}: {}", reason.into()),
        repair,
    )
}

/// An exact rational from text: an integer, a finite decimal, or `a/b` whose parts are integers or finite decimals.
pub(crate) fn exact(text: &str, where_: &str) -> FormulationResult<Rational> {
    let parse = |part: &str| {
        Rational::from_str(part.trim())
            .map_err(|_| refuse(where_, format!("{text:?} is not an exact decimal or ratio")))
    };
    match text.split_once('/') {
        None => parse(text),
        Some((_, denominator)) if denominator.contains('/') => Err(refuse(
            where_,
            format!("{text:?} has more than one ratio separator"),
        )),
        Some((numerator, denominator)) => {
            let (n, d) = (parse(numerator)?, parse(denominator)?);
            if d.is_zero() {
                return Err(refuse(where_, format!("{text:?} divides by zero")));
            }
            Ok(n.checked_div(d)?)
        }
    }
}

fn with_article(kind: &str) -> String {
    let article = if matches!(
        kind.as_bytes().first(),
        Some(b'a' | b'e' | b'i' | b'o' | b'u')
    ) {
        "an"
    } else {
        "a"
    };
    format!("{article} {kind}")
}

fn describe_value(value: Option<&Value>) -> String {
    match value {
        None => "missing".to_owned(),
        Some(Value::Str(s)) => format!("found {s:?}"),
        Some(Value::Num { text, .. }) => format!("found {text}"),
        Some(Value::Bool(b)) => format!("found {b}"),
        Some(other) => format!("found {}", with_article(other.kind())),
    }
}

fn number(value: &Value, where_: &str) -> FormulationResult<Rational> {
    match value {
        Value::Num { text, .. } => exact(text, where_),
        other => Err(refuse(
            where_,
            format!("expected a number, found {}", with_article(other.kind())),
        )),
    }
}

/// A quoted exact amount. An unquoted number refuses: a generic TOML reader would hold it as a binary float.
fn quoted(value: &Value, where_: &str) -> FormulationResult<Rational> {
    match value {
        Value::Str(text) => exact(text, where_),
        Value::Num { text, .. } => Err(refuse(
            where_,
            format!(
                "{text} is unquoted; a commanded value is an exact rational string (\"{text}\"), never a float"
            ),
        )),
        other => Err(refuse(
            where_,
            format!(
                "expected a quoted exact value, found {}",
                with_article(other.kind())
            ),
        )),
    }
}

fn string<'v>(value: &'v Value, where_: &str) -> FormulationResult<&'v str> {
    match value {
        Value::Str(text) => Ok(text),
        other => Err(refuse(
            where_,
            format!("expected a string, found {}", with_article(other.kind())),
        )),
    }
}

fn boolean(value: &Value, where_: &str) -> FormulationResult<bool> {
    match value {
        Value::Bool(b) => Ok(*b),
        other => Err(refuse(
            where_,
            format!(
                "expected true or false, found {}",
                with_article(other.kind())
            ),
        )),
    }
}

fn table<'v>(value: &'v Value, where_: &str) -> FormulationResult<&'v BTreeMap<String, Value>> {
    match value {
        Value::Table(t) => Ok(t),
        other => Err(refuse(
            where_,
            format!("expected a table, found {}", with_article(other.kind())),
        )),
    }
}

fn check_keys(
    map: &BTreeMap<String, Value>,
    allowed: &[&str],
    where_: &str,
) -> FormulationResult<()> {
    match map.keys().find(|k| !allowed.contains(&k.as_str())) {
        Some(key) => Err(refuse(where_, format!("unknown key {key:?}"))),
        None => Ok(()),
    }
}

fn range(value: &Value, where_: &str) -> FormulationResult<RationalInterval> {
    match value {
        Value::Array(items) if items.len() == 2 => {
            let (lo, hi) = (number(&items[0], where_)?, number(&items[1], where_)?);
            if lo > hi {
                return Err(refuse(where_, format!("range [{lo}, {hi}] is reversed")));
            }
            Ok(RationalInterval::new(lo, hi)?)
        }
        other => Err(refuse(
            where_,
            format!(
                "expected a [low, high] datasheet range, found {}",
                with_article(other.kind())
            ),
        )),
    }
}

struct Ctx {
    origin: ValueOrigin,
}

impl Ctx {
    fn input(
        &self,
        bounds: RationalInterval,
        source: String,
        nominal: Option<Rational>,
    ) -> FormulationResult<QuantityInput> {
        let input = match self.origin {
            ValueOrigin::Illustrative => QuantityInput::illustrative(bounds, source)?,
            ValueOrigin::Specification => QuantityInput::specified(bounds, source)?,
        };
        Ok(match nominal {
            Some(n) => input.with_nominal(n)?,
            None => input,
        })
    }
}

/// Read a full recipe file.
pub(crate) fn read(text: &str) -> FormulationResult<RecipeDecl> {
    let root = toml::parse(text)?;
    check_keys(&root, &ROOT_KEYS, "recipe")?;
    let get = |key: &str| root.get(key);
    match get("schema").map(|v| string(v, "schema")).transpose()? {
        Some(RECIPE_SCHEMA) => {}
        Some(other) => {
            return Err(missing(
                "schema",
                format!("expected {RECIPE_SCHEMA:?}, found {other:?}"),
                "Declare schema = \"fchem.recipe.v1\".",
            ));
        }
        None => {
            return Err(missing(
                "schema",
                format!("missing; expected {RECIPE_SCHEMA:?}"),
                "Declare schema = \"fchem.recipe.v1\".",
            ));
        }
    }
    let origin = match get("values").map(|v| string(v, "values")).transpose()? {
        Some("illustrative") => ValueOrigin::Illustrative,
        Some("specification") => ValueOrigin::Specification,
        Some(other) => {
            return Err(missing(
                "values",
                format!(
                    "found {other:?}; the file must say whether its datasheet values are illustrative"
                ),
                "Declare values = \"illustrative\" or values = \"specification\".",
            ));
        }
        None => {
            return Err(missing(
                "values",
                "missing; the file must say whether its datasheet values are illustrative",
                "Declare values = \"illustrative\" or values = \"specification\".",
            ));
        }
    };
    let conversions = get("conversions")
        .map(|v| string(v, "conversions"))
        .transpose()?;
    let convention_id = CONVENTION.lines().next().unwrap_or_default();
    if conversions != Some(convention_id) {
        let found = match conversions {
            Some(other) => format!("found {other:?}"),
            None => "missing".to_owned(),
        };
        return Err(missing(
            "conversions",
            format!("{found}; only {convention_id} is implemented"),
            "Declare conversions = \"PU-CONV-1\".",
        ));
    }
    let ctx = Ctx { origin };
    let entry_basis = match get("entry_basis") {
        Some(Value::Str(s)) if s == "mass_g" => BasisDecl::MassGrams,
        Some(Value::Str(s)) if s == "mass_fraction" => BasisDecl::MassFraction,
        Some(Value::Table(t)) => {
            check_keys(t, &["pphp"], "entry_basis")?;
            let Some(Value::Array(items)) = t.get("pphp") else {
                return Err(refuse(
                    "entry_basis",
                    "pphp needs an array of polyol slot names",
                ));
            };
            let reference = items
                .iter()
                .map(|v| string(v, "entry_basis.pphp").map(str::to_owned))
                .collect::<FormulationResult<BTreeSet<_>>>()?;
            if reference.len() != items.len() {
                return Err(refuse(
                    "entry_basis",
                    "a pphp reference slot is listed twice",
                ));
            }
            BasisDecl::Pphp { reference }
        }
        other => {
            return Err(missing(
                "entry_basis",
                describe_value(other),
                "Declare entry_basis = \"mass_g\", \"mass_fraction\" or { pphp = [polyol slots] }.",
            ));
        }
    };
    let target_index = get("target_index")
        .map(|v| -> FormulationResult<TargetIndex> {
            let Value::Table(t) = v else {
                return Err(FormulationRefusal::core(
                    RefusalCode::CompositionUnclosed,
                    format!(
                        "target_index: expected a table, found {}",
                        with_article(v.kind())
                    ),
                    "Write target_index as a table, for example target_index = { value = \"105\", count_water = true }.",
                ));
            };
            check_keys(
                t,
                &["value", "count_water", "count_amines", "count_acids"],
                "target_index",
            )?;
            let value = t.get("value").ok_or_else(|| {
                missing("target_index", "no value", "Declare value = \"<index>\".")
            })?;
            let flag = |key: &str| {
                t.get(key)
                    .map(|v| boolean(v, &format!("target_index.{key}")))
                    .transpose()
            };
            Ok(TargetIndex {
                value: IsocyanateIndex::new(quoted(value, "target_index.value")?)?,
                count_water: flag("count_water")?,
                count_amines: flag("count_amines")?,
                count_acids: flag("count_acids")?.unwrap_or(false),
            })
        })
        .transpose()?;

    let subassemblies = match get("subassembly") {
        Some(v) => table(v, "subassembly")?.clone(),
        None => BTreeMap::new(),
    };
    let Some(Value::Array(rows)) = get("slot") else {
        return Err(missing(
            "slot",
            "no slot array",
            "Declare slot = [ { name = …, role = …, amount = … }, … ].",
        ));
    };
    let mut slots = Vec::with_capacity(rows.len());
    let mut core_fractions = BTreeMap::new();
    let mut used_subassemblies = BTreeSet::new();
    for (index, row) in rows.iter().enumerate() {
        let where_ = format!("slot[{index}]");
        let t = table(row, &where_)?;
        let (decl, core) = slot(t, &ctx, &subassemblies, &where_).map_err(|e| in_slot(e, t))?;
        if let Some((name, core)) = core {
            used_subassemblies.insert(name);
            core_fractions.insert(decl.name.clone(), core);
        }
        slots.push(decl);
    }
    if let Some(unused) = subassemblies
        .keys()
        .find(|k| !used_subassemblies.contains(*k))
    {
        return Err(refuse(
            "subassembly",
            format!("[subassembly.{unused}] is declared but no slot uses it"),
        ));
    }
    let mut declared_totals = BTreeMap::new();
    if let Some(v) = get("totals") {
        for (basis, amount) in table(v, "totals")? {
            declared_totals.insert(basis.clone(), quoted(amount, &format!("totals.{basis}"))?);
        }
    }
    let route = match get("route") {
        None => None,
        Some(v) => {
            let t = table(v, "route")?;
            check_keys(t, &["ops"], "route")?;
            let Some(Value::Array(ops)) = t.get("ops") else {
                return Err(refuse("route", "ops must be an array of operation strings"));
            };
            let ops = ops
                .iter()
                .map(|op| string(op, "route.ops").map(str::to_owned))
                .collect::<FormulationResult<Vec<_>>>()?;
            Some(ProcessRoute::parse(&ops)?)
        }
    };
    Ok(RecipeDecl {
        entry_basis,
        slots,
        target_index,
        declared_totals,
        route,
        core_fractions,
    })
}

type SlotRead = (SlotDecl, Option<(String, CoreMassFraction)>);

/// The types that hold a value do not know whose value it is, so their refusals get the name of the slot here.
fn in_slot(refusal: FormulationRefusal, t: &BTreeMap<String, Value>) -> FormulationRefusal {
    let placed = ["slot", "subassembly "]
        .iter()
        .any(|place| refusal.reason.starts_with(place));
    match t.get("name") {
        Some(Value::Str(name)) if !placed => refusal.within(&format!("slot {name:?}")),
        _ => refusal,
    }
}

fn slot(
    t: &BTreeMap<String, Value>,
    ctx: &Ctx,
    subassemblies: &BTreeMap<String, Value>,
    where_: &str,
) -> FormulationResult<SlotRead> {
    check_keys(t, &SLOT_KEYS, where_)?;
    let name = string(
        t.get("name")
            .ok_or_else(|| missing(where_, "no name", "Name every slot."))?,
        &format!("{where_} name"),
    )?
    .to_owned();
    let where_ = format!("slot {name:?}");
    let where_ = where_.as_str();
    let role_text = string(
        t.get("role")
            .ok_or_else(|| missing(where_, "no role", "Give every slot a role."))?,
        &format!("{where_} role"),
    )?;
    let role = Role::from_name(role_text)
        .ok_or_else(|| refuse(where_, format!("unknown role {role_text:?}")))?;
    let text_opt = |key: &str| {
        t.get(key)
            .map(|v| string(v, &format!("{where_} {key}")).map(str::to_owned))
            .transpose()
    };
    let package = text_opt("package")?;
    let stage = text_opt("stage")?;

    let identities: Vec<&str> = IDENTITY_KEYS
        .into_iter()
        .filter(|k| t.contains_key(*k))
        .collect();
    let mut core = None;
    let (ingredient, tier) = match identities.as_slice() {
        [] if role == Role::Water => (
            IngredientRef::Molecule(read_smiles("O")?.id()?),
            LicenseTier::OpenRedistributable,
        ),
        [] => {
            return Err(missing(
                where_,
                "the slot names no ingredient",
                "Name the ingredient by grade (with spec, spec_revision and tier), molecule, smiles, polymer or \
                 subassembly.",
            ));
        }
        ["subassembly"] => {
            let sub_name = string(&t["subassembly"], &format!("{where_} subassembly"))?;
            let sub = subassemblies.get(sub_name).ok_or_else(|| {
                missing(
                    where_,
                    format!("[subassembly.{sub_name}] is not declared"),
                    "Declare the subassembly table.",
                )
            })?;
            let (ingredient, fraction) = subassembly(
                table(sub, sub_name)?,
                ctx,
                &format!("subassembly {sub_name:?}"),
            )?;
            core = Some((sub_name.to_owned(), fraction));
            (ingredient, LicenseTier::OpenRedistributable)
        }
        [_] => ingredient(t, where_)?,
        _ => {
            return Err(refuse(
                where_,
                format!(
                    "the slot names its ingredient {} ways ({})",
                    identities.len(),
                    identities.join(", ")
                ),
            ));
        }
    };
    if !identities.contains(&"grade") {
        for key in ["supplier", "spec", "spec_revision", "tier"] {
            if t.contains_key(key) {
                return Err(refuse(
                    where_,
                    format!("{key:?} belongs to a grade, but the slot names no grade"),
                ));
            }
        }
    }

    let origin = match ctx.origin {
        ValueOrigin::Illustrative => "illustrative",
        ValueOrigin::Specification => "specification",
    };
    let source = |key: &str| match &ingredient {
        IngredientRef::OpaqueGrade(g) => format!(
            "{} datasheet {} ({origin}), {key}",
            g.grade(),
            g.spec().revision(),
        ),
        _ => format!("slot {name} {key} ({origin})"),
    };
    let ranges: Vec<&str> = RANGE_KEYS
        .into_iter()
        .filter(|k| t.contains_key(*k))
        .collect();
    let shared_nominal = t
        .get("nominal")
        .map(|v| number(v, &format!("{where_} nominal")))
        .transpose()?;
    if shared_nominal.is_some() && ranges.len() != 1 {
        return Err(refuse(
            where_,
            if ranges.is_empty() && matches!(t.get("eq_weight"), Some(Value::Array(_))) {
                "Use eq_weight_nominal for an equivalent weight range, without `nominal`."
            } else {
                "`nominal` applies only when the slot states exactly one datasheet range; use <key>_nominal"
            },
        ));
    }
    let nominal_for = |key: &str| -> FormulationResult<Option<Rational>> {
        let field = format!("{key}_nominal");
        let specific = t
            .get(&field)
            .map(|v| number(v, &format!("{where_} {field}")))
            .transpose()?;
        match (specific, shared_nominal) {
            (Some(_), Some(_)) => Err(refuse(where_, format!("{key} has two nominals"))),
            (Some(n), None) | (None, Some(n)) => Ok(Some(n)),
            (None, None) => Ok(None),
        }
    };
    let mut kinds = Vec::new();
    for key in &ranges {
        let input = ctx.input(
            range(&t[*key], &format!("{where_} {key}"))?,
            source(key),
            nominal_for(key)?,
        )?;
        let kind = match *key {
            "oh_number" => OhNumber::new(input).map(SemanticValue::OhNumber),
            "acid_number" => AcidNumber::new(input).map(SemanticValue::AcidNumber),
            _ => NcoContent::new(input).map(SemanticValue::NcoContent),
        };
        kinds.push(
            kind.map_err(|e| FormulationRefusal::from(e).within(&format!("{where_} {key}")))?,
        );
    }
    // Keep the original meaning of the shared nominal. A quoted equivalent
    // weight already states its exact value and cannot take an override.
    let ew_nominal = t
        .get("eq_weight_nominal")
        .map(|v| number(v, &format!("{where_} eq_weight_nominal")))
        .transpose()?;
    if ew_nominal.is_some() && !matches!(t.get("eq_weight"), Some(Value::Array(_))) {
        return Err(refuse(
            where_,
            "eq_weight_nominal requires eq_weight = [low, high]",
        ));
    }
    if let Some(v) = t.get("eq_weight") {
        let input = match v {
            Value::Array(_) => ctx.input(
                range(v, &format!("{where_} eq_weight"))?,
                source("eq_weight"),
                ew_nominal,
            )?,
            Value::Str(text) => {
                let value = exact(text, &format!("{where_} eq_weight"))?;
                ctx.input(
                    RationalInterval::point(value),
                    source("eq_weight"),
                    Some(value),
                )?
            }
            other => {
                return Err(refuse(
                    where_,
                    format!(
                        "eq_weight must be a string or a range, not {}",
                        with_article(other.kind())
                    ),
                ));
            }
        };
        kinds.push(SemanticValue::EquivalentWeight(EquivalentWeight::new(
            input,
        )?));
    }
    match (t.get("density"), t.get("density_temperature_k")) {
        (None, None) => {}
        (Some(d), Some(temperature)) => {
            let input = ctx.input(
                range(d, &format!("{where_} density"))?,
                source("density"),
                None,
            )?;
            let density = Density::new(
                input,
                number(temperature, &format!("{where_} density_temperature_k"))?,
            );
            kinds.push(SemanticValue::Density(
                density.map_err(|e| FormulationRefusal::from(e).within(where_))?,
            ));
        }
        _ => {
            return Err(missing(
                where_,
                "a density needs its temperature",
                "State density = [lo, hi] (g/cm³) with density_temperature_k.",
            ));
        }
    }
    let amount = match t.get("amount") {
        Some(Value::Str(text)) if text == "from_index" => AmountDecl::FromIndex,
        Some(v) => AmountDecl::Exact(quoted(v, &format!("{where_} amount"))?),
        None => {
            return Err(missing(
                where_,
                "no amount",
                "Command an exact amount or \"from_index\".",
            ));
        }
    };
    let mut slot = Slot::new(ingredient.clone(), role, package, stage)?;
    if let Some(v) = t.get("volatile") {
        slot = slot.with_volatile(boolean(v, &format!("{where_} volatile"))?);
    }
    let card = IngredientCard::new(ingredient, BTreeSet::from([role]), kinds, tier)?;
    Ok((
        SlotDecl {
            name,
            slot,
            amount,
            card: Some(card),
        },
        core,
    ))
}

/// An ingredient named by `grade`, `molecule`, `smiles` or `polymer` in table `t`.
fn ingredient(
    t: &BTreeMap<String, Value>,
    where_: &str,
) -> FormulationResult<(IngredientRef, LicenseTier)> {
    if let Some(v) = t.get("molecule") {
        let text = string(v, &format!("{where_} molecule"))?;
        let id = MoleculeId::from_str(text).map_err(|e| {
            refuse(
                where_,
                format!("molecule {text:?} is not a MoleculeId display form ({e:?})"),
            )
        })?;
        return Ok((
            IngredientRef::Molecule(id),
            LicenseTier::OpenRedistributable,
        ));
    }
    if let Some(v) = t.get("smiles") {
        let place = format!("{where_} smiles");
        let text = string(v, &place)?;
        let id = read_smiles(text)
            .and_then(|molecule| molecule.id())
            .map_err(|e| {
                let mut refusal = FormulationRefusal::from(e).within(&place);
                let start: String = text.chars().take(60).collect();
                let more = if start == text { "" } else { " and so on" };
                refusal.reason = format!("{} in the text {start:?}{more}", refusal.reason);
                refusal
            })?;
        return Ok((
            IngredientRef::Molecule(id),
            LicenseTier::OpenRedistributable,
        ));
    }
    if let Some(v) = t.get("polymer") {
        let place = format!("{where_} polymer");
        let id = polymer_id(string(v, &place)?, &place)?;
        return Ok((IngredientRef::Polymer(id), LicenseTier::OpenRedistributable));
    }
    let grade = string(
        t.get("grade")
            .ok_or_else(|| missing(where_, "no ingredient", "Name the ingredient."))?,
        &format!("{where_} grade"),
    )?;
    let need = |key: &str, repair: &str| {
        t.get(key)
            .ok_or_else(|| missing(where_, format!("grade {grade:?} has no {key}"), repair))
    };
    let spec_text = string(
        need(
            "spec",
            "State spec = \"blake3:<64 lowercase hex>\" of the datasheet.",
        )?,
        &format!("{where_} spec"),
    )?;
    let doc_hash = spec_text
        .strip_prefix("blake3:")
        .filter(|hex| {
            hex.len() == 64 && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        })
        .and_then(ContentHash::from_hex)
        .ok_or_else(|| {
            missing(
                where_,
                format!("spec {spec_text:?} is not blake3:<64 lowercase hex>"),
                "State the datasheet's BLAKE3 content hash.",
            )
        })?;
    let revision = string(
        need("spec_revision", "State the datasheet revision label.")?,
        &format!("{where_} spec_revision"),
    )?;
    let tier_text = string(
        need(
            "tier",
            "State the licence tier: T-OPEN, T-SHAREALIKE, T-FACTS or T-QUARANTINE.",
        )?,
        &format!("{where_} tier"),
    )?;
    let tier = LicenseTier::from_display_name(tier_text)
        .ok_or_else(|| refuse(where_, format!("unknown licence tier {tier_text:?}")))?;
    let supplier = match t.get("supplier") {
        None => Supplier::NOT_NAMED_BY_SPEC,
        Some(v) => Supplier::named(string(v, &format!("{where_} supplier"))?)?,
    };
    let spec = SpecRevisionRef::new(doc_hash, revision, tier)?;
    Ok((
        IngredientRef::OpaqueGrade(OpaqueGrade::new(supplier, grade, spec)?),
        tier,
    ))
}

fn polymer_id(text: &str, where_: &str) -> FormulationResult<PolymerSpecId> {
    PolymerSpecId::from_display(text).map_err(|e| {
        FormulationRefusal::core(
            e.code,
            format!(
                "{where_}: {text:?} is not the id of a polymer: expected fchem:polymer: and 64 lowercase hex digits"
            ),
            "Copy the whole id, or name a product by its grade, with spec, spec_revision and tier.",
        )
    })
}

fn part(value: &Value, where_: &str) -> FormulationResult<IngredientRef> {
    match value {
        Value::Str(text) if text.starts_with("fchem:molecule:") => Ok(IngredientRef::Molecule(
            MoleculeId::from_str(text).map_err(|e| refuse(where_, format!("{text:?}: {e:?}")))?,
        )),
        Value::Str(text) if text.starts_with("fchem:polymer:") => {
            Ok(IngredientRef::Polymer(polymer_id(text, where_)?))
        }
        Value::Table(t) => {
            // A molecule or polymer ID cannot absorb a grade's provenance.
            // Do not silently discard a supplier, licence tier or datasheet.
            let allowed: &[&str] = if t.contains_key("grade") {
                &["grade", "supplier", "spec", "spec_revision", "tier"]
            } else {
                &["molecule", "smiles", "polymer"]
            };
            check_keys(t, allowed, where_)?;
            let identities = IDENTITY_KEYS
                .into_iter()
                .filter(|k| t.contains_key(*k))
                .count();
            if identities != 1 {
                return Err(refuse(
                    where_,
                    "name the part by exactly one of grade, molecule, smiles or polymer",
                ));
            }
            Ok(ingredient(t, where_)?.0)
        }
        other => Err(refuse(
            where_,
            format!(
                "a core or shell is a MoleculeId/PolymerSpecId display string or an inline table, not {}",
                with_article(other.kind())
            ),
        )),
    }
}

fn subassembly(
    t: &BTreeMap<String, Value>,
    ctx: &Ctx,
    where_: &str,
) -> FormulationResult<(IngredientRef, CoreMassFraction)> {
    check_keys(t, &SUBASSEMBLY_KEYS, where_)?;
    let field = |key: &str| {
        t.get(key).ok_or_else(|| {
            missing(
                where_,
                format!("no {key}"),
                "Declare core, shell and core_mass_fraction = [lo, hi].",
            )
        })
    };
    let core = part(field("core")?, &format!("{where_} core"))?;
    let shell = part(field("shell")?, &format!("{where_} shell"))?;
    let bounds = range(
        field("core_mass_fraction")?,
        &format!("{where_} core_mass_fraction"),
    )?;
    let nominal = t
        .get("core_mass_fraction_nominal")
        .map(|v| number(v, &format!("{where_} core_mass_fraction_nominal")))
        .transpose()?;
    let fraction = CoreMassFraction::new(ctx.input(
        bounds,
        format!("{where_} core_mass_fraction"),
        nominal,
    )?)?;
    Ok((
        IngredientRef::pcm_subassembly(core, shell, bounds)?,
        fraction,
    ))
}
