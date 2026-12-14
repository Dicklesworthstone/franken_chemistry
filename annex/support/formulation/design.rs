#![forbid(unsafe_code)]

//! Shared annex command adapter over the current recipe API. Recipe identities
//! come from fchem-formulation. Process fields outside its codec remain in an
//! explicitly separate declaration transcript, never a fabricated route id.

#[path = "route.rs"]
mod route;
pub(crate) use route::DeclaredRoute;

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::process::ExitCode;

use fchem_elements::codec::ContentHash;
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::formulation::{
    IngredientRef, LicenseTier, OpaqueGrade, Role, SpecRevisionRef, Supplier,
};
use fchem_formulation::recipe::{BasisDecl, FormulationSpec, Slot};
use fchem_formulation::{CandidateDesign, FormulationCode, FormulationRefusal, MAX_SLOTS};

const MAX_ARGUMENTS: usize = 4096;
const MAX_ARGUMENT_BYTES: usize = 2048;
const MAX_TOTAL_ARGUMENT_BYTES: usize = 256 * 1024;

pub struct CliOutcome {
    pub output: String,
    pub exit_code: u8,
}

fn main() -> ExitCode {
    let outcome = match process_arguments() {
        Ok(arguments) => execute(&arguments),
        Err(error) => refused(error),
    };
    println!("{}", outcome.output);
    ExitCode::from(outcome.exit_code)
}

pub(crate) fn process_arguments() -> Result<Vec<String>> {
    let mut arguments = Vec::new();
    let mut total = 0_usize;
    for argument in std::env::args_os().skip(1) {
        if arguments.len() >= MAX_ARGUMENTS || argument.len() > MAX_ARGUMENT_BYTES {
            return Err(invalid(
                "argument count or length exceeds the input envelope",
            ));
        }
        total = total
            .checked_add(argument.len())
            .ok_or_else(|| invalid("argument length overflow"))?;
        if total > MAX_TOTAL_ARGUMENT_BYTES {
            return Err(invalid("total argument bytes exceed the input envelope"));
        }
        arguments.push(argument.into_string().map_err(|_| {
            invalid(
                "an argument is not valid Unicode; supply UTF-8 names and exact numeric strings",
            )
        })?);
    }
    Ok(arguments)
}

pub fn execute(arguments: &[String]) -> CliOutcome {
    if let Err(error) = bounded_arguments(arguments) {
        return refused(error);
    }
    if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
        return CliOutcome {
            output: help_json(),
            exit_code: 0,
        };
    }
    match parse(arguments).and_then(|(recipe, route)| design_json(arguments, &recipe, &route)) {
        Ok(output) => CliOutcome {
            output,
            exit_code: 0,
        },
        Err(error) => refused(error),
    }
}

pub(crate) fn bounded_arguments(arguments: &[String]) -> Result<()> {
    if arguments.len() > MAX_ARGUMENTS || arguments.iter().any(|v| v.len() > MAX_ARGUMENT_BYTES) {
        return Err(invalid(
            "argument count or length exceeds the input envelope",
        ));
    }
    let total = arguments.iter().try_fold(0_usize, |n, v| {
        n.checked_add(v.len())
            .ok_or_else(|| invalid("argument length overflow"))
    })?;
    if total > MAX_TOTAL_ARGUMENT_BYTES {
        return Err(invalid("total argument bytes exceed the input envelope"));
    }
    Ok(())
}

pub(crate) fn invalid(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::CompositionUnclosed,
        reason,
        "Correct the declared recipe or process. Unsupported fields must be retained explicitly, never guessed or silently discarded.",
    )
}

pub(crate) fn missing(field: &str) -> Refusal {
    Refusal::new(
        RefusalCode::MissingAxis,
        format!("required input {field} is missing"),
        format!("Supply {field} explicitly; use --help for the input schema."),
    )
}

pub(crate) fn formulation_error(error: FormulationRefusal) -> Refusal {
    let code = match error.code {
        FormulationCode::Core(code) => code,
        FormulationCode::CompositionEnclosure => RefusalCode::CompositionEnclosure,
        FormulationCode::DscTailUnbounded => RefusalCode::DscTailUnbounded,
        _ => RefusalCode::CompositionUnclosed,
    };
    Refusal {
        code,
        reason: format!("{}: {}", error.code.as_str(), error.reason),
        next_actions: error.next_actions,
    }
}

