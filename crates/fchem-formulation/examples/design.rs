#![forbid(unsafe_code)]

//! Bounded JSON entry point for commanded recipes and their process identities.
//! References and source tiers are declarations, never physical or rights grants.

use std::collections::{BTreeMap, BTreeSet};
use std::process::ExitCode;

use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::MAX_SLOTS;
use fchem_formulation::recipe::{
    BasisScope, FormulationSpec, IngredientRef, RecipeBasis, Role, Slot, SourceTier,
    SpecRevisionRef,
};
use fchem_formulation::route::{
    CandidateDesign, EnvironmentKnot, EnvironmentProfile, InputBinding, Interpolation,
    MAX_OPERATIONS, MAX_PROFILE_KNOTS, Operation, ProcessRoute,
};
use fchem_molgraph::smiles;
use fchem_polymer::{
    DistributionBasis, EndGroups, MAX_MOLAR_MASS_BINS, MolarMassBin, MolarMassMoments, PolymerSpec,
};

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

/// Help, success and every refusal are exactly one JSON line.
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
    if arguments.len() > MAX_ARGUMENTS
        || arguments
            .iter()
            .any(|value| value.len() > MAX_ARGUMENT_BYTES)
    {
        return Err(invalid(
            "argument count or length exceeds the input envelope",
        ));
    }
    let total = arguments.iter().try_fold(0_usize, |sum, argument| {
        sum.checked_add(argument.len())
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
        "Use --help for the exact schema; correct the declared recipe and ordered process without inferring missing inputs.",
    )
}

pub(crate) fn missing(field: &str) -> Refusal {
    Refusal::new(
        RefusalCode::MissingAxis,
        format!("required input {field} is missing"),
        format!("Supply {field} explicitly; use --help for the input schema."),
    )
}