pub(crate) fn refused(error: Refusal) -> CliOutcome {
    CliOutcome {
        output: format!(
            "{{\"schema\":\"fchem.refusal.v1\",\"ok\":false,\"code\":{},\"reason\":{},\"next_actions\":{}}}",
            string(error.code.as_str()),
            string(&error.reason),
            strings(error.next_actions.iter().map(String::as_str))
        ),
        exit_code: 2,
    }
}

pub(crate) fn take<'a>(
    arguments: &'a [String],
    cursor: &mut usize,
    count: usize,
    flag: &str,
) -> Result<&'a [String]> {
    let end = cursor
        .checked_add(count)
        .ok_or_else(|| invalid("argument count overflow"))?;
    let values = arguments
        .get(*cursor..end)
        .ok_or_else(|| invalid(format!("{flag} requires {count} more argument(s)")))?;
    *cursor = end;
    Ok(values)
}

fn q(value: &str) -> Result<Rational> {
    value.parse()
}

fn count(value: &str, limit: usize, flag: &str) -> Result<usize> {
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err(invalid(format!("{flag} count must be a decimal integer")));
    }
    let n = value
        .parse::<usize>()
        .map_err(|_| invalid(format!("{flag} count is too large")))?;
    if !(2..=limit).contains(&n) {
        return Err(invalid(format!("{flag} count must be in 2..={limit}")));
    }
    Ok(n)
}

pub(crate) fn tier(value: &str) -> Result<LicenseTier> {
    LicenseTier::from_display_name(value).ok_or_else(|| {
        invalid(format!(
            "unknown declared source tier {value:?}; unknown rights must remain T-QUARANTINE"
        ))
    })
}

pub(crate) fn spec_revision(
    digest: &str,
    revision: &str,
    declared_tier: LicenseTier,
) -> Result<SpecRevisionRef> {
    let digest = digest.strip_prefix("blake3:").unwrap_or(digest);
    if digest.len() != 64
        || !digest
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err(missing(
            "a full 64-character lowercase BLAKE3 specification digest",
        ));
    }
    let hash =
        ContentHash::from_hex(digest).ok_or_else(|| invalid("invalid specification digest"))?;
    SpecRevisionRef::new(hash, revision, declared_tier).map_err(formulation_error)
}

pub(crate) fn parse(arguments: &[String]) -> Result<(FormulationSpec, DeclaredRoute)> {
    bounded_arguments(arguments)?;
    let mut slots = BTreeMap::new();
    let mut amounts = BTreeMap::new();
    let mut basis = None;
    let mut references = BTreeSet::new();
    let mut nonvolatile = BTreeMap::new();
    let mut route = route::Builder::default();
    let mut cursor = 0;
    while cursor < arguments.len() {
        let flag = &arguments[cursor];
        cursor += 1;
        match flag.as_str() {
            "--basis" => {
                if basis.is_some() {
                    return Err(invalid("--basis may occur only once"));
                }
                let value = &take(arguments, &mut cursor, 1, flag)?[0];
                if !matches!(value.as_str(), "mass" | "fraction" | "pphp") {
                    return Err(invalid("--basis must be mass, fraction or pphp"));
                }
                basis = Some(value.clone());
            }
            "--reference" => {
                let value = &take(arguments, &mut cursor, 1, flag)?[0];
                if !references.insert(value.clone()) {
                    return Err(invalid(format!("duplicate pphp reference {value:?}")));
                }
            }
            "--nonvolatile" => {
                let values = take(arguments, &mut cursor, 2, flag)?;
                let fraction = q(&values[1])?;
                if fraction != Rational::ZERO && fraction != Rational::ONE {
                    return Err(invalid(
                        "partial nonvolatile fractions are not represented by the current commanded recipe; use a separately identified component decomposition",
                    ));
                }
                if nonvolatile.insert(values[0].clone(), fraction).is_some() {
                    return Err(invalid("duplicate nonvolatile declaration"));
                }
            }
            "--slot" | "--molecule-slot" | "--polymer-slot" | "--pcm-slot" => {
                if slots.len() >= MAX_SLOTS {
                    return Err(invalid("more than 64 recipe slots"));
                }
                let fields = take(arguments, &mut cursor, 5, flag)?;
                if fields[0].trim().is_empty() || fields[0].len() > 128 {
                    return Err(invalid("slot names must be nonblank and at most 128 bytes"));
                }
                if slots.contains_key(&fields[0]) {
                    return Err(invalid(format!("duplicate recipe slot {:?}", fields[0])));
                }
                let ingredient = match flag.as_str() {
                    "--molecule-slot" => molecule(arguments, &mut cursor)?,
                    "--polymer-slot" => polymer(arguments, &mut cursor)?,
                    "--pcm-slot" => {
                        let bounds = take(arguments, &mut cursor, 2, flag)?;
                        let fraction = RationalInterval::new(q(&bounds[0])?, q(&bounds[1])?)?;
                        let core = pcm_component(arguments, &mut cursor)?;
                        let shell = pcm_component(arguments, &mut cursor)?;
                        IngredientRef::pcm_subassembly(core, shell, fraction)
                            .map_err(formulation_error)?
                    }
                    _ => grade(arguments, &mut cursor)?,
                };
                let role = Role::from_name(if fields[2] == "pcm-capsule" {
                    "pcm_capsule"
                } else {
                    &fields[2]
                })
                .ok_or_else(|| invalid(format!("unknown ingredient role {:?}", fields[2])))?;
                let slot = Slot::new(
                    ingredient,
                    role,
                    Some(fields[3].clone()),
                    Some(fields[4].clone()),
                )
                .map_err(formulation_error)?;
                amounts.insert(fields[0].clone(), q(&fields[1])?);
                slots.insert(fields[0].clone(), slot);
            }
            "--help" | "-h" => return Err(invalid("--help must be requested by itself")),
            _ => {
                if !route.parse_flag(arguments, &mut cursor, flag)? {
                    return Err(invalid(format!("unknown option {flag:?}")));
                }
            }
        }
    }
    let basis = basis.ok_or_else(|| missing("--basis mass|fraction|pphp"))?;
    if basis != "pphp" && !references.is_empty() {
        return Err(invalid("--reference is only valid with --basis pphp"));
    }
    let basis = match basis.as_str() {
        "mass" => BasisDecl::MassGrams,
        "fraction" => BasisDecl::MassFraction,
        _ => BasisDecl::Pphp {
            reference: references,
        },
    };
    if slots.is_empty() {
        return Err(missing("at least one recipe slot"));
    }
    if !nonvolatile.is_empty() {
        if nonvolatile.keys().ne(slots.keys()) {
            return Err(invalid(
                "--nonvolatile must declare every recipe slot exactly once",
            ));
        }
        for (name, slot) in &mut slots {
            *slot = slot
                .clone()
                .with_volatile(nonvolatile[name] == Rational::ZERO);
        }
    }
    let recipe = FormulationSpec::from_amounts(slots, amounts, basis).map_err(formulation_error)?;
    let route = route.finish(&recipe)?;
    Ok((recipe, route))
}

fn molecule(arguments: &[String], cursor: &mut usize) -> Result<IngredientRef> {
    let text = &take(arguments, cursor, 1, "molecule")?[0];
    let molecule = fchem_molgraph::read_smiles(text)
        .map_err(|e| invalid(format!("molecule input refused: {e}")))?;
    Ok(IngredientRef::Molecule(molecule.id().map_err(|e| {
        invalid(format!("molecule identity refused: {e}"))
    })?))
}

fn grade(arguments: &[String], cursor: &mut usize) -> Result<IngredientRef> {
    let fields = take(arguments, cursor, 5, "opaque grade")?;
    let spec = spec_revision(&fields[3], &fields[2], tier(&fields[4])?)?;
    let supplier = Supplier::named(&fields[0]).map_err(formulation_error)?;
    Ok(IngredientRef::OpaqueGrade(
        OpaqueGrade::new(supplier, &fields[1], spec).map_err(formulation_error)?,
    ))
}

fn polymer(arguments: &[String], cursor: &mut usize) -> Result<IngredientRef> {
    let kind = &take(arguments, cursor, 1, "polymer identity")?[0];
    if kind != "id" {
        return Err(Refusal::new(
            RefusalCode::MissingAxis,
            "legacy polymer moments and end-group fields do not define a current PolymerSpec with a declared MWD artefact",
            "Construct the explicit PolymerSpec with the current polymer API and supply polymer id FULL_POLYMER_SPEC_ID, or retain a supplier grade as an opaque ingredient. No distribution is inferred from moments.",
        ));
    }
    let id = &take(arguments, cursor, 1, "polymer id")?[0];
    Ok(IngredientRef::Polymer(
        fchem_polymer::PolymerSpecId::from_display(id)?,
    ))
}