pub(crate) fn refused(error: Refusal) -> CliOutcome {
    CliOutcome {
        output: format!(
            "{{\"schema\":\"fchem.refusal.v1\",\"ok\":false,\"code\":{},\"reason\":{},\"next_actions\":{}}}",
            string(error.code.as_str()),
            string(&error.reason),
            strings(error.next_actions.iter().map(String::as_str)),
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
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(invalid(format!("{flag} count must be a decimal integer")));
    }
    let value = value
        .parse::<usize>()
        .map_err(|_| invalid(format!("{flag} count is too large")))?;
    if !(2..=limit).contains(&value) {
        return Err(invalid(format!("{flag} count must be in 2..={limit}")));
    }
    Ok(value)
}

fn role(value: &str) -> Result<Role> {
    match value {
        "polyol" => Ok(Role::Polyol),
        "isocyanate" => Ok(Role::Isocyanate),
        "extender" => Ok(Role::Extender),
        "crosslinker" => Ok(Role::Crosslinker),
        "catalyst" => Ok(Role::Catalyst),
        "plasticizer" => Ok(Role::Plasticizer),
        "water" => Ok(Role::Water),
        "surfactant" => Ok(Role::Surfactant),
        "solvent" => Ok(Role::Solvent),
        "pcm-capsule" => Ok(Role::PcmCapsule),
        "filler" => Ok(Role::Filler),
        _ => Err(invalid(format!("unknown ingredient role {value:?}"))),
    }
}

pub(crate) fn tier(value: &str) -> Result<SourceTier> {
    match value {
        "T-OPEN" => Ok(SourceTier::OpenRedistributable),
        "T-SHAREALIKE" => Ok(SourceTier::ShareAlikeIsolated),
        "T-FACTS" => Ok(SourceTier::AttributedFactsBounded),
        "T-QUARANTINE" => Ok(SourceTier::QuarantinedNoRedistribute),
        _ => Err(invalid(format!(
            "unknown declared source tier {value:?}; an unknown licence must be declared T-QUARANTINE"
        ))),
    }
}

pub(crate) fn parse(arguments: &[String]) -> Result<(FormulationSpec, ProcessRoute)> {
    let mut slots = BTreeMap::new();
    let mut amounts = BTreeMap::new();
    let mut basis = None;
    let mut references = BTreeSet::new();
    let mut nonvolatile = BTreeMap::new();
    let mut whole_feed = false;
    let mut packages = BTreeSet::new();
    let mut operations = Vec::new();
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
                if nonvolatile
                    .insert(values[0].clone(), q(&values[1])?)
                    .is_some()
                {
                    return Err(invalid(format!(
                        "duplicate nonvolatile declaration for {:?}",
                        values[0]
                    )));
                }
            }
            "--slot" | "--molecule-slot" | "--polymer-slot" | "--pcm-slot" => {
                if slots.len() >= MAX_SLOTS {
                    return Err(invalid("more than 64 recipe slots"));
                }
                let values = take(arguments, &mut cursor, 5, flag)?;
                if slots.contains_key(&values[0]) {
                    return Err(invalid(format!("duplicate recipe slot {:?}", values[0])));
                }
                let ingredient = match flag.as_str() {
                    "--pcm-slot" => {
                        let fraction = take(arguments, &mut cursor, 2, flag)?;
                        let fraction = RationalInterval::new(q(&fraction[0])?, q(&fraction[1])?)?;
                        let core = pcm_component(arguments, &mut cursor)?;
                        let shell = pcm_component(arguments, &mut cursor)?;
                        IngredientRef::pcm_subassembly(core, shell, fraction)?
                    }
                    "--polymer-slot" => polymer_slot(arguments, &mut cursor)?,
                    "--molecule-slot" => molecule(arguments, &mut cursor)?,
                    _ => grade(arguments, &mut cursor)?,
                };
                let slot = Slot::new(ingredient, role(&values[2])?, &values[3], &values[4])?;
                amounts.insert(values[0].clone(), q(&values[1])?);
                slots.insert(values[0].clone(), slot);
            }
            "--whole-feed" => {
                if whole_feed || !packages.is_empty() {
                    return Err(invalid(
                        "--whole-feed must occur once and cannot be combined with --package",
                    ));
                }
                whole_feed = true;
            }
            "--package" => {
                if whole_feed {
                    return Err(invalid("--package cannot be combined with --whole-feed"));
                }
                let value = &take(arguments, &mut cursor, 1, flag)?[0];
                if !packages.insert(value.clone()) {
                    return Err(invalid(format!("duplicate route package {value:?}")));
                }
            }
            "--mix" => {
                let v = take(arguments, &mut cursor, 3, flag)?;
                operations.push(Operation::Mix {
                    stream: v[0].clone(),
                    duration_s: q(&v[1])?,
                    speed_rpm: q(&v[2])?,
                });
            }
            "--apply" => {
                let v = take(arguments, &mut cursor, 2, flag)?;
                operations.push(Operation::Apply {
                    stream: v[0].clone(),
                    wet_thickness_um: q(&v[1])?,
                });
            }
            "--cure" | "--post-cure" => {
                let v = take(arguments, &mut cursor, 4, flag)?;
                let environment = EnvironmentProfile::constant(q(&v[1])?, q(&v[2])?, q(&v[3])?)?;
                operations.push(if flag == "--cure" {
                    Operation::Cure {
                        stream: v[0].clone(),
                        environment,
                    }
                } else {
                    Operation::PostCure {
                        stream: v[0].clone(),
                        environment,
                    }
                });
            }
            "--cure-profile" | "--post-cure-profile" => {
                let v = take(arguments, &mut cursor, 3, flag)?;
                let stream = v[0].clone();
                let interpolation = match v[1].as_str() {
                    "linear" => Interpolation::Linear,
                    "previous" => Interpolation::Previous,
                    _ => return Err(invalid("profile interpolation must be linear or previous")),
                };
                let n = count(&v[2], MAX_PROFILE_KNOTS, flag)?;
                let points = take(arguments, &mut cursor, n * 3, flag)?;
                let knots = points
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .map(|v| {
                        Ok(EnvironmentKnot {
                            time_s: q(&v[0])?,
                            temperature_k: q(&v[1])?,
                            relative_humidity: q(&v[2])?,
                        })
                    })
                    .collect::<Result<Vec<_>>>()?;
                let environment = EnvironmentProfile::new(interpolation, knots)?;
                operations.push(if flag == "--cure-profile" {
                    Operation::Cure {
                        stream,
                        environment,
                    }
                } else {
                    Operation::PostCure {
                        stream,
                        environment,
                    }
                });
            }
            "--foam" => {
                let v = take(arguments, &mut cursor, 3, flag)?;
                operations.push(Operation::Foam {
                    stream: v[0].clone(),
                    duration_s: q(&v[1])?,
                    pressure_pa: q(&v[2])?,
                });
            }
            "--cut" => {
                let v = take(arguments, &mut cursor, 4, flag)?;
                operations.push(Operation::Cut {
                    stream: v[0].clone(),
                    dimensions_mm: [q(&v[1])?, q(&v[2])?, q(&v[3])?],
                });
            }
            "--split" => {
                let v = take(arguments, &mut cursor, 2, flag)?;
                let input = v[0].clone();
                let n = count(&v[1], MAX_SLOTS, flag)?;
                let values = take(arguments, &mut cursor, n * 2, flag)?;
                let mut outputs = BTreeMap::new();
                for pair in values.as_chunks::<2>().0 {
                    if outputs.insert(pair[0].clone(), q(&pair[1])?).is_some() {
                        return Err(invalid(format!("duplicate split output {:?}", pair[0])));
                    }
                }
                operations.push(Operation::Split { input, outputs });
            }
            "--merge" => {
                let v = take(arguments, &mut cursor, 2, flag)?;
                let output = v[0].clone();
                let n = count(&v[1], MAX_SLOTS, flag)?;
                let values = take(arguments, &mut cursor, n, flag)?;
                let inputs: BTreeSet<_> = values.iter().cloned().collect();
                if inputs.len() != n {
                    return Err(invalid("a merge lists an input more than once"));
                }
                operations.push(Operation::Merge { inputs, output });
            }
            "--help" | "-h" => return Err(invalid("--help must be requested by itself")),
            _ => return Err(invalid(format!("unknown option {flag:?}"))),
        }
        if operations.len() > MAX_OPERATIONS {
            return Err(invalid("more than 256 route operations"));
        }
    }
    let basis = basis.ok_or_else(|| missing("--basis mass|fraction|pphp"))?;
    if basis != "pphp" && !references.is_empty() {
        return Err(invalid("--reference is only valid with --basis pphp"));
    }
    let basis = match basis.as_str() {
        "mass" => RecipeBasis::MassGrams,
        "fraction" => RecipeBasis::MassFraction,
        _ => RecipeBasis::Pphp {
            polyol_reference: references,
        },
    };
    if slots.is_empty() {
        return Err(missing("--slot, --molecule-slot or --polymer-slot"));
    }
    if operations.is_empty() {
        return Err(missing("at least one route operation"));
    }
    let mut recipe = FormulationSpec::new(slots, amounts, basis)?;
    if !nonvolatile.is_empty() {
        recipe = recipe.with_solids(nonvolatile)?;
    }
    let route = if whole_feed {
        ProcessRoute::on_feed(operations)?
    } else if packages.is_empty() {
        return Err(missing("--whole-feed or --package NAME"));
    } else {
        ProcessRoute::new(packages, operations)?
    };
    Ok((recipe, route))
}