pub(crate) fn pcm_component(arguments: &[String], cursor: &mut usize) -> Result<IngredientRef> {
    match take(arguments, cursor, 1, "PCM component")?[0].as_str() {
        "molecule" => molecule(arguments, cursor),
        "grade" => grade(arguments, cursor),
        "polymer" => polymer(arguments, cursor),
        kind => Err(invalid(format!(
            "unknown PCM component {kind:?}; declare molecule, grade or polymer"
        ))),
    }
}

pub(crate) fn string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            c if c.is_control() || c == '\u{2028}' || c == '\u{2029}' => {
                out.push_str(&format!("\\u{:04x}", u32::from(c)))
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub(crate) fn strings<'a>(values: impl Iterator<Item = &'a str>) -> String {
    format!("[{}]", values.map(string).collect::<Vec<_>>().join(","))
}

pub(crate) fn rational_map(values: &BTreeMap<String, Rational>) -> String {
    format!(
        "{{{}}}",
        values
            .iter()
            .map(|(k, v)| format!("{}:{}", string(k), string(&v.to_string())))
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn basis_json(basis: &BasisDecl) -> String {
    match basis {
        BasisDecl::MassGrams => "{\"kind\":\"mass\",\"unit\":\"g\"}".into(),
        BasisDecl::MassFraction => "{\"kind\":\"fraction\",\"unit\":\"1\"}".into(),
        BasisDecl::Pphp { reference } => format!(
            "{{\"kind\":\"pphp\",\"unit\":\"parts per hundred polyol\",\"polyol_reference\":{}}}",
            strings(reference.iter().map(String::as_str))
        ),
    }
}

fn scope_json(basis: &str) -> String {
    match basis.strip_prefix("package-") {
        Some(name) => format!(r#"{{"kind":"package","name":{}}}"#, string(name)),
        None => format!(r#"{{"kind":{}}}"#, string(basis)),
    }
}

pub(crate) fn ingredient_json(ingredient: &IngredientRef) -> Result<String> {
    Ok(match ingredient {
        IngredientRef::Molecule(id) => format!(
            r#"{{"kind":"molecule","id":{},"formula":null,"record_scope":"referenced molecule identity"}}"#,
            string(&id.display())
        ),
        IngredientRef::Polymer(id) => format!(
            r#"{{"kind":"polymer","id":{},"formula":null,"record_scope":"referenced polymer specification identity"}}"#,
            string(&id.display())
        ),
        IngredientRef::OpaqueGrade(grade) => format!(
            "{{\"kind\":\"opaque-grade\",\"supplier\":{},\"grade\":{},\"composition\":\"unresolved\",\"specification\":{{\"document_blake3\":{},\"revision\":{},\"declared_tier\":{},\"authority\":\"unverified declaration\"}}}}",
            grade
                .supplier()
                .name()
                .map_or_else(|| "null".into(), string),
            string(grade.grade()),
            string(&grade.spec().doc_hash().to_hex()),
            string(grade.spec().revision()),
            string(grade.spec().tier().display_name())
        ),
        IngredientRef::PcmSubassembly {
            core,
            shell,
            core_mass_fraction,
        } => format!(
            "{{\"kind\":\"pcm-subassembly\",\"core\":{},\"shell\":{},\"core_mass_fraction\":{{\"lo\":{},\"hi\":{},\"unit\":\"1\"}}}}",
            ingredient_json(core)?,
            ingredient_json(shell)?,
            string(&core_mass_fraction.lo().to_string()),
            string(&core_mass_fraction.hi().to_string())
        ),
    })
}

pub(crate) fn recipe_json(recipe: &FormulationSpec) -> Result<String> {
    let slots = recipe
        .slots()
        .iter()
        .map(|(name, slot)| {
            Ok(format!(
                "{{\"name\":{},\"role\":{},\"package\":{},\"stage\":{},\"volatile\":{},\"ingredient\":{}}}",
                string(name),
                string(if slot.role() == Role::PcmCapsule {
                    "pcm-capsule"
                } else {
                    slot.role().name()
                }),
                slot.package().map_or_else(|| "null".into(), string),
                slot.stage().map_or_else(|| "null".into(), string),
                slot.volatile(),
                ingredient_json(slot.ingredient())?
            ))
        })
        .collect::<Result<Vec<_>>>()?
        .join(",");
    let bases = recipe.steps().iter().map(|step| {
        let source: BTreeMap<_,_> = step.members.iter().map(|name| (name.clone(), recipe.amounts()[name])).collect();
        format!("{{\"scope\":{},\"source_basis\":{},\"source_amounts\":{},\"total\":{},\"fractions\":{}}}", scope_json(&step.basis), basis_json(recipe.entry_basis()), rational_map(&source), string(&step.total.to_string()), rational_map(recipe.derived()[&step.basis].fractions()))
    }).collect::<Vec<_>>().join(",");
    Ok(format!(
        "{{\"id\":{},\"entry_basis\":{},\"amounts\":{},\"slots\":[{}],\"bases\":[{}]}}",
        string(&recipe.id().display()),
        basis_json(recipe.entry_basis()),
        rational_map(recipe.amounts()),
        slots,
        bases,
    ))
}

pub(crate) fn design_json(
    arguments: &[String],
    recipe: &FormulationSpec,
    route: &DeclaredRoute,
) -> Result<String> {
    let candidate = match route.current_route() {
        Some(current) => {
            let candidate = CandidateDesign::new(recipe.id(), current.id());
            format!(
                "{{\"id\":{},\"formulation\":{},\"route\":{},\"architecture\":null}}",
                string(&candidate.id().display()),
                string(&recipe.id().display()),
                string(&current.id().display())
            )
        }
        None => format!(
            "{{\"id\":null,\"formulation\":{},\"route\":null,\"architecture\":null,\"unavailable_reason\":{}}}",
            string(&recipe.id().display()),
            string(route.unavailable_reason())
        ),
    };
    Ok(format!(
        "{{\"schema\":\"fchem.design.v1\",\"ok\":true,\"authority\":\"unadmitted\",\"scope\":\"commanded recipe and declared process transcript\",\"colour\":null,\"grants\":[],\"arguments\":{},\"recipe\":{},\"route\":{},\"candidate\":{}}}",
        strings(arguments.iter().map(String::as_str)),
        recipe_json(recipe)?,
        route.json(),
        candidate
    ))
}

pub(crate) fn help_json() -> String {
    let flags = [
        "--basis mass|fraction|pphp",
        "--reference SLOT (repeat for the explicit pphp polyol reference)",
        "--slot NAME AMOUNT ROLE PACKAGE STAGE SUPPLIER GRADE REVISION DOC_BLAKE3 TIER",
        "--molecule-slot NAME AMOUNT ROLE PACKAGE STAGE SMILES",
        "--polymer-slot NAME AMOUNT ROLE PACKAGE STAGE id FULL_POLYMER_SPEC_ID",
        "--pcm-slot NAME AMOUNT ROLE PACKAGE STAGE CORE_FRACTION_LOW CORE_FRACTION_HIGH CORE_COMPONENT SHELL_COMPONENT",
        "PCM components: molecule SMILES, grade SUPPLIER GRADE REVISION DOC_BLAKE3 TIER, or polymer id FULL_POLYMER_SPEC_ID",
        "--nonvolatile SLOT 0|1 (declare all slots; partial nonvolatile fractions require explicit constituent decomposition)",
        "--whole-feed OR --package NAME",
        "--mix STREAM DURATION_S RPM",
        "--apply STREAM WET_THICKNESS_UM",
        "--cure STREAM DURATION_S TEMP_K RH",
        "--post-cure STREAM DURATION_S TEMP_K RH",
        "--cure-profile STREAM linear|previous COUNT (TIME_S TEMP_K RH)...",
        "--post-cure-profile STREAM linear|previous COUNT (TIME_S TEMP_K RH)...",
        "--foam STREAM DURATION_S PRESSURE_PA",
        "--cut STREAM X_MM Y_MM Z_MM",
        "--split INPUT COUNT (OUTPUT FRACTION)...",
        "--merge OUTPUT COUNT INPUT...",
    ];
    format!(
        "{{\"schema\":\"fchem.design.help.v1\",\"flags\":{},\"limits\":{{\"arguments\":{},\"argument_bytes\":{},\"total_argument_bytes\":{},\"slots\":{},\"operations\":{}}},\"notes\":{}}}",
        strings(flags.into_iter()),
        MAX_ARGUMENTS,
        MAX_ARGUMENT_BYTES,
        MAX_TOTAL_ARGUMENT_BYTES,
        MAX_SLOTS,
        route::MAX_OPERATIONS,
        string(
            "All process fields are preserved in the core route identity and a separate bounded source transcript. Complete stream declarations use the version-2 route codec; historically representable whole-feed routes keep version-1 identities. Stream topology and exact branch fractions are checked against the full recipe binding. A transcript digest remains distinct from a ProcessRouteId. Unsupported composition representations refuse. Commanded setpoints do not establish achieved material properties or scientific authority."
        )
    )
}