pub(crate) fn string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for character in value.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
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
            .map(|(key, value)| format!("{}:{}", string(key), string(&value.to_string())))
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn basis_json(basis: &RecipeBasis) -> String {
    match basis {
        RecipeBasis::MassGrams => "{\"kind\":\"mass\",\"unit\":\"g\"}".into(),
        RecipeBasis::MassFraction => "{\"kind\":\"fraction\",\"unit\":\"1\"}".into(),
        RecipeBasis::Pphp { polyol_reference } => format!(
            "{{\"kind\":\"pphp\",\"unit\":\"parts per hundred polyol\",\"polyol_reference\":{}}}",
            strings(polyol_reference.iter().map(String::as_str))
        ),
    }
}

fn scope_json(scope: &BasisScope) -> String {
    match scope {
        BasisScope::Feed => "{\"kind\":\"feed\"}".into(),
        BasisScope::Solids => r#"{"kind":"solids"}"#.into(),
        BasisScope::Package(name) => format!("{{\"kind\":\"package\",\"name\":{}}}", string(name)),
        BasisScope::Stage(name) => format!("{{\"kind\":\"stage\",\"name\":{}}}", string(name)),
    }
}

fn molecule(arguments: &[String], cursor: &mut usize) -> Result<IngredientRef> {
    let structure = &take(arguments, cursor, 1, "molecule")?[0];
    Ok(IngredientRef::Molecule(smiles::parse(structure)?))
}

fn grade(arguments: &[String], cursor: &mut usize) -> Result<IngredientRef> {
    let fields = take(arguments, cursor, 5, "opaque grade")?;
    let spec = SpecRevisionRef::new(&fields[3], &fields[2], tier(&fields[4])?)?;
    IngredientRef::opaque_grade(&fields[0], &fields[1], spec)
}

pub(crate) fn pcm_component(arguments: &[String], cursor: &mut usize) -> Result<IngredientRef> {
    let kind = &take(arguments, cursor, 1, "--pcm-slot component")?[0];
    match kind.as_str() {
        "molecule" => molecule(arguments, cursor),
        "grade" => grade(arguments, cursor),
        "polymer" => polymer_slot(arguments, cursor),
        _ => Err(invalid(format!(
            "unknown PCM component {kind:?}; declare molecule, grade or polymer"
        ))),
    }
}

fn distribution_basis(value: &str) -> Result<DistributionBasis> {
    match value {
        "number" => Ok(DistributionBasis::Number),
        "weight" => Ok(DistributionBasis::Weight),
        _ => Err(Refusal::new(
            RefusalCode::MwdInvalid,
            "unknown polymer distribution basis",
            "Declare number or weight according to the source distribution.",
        )),
    }
}

fn polymer_slot(arguments: &[String], cursor: &mut usize) -> Result<IngredientRef> {
    let header = take(arguments, cursor, 2, "--polymer-slot")?;
    let repeat = smiles::parse_repeat_unit(&header[0])?;
    let moments = if header[1] == "bins" {
        let fields = take(arguments, cursor, 4, "--polymer-slot bins")?;
        let basis = distribution_basis(&fields[0])?;
        let n = fields[3]
            .parse::<usize>()
            .ok()
            .filter(|n| (1..=MAX_MOLAR_MASS_BINS).contains(n))
            .ok_or_else(|| {
                Refusal::new(
                    RefusalCode::MwdInvalid,
                    "invalid molar-mass bin count",
                    format!("Supply an integer between 1 and {MAX_MOLAR_MASS_BINS}."),
                )
            })?;
        let rows = take(arguments, cursor, 2 * n, "--polymer-slot bins")?;
        let bins = rows
            .as_chunks::<2>()
            .0
            .iter()
            .map(|row| {
                Ok(MolarMassBin {
                    molar_mass_g_mol: q(&row[0])?,
                    fraction: q(&row[1])?,
                })
            })
            .collect::<Result<_>>()?;
        MolarMassMoments::from_bins(bins, basis, &fields[1], &fields[2])?
    } else {
        let fields = take(arguments, cursor, 4, "--polymer-slot")?;
        MolarMassMoments::new(
            q(&header[1])?,
            q(&fields[0])?,
            distribution_basis(&fields[1])?,
            &fields[2],
            &fields[3],
        )?
    };
    let ends = match take(arguments, cursor, 1, "--polymer-slot end groups")?[0].as_str() {
        "unknown" => EndGroups::Unknown,
        "pair" => {
            let caps = take(arguments, cursor, 2, "--polymer-slot pair")?;
            EndGroups::UnassignedPair(
                smiles::parse_repeat_unit(&caps[0])?,
                smiles::parse_repeat_unit(&caps[1])?,
            )
        }
        _ => {
            return Err(invalid(
                "polymer end groups must be unknown or pair followed by two one-site PSMILES",
            ));
        }
    };
    Ok(IngredientRef::polymer(PolymerSpec::linear_homopolymer(
        repeat, ends, moments,
    )?))
}

fn polymer_json(spec: &PolymerSpec) -> Result<String> {
    let moments = spec.moments();
    let basis = moments.basis().as_str();
    let ends = match spec.end_groups() {
        EndGroups::Unknown => r#"{"kind":"unknown"}"#.to_owned(),
        EndGroups::UnassignedPair(a, b) => format!(
            r#"{{"kind":"unassigned-pair","psmiles":[{},{}]}}"#,
            string(&smiles::write_repeat_unit(a)),
            string(&smiles::write_repeat_unit(b))
        ),
    };
    let table = match moments.bins() {
        Some(bins) => {
            let rows = bins
                .iter()
                .map(|bin| {
                    format!(
                        r#"{{"molar_mass_g_mol":"{}","fraction":"{}"}}"#,
                        bin.molar_mass_g_mol, bin.fraction
                    )
                })
                .collect::<Vec<_>>()
                .join(",");
            format!(
                r#","distribution":{{"kind":"discrete-point-bins","basis":"{basis}","bins":[{rows}]}}"#
            )
        }
        None => String::new(),
    };
    Ok(format!(
        r#"{{"kind":"polymer","id":{},"architecture":"linear-homopolymer","linkage_orientation":"unassigned","tacticity":"unassigned","repeat_unit":{{"id":{},"psmiles":{}}},"end_groups":{ends},"molar_mass_moments":{{"mn_g_mol":{},"mw_g_mol":{},"dispersity":{},"basis":"{basis}","source":{},"calibration":{}}}{table},"formula":null}}"#,
        string(&spec.id()?.display()),
        string(&spec.repeat_unit().id()?.display()),
        string(&smiles::write_repeat_unit(spec.repeat_unit())),
        string(&moments.mn_g_mol().to_string()),
        string(&moments.mw_g_mol().to_string()),
        string(&moments.dispersity().to_string()),
        string(moments.source()),
        string(moments.calibration()),
    ))
}

pub(crate) fn ingredient_json(ingredient: &IngredientRef) -> Result<String> {
    match ingredient {
        IngredientRef::Polymer(spec) => polymer_json(spec),
        IngredientRef::Molecule(molecule) => Ok(format!(
            r#"{{"kind":"molecule","id":{},"formula":{},"smiles":{},"stereo":"unassigned"}}"#,
            string(&molecule.id()?.display()),
            string(&molecule.formula()?.canonical()),
            string(&smiles::write(molecule)),
        )),
        IngredientRef::OpaqueGrade(grade) => Ok(format!(
            "{{\"kind\":\"opaque-grade\",\"supplier\":{},\"grade\":{},\"composition\":\"unresolved\",\"specification\":{{\"document_blake3\":{},\"revision\":{},\"declared_tier\":{},\"authority\":\"unverified declaration\"}}}}",
            string(grade.supplier()),
            string(grade.grade()),
            string(grade.spec().document_blake3()),
            string(grade.spec().revision()),
            string(grade.spec().tier().as_str()),
        )),
        IngredientRef::PcmSubassembly(pcm) => Ok(format!(
            "{{\"kind\":\"pcm-subassembly\",\"core\":{},\"shell\":{},\"core_mass_fraction\":{{\"lo\":{},\"hi\":{},\"unit\":\"1\"}}}}",
            ingredient_json(pcm.core())?,
            ingredient_json(pcm.shell())?,
            string(&pcm.core_mass_fraction().lo().to_string()),
            string(&pcm.core_mass_fraction().hi().to_string()),
        )),
        _ => Err(invalid(
            "the design JSON schema does not support this ingredient reference variant",
        )),
    }
}

fn profile_json(profile: &EnvironmentProfile) -> String {
    let mode = match profile.interpolation() {
        Interpolation::Linear => "linear",
        Interpolation::Previous => "previous",
    };
    let knots = profile
        .knots()
        .iter()
        .map(|k| {
            format!(
                "{{\"time_s\":{},\"temperature_k\":{},\"relative_humidity\":{}}}",
                string(&k.time_s.to_string()),
                string(&k.temperature_k.to_string()),
                string(&k.relative_humidity.to_string()),
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"interpolation\":{},\"duration_s\":{},\"knots\":[{}]}}",
        string(mode),
        string(&profile.duration_s().to_string()),
        knots
    )
}

fn operation_json(operation: &Operation) -> String {
    match operation {
        Operation::Mix {
            stream,
            duration_s,
            speed_rpm,
        } => format!(
            "{{\"kind\":\"mix\",\"stream\":{},\"duration_s\":{},\"speed_rpm\":{}}}",
            string(stream),
            string(&duration_s.to_string()),
            string(&speed_rpm.to_string())
        ),
        Operation::Apply {
            stream,
            wet_thickness_um,
        } => format!(
            "{{\"kind\":\"apply\",\"stream\":{},\"wet_thickness_um\":{}}}",
            string(stream),
            string(&wet_thickness_um.to_string())
        ),
        Operation::Cure {
            stream,
            environment,
        } => format!(
            "{{\"kind\":\"cure\",\"stream\":{},\"environment\":{}}}",
            string(stream),
            profile_json(environment)
        ),
        Operation::PostCure {
            stream,
            environment,
        } => format!(
            "{{\"kind\":\"post-cure\",\"stream\":{},\"environment\":{}}}",
            string(stream),
            profile_json(environment)
        ),
        Operation::Foam {
            stream,
            duration_s,
            pressure_pa,
        } => format!(
            "{{\"kind\":\"foam\",\"stream\":{},\"duration_s\":{},\"pressure_pa\":{}}}",
            string(stream),
            string(&duration_s.to_string()),
            string(&pressure_pa.to_string())
        ),
        Operation::Cut {
            stream,
            dimensions_mm,
        } => format!(
            "{{\"kind\":\"cut\",\"stream\":{},\"dimensions_mm\":{}}}",
            string(stream),
            strings(
                dimensions_mm
                    .iter()
                    .map(Rational::to_string)
                    .collect::<Vec<_>>()
                    .iter()
                    .map(String::as_str)
            )
        ),
        Operation::Split { input, outputs } => format!(
            "{{\"kind\":\"split\",\"input\":{},\"output_mass_fractions\":{}}}",
            string(input),
            rational_map(outputs)
        ),
        Operation::Merge { inputs, output } => format!(
            "{{\"kind\":\"merge\",\"inputs\":{},\"output\":{}}}",
            strings(inputs.iter().map(String::as_str)),
            string(output)
        ),
    }
}

pub(crate) fn design_json(
    arguments: &[String],
    recipe: &FormulationSpec,
    route: &ProcessRoute,
) -> Result<String> {
    let candidate = CandidateDesign::new(recipe, route)?;
    let formulation_id = candidate.formulation().display();
    let route_id = candidate.route().display();
    let slots = recipe
        .slots()
        .iter()
        .map(|(name, slot)| {
            Ok(format!(
                "{{\"name\":{},\"role\":{},\"package\":{},\"stage\":{},\"ingredient\":{}}}",
                string(name),
                string(slot.role().as_str()),
                string(slot.package()),
                string(slot.stage()),
                ingredient_json(slot.ingredient())?
            ))
        })
        .collect::<Result<Vec<_>>>()?
        .join(",");
    let bases = recipe.bases().iter().map(|(scope, derivation)| format!(
        "{{\"scope\":{},\"source_basis\":{},\"source_amounts\":{},\"total\":{},\"fractions\":{}}}",
        scope_json(scope), basis_json(derivation.source_basis()), rational_map(derivation.source_amounts()), string(&derivation.total().to_string()), rational_map(derivation.simplex().fractions()),
    )).collect::<Vec<_>>().join(",");
    let solids = match recipe.nonvolatile_fractions() {
        Some(fractions) => {
            let share = recipe.bases()[&BasisScope::Solids]
                .total()
                .checked_div(recipe.bases()[&BasisScope::Feed].total())?;
            format!(
                r#","commanded_solids":{{"nonvolatile_mass_fractions":{},"fraction_of_feed":{}}}"#,
                rational_map(fractions),
                string(&share.to_string())
            )
        }
        None => String::new(),
    };
    let binding = match route.input_binding() {
        InputBinding::WholeFeed => "whole-feed",
        InputBinding::Packages => "packages",
    };
    let operations = route
        .operations()
        .iter()
        .map(operation_json)
        .collect::<Vec<_>>()
        .join(",");
    Ok(format!(
        "{{\"schema\":\"fchem.design.v1\",\"ok\":true,\"authority\":\"unadmitted\",\"scope\":\"commanded recipe and process identity\",\"colour\":null,\"grants\":[],\"arguments\":{},\"recipe\":{{\"id\":{},\"entry_basis\":{},\"amounts\":{},\"slots\":[{}],\"bases\":[{}]{solids}}},\"route\":{{\"id\":{},\"input_binding\":{},\"initial_streams\":{},\"operations\":[{}],\"final_streams\":{}}},\"candidate\":{{\"id\":{},\"formulation\":{},\"route\":{},\"architecture\":null}}}}",
        strings(arguments.iter().map(String::as_str)),
        string(&formulation_id),
        basis_json(recipe.entry_basis()),
        rational_map(recipe.amounts()),
        slots,
        bases,
        string(&route_id),
        string(binding),
        strings(route.initial_streams().iter().map(String::as_str)),
        operations,
        strings(route.final_streams().iter().map(String::as_str)),
        string(&candidate.id()?.display()),
        string(&formulation_id),
        string(&route_id),
    ))
}

pub(crate) fn help_json() -> String {
    let flags = [
        "--basis mass|fraction|pphp",
        "--reference SLOT (repeat for the explicit pphp polyol reference, totaling 100)",
        "--slot NAME AMOUNT ROLE PACKAGE STAGE SUPPLIER GRADE REVISION DOC_BLAKE3 TIER",
        "--molecule-slot NAME AMOUNT ROLE PACKAGE STAGE SMILES",
        "--polymer-slot NAME AMOUNT ROLE PACKAGE STAGE REPEAT_PSMILES MN_G_MOL MW_G_MOL number|weight SOURCE CALIBRATION unknown|pair [CAP_PSMILES CAP_PSMILES]",
        "--pcm-slot NAME AMOUNT ROLE PACKAGE STAGE CORE_FRACTION_LOW CORE_FRACTION_HIGH CORE_COMPONENT SHELL_COMPONENT",
        "In --polymer-slot, replace MN_G_MOL MW_G_MOL BASIS SOURCE CALIBRATION with bins BASIS SOURCE CALIBRATION COUNT followed by COUNT pairs of MOLAR_MASS_G_MOL INTEGRATED_FRACTION. Fractions must sum exactly to one. Supply end groups after the pairs.",
        "Each PCM component begins with molecule, grade or polymer, followed by the same ingredient fields as --molecule-slot, --slot or --polymer-slot. Core and shell are ordered; their masses are included in the capsule slot.",
        "Use two attachment sites for the repeat and one per cap. A cap pair has no assigned orientation. Molar-mass moments are declarations over a distribution.",
        "--nonvolatile SLOT FRACTION (optional solids basis; declare every slot, including zeros)",
        "--whole-feed OR --package NAME (repeat package for every declared package)",
        "--mix STREAM DURATION_S RPM",
        "--apply STREAM THICKNESS_UM",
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
        "{{\"schema\":\"fchem.design.help.v1\",\"flags\":{},\"roles\":{},\"source_tiers\":{},\"limits\":{{\"arguments\":{},\"argument_bytes\":{},\"total_argument_bytes\":{},\"slots\":{},\"operations\":{},\"profile_knots\":{}}},\"notes\":{}}}",
        strings(flags.into_iter()),
        strings(
            [
                "polyol",
                "isocyanate",
                "extender",
                "crosslinker",
                "catalyst",
                "plasticizer",
                "water",
                "surfactant",
                "solvent",
                "pcm-capsule",
                "filler"
            ]
            .into_iter()
        ),
        strings(["T-OPEN", "T-SHAREALIKE", "T-FACTS", "T-QUARANTINE"].into_iter()),
        MAX_ARGUMENTS,
        MAX_ARGUMENT_BYTES,
        MAX_TOTAL_ARGUMENT_BYTES,
        MAX_SLOTS,
        MAX_OPERATIONS,
        MAX_PROFILE_KNOTS,
        string(
            "Exit 0 for success/help, 2 for typed refusal. Every output is one JSON line. Numeric inputs are exact integer, decimal or rational strings. RH is a fraction in [0,1]. Operations preserve command order; profile time begins at zero. Document hashes and tiers are unverified declarations, not rights or composition grants. Recipe/route/candidate IDs identify commands, not a feasible manufacturing process or a measured batch. No achieved material property is inferred."
        ),
    )
}
