#![forbid(unsafe_code)]

//! A bounded, dependency-free CLI over the formulation kernel.
//! Example inputs are declared arithmetic assumptions, never physical evidence.

use std::collections::BTreeSet;
use std::process::ExitCode;

use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::{
    AcidConvention, ConversionReceipt, EquivalentInput, EquivalentWeight, InputKind,
    IsocyanateIndex, NcoContent, OhNumber, PolyolInput, PuBalance, PuRecipe, QuantityInput, Unit,
    compile_pu, pu_convention,
};

const MAX_ARGUMENTS: usize = 512;
const MAX_ARGUMENT_BYTES: usize = 2048;

/// Kept separate from process I/O so CLI parsing and JSON are directly testable.
pub struct CliOutcome {
    pub output: String,
    pub exit_code: u8,
}

fn main() -> ExitCode {
    let args: std::result::Result<Vec<_>, _> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string())
        .collect();
    let outcome = match args {
        Ok(args) => execute(&args),
        Err(_) => refused(Refusal::new(
            RefusalCode::CompositionUnclosed,
            "an argument is not valid Unicode",
            "Supply UTF-8 names and exact rational numeric arguments.",
        )),
    };
    println!("{}", outcome.output);
    ExitCode::from(outcome.exit_code)
}

/// Every outcome, including help and refusals, is one JSON line.
pub fn execute(args: &[String]) -> CliOutcome {
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") {
        return CliOutcome {
            output: help_json(),
            exit_code: 0,
        };
    }
    match parse(args).and_then(|recipe| compile_pu(&recipe)) {
        Ok(balance) => CliOutcome {
            output: balance_json(&balance),
            exit_code: 0,
        },
        Err(error) => refused(error),
    }
}

fn refused(error: Refusal) -> CliOutcome {
    let actions = error
        .next_actions
        .iter()
        .map(|s| json_string(s))
        .collect::<Vec<_>>()
        .join(",");
    CliOutcome {
        output: format!(
            "{{\"schema\":\"fchem.refusal.v1\",\"ok\":false,\"code\":{},\"reason\":{},\"next_actions\":[{}]}}",
            json_string(error.code.as_str()),
            json_string(&error.reason),
            actions,
        ),
        exit_code: 2,
    }
}

fn invalid(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::CompositionUnclosed,
        reason,
        "Use --help for the exact argument schema; correct the declared recipe.",
    )
}

fn missing(flag: &str) -> Refusal {
    Refusal::new(
        RefusalCode::MissingAxis,
        format!("required argument {flag} is missing"),
        format!(
            "Supply {flag}; --water must explicitly include moisture or declare zero as a dry assumption."
        ),
    )
}

fn take<'a>(
    args: &'a [String],
    cursor: &mut usize,
    count: usize,
    flag: &str,
) -> Result<&'a [String]> {
    let end = cursor
        .checked_add(count)
        .ok_or_else(|| invalid("argument count overflow"))?;
    let values = args
        .get(*cursor..end)
        .ok_or_else(|| invalid(format!("{flag} requires {count} argument(s)")))?;
    *cursor = end;
    Ok(values)
}

fn q(text: &str) -> Result<Rational> {
    text.parse()
}

fn declared_range(lo: &str, hi: &str, source: &str) -> Result<QuantityInput> {
    QuantityInput::specified(RationalInterval::new(q(lo)?, q(hi)?)?, source)
}

fn parse(args: &[String]) -> Result<PuRecipe> {
    if args.len() > MAX_ARGUMENTS || args.iter().any(|arg| arg.len() > MAX_ARGUMENT_BYTES) {
        return Err(invalid(
            "argument count or length exceeds the bounded CLI input envelope",
        ));
    }
    let mut polyols = Vec::new();
    let mut additional_active_h = Vec::new();
    let mut names = BTreeSet::new();
    let mut water = None;
    let mut nco = None;
    let mut index = None;
    let mut cursor = 0;
    while cursor < args.len() {
        let flag = &args[cursor];
        cursor += 1;
        match flag.as_str() {
            "--polyol" => {
                let values = take(args, &mut cursor, 4, flag)?;
                if !names.insert(values[0].clone()) {
                    return Err(invalid(format!(
                        "duplicate active-hydrogen slot {:?}",
                        values[0]
                    )));
                }
                polyols.push(PolyolInput {
                    name: values[0].clone(),
                    mass_g: q(&values[1])?,
                    oh_number: OhNumber::new(declared_range(
                        &values[2],
                        &values[3],
                        "CLI OH-number bounds declared by user; not a source-verified datasheet",
                    )?)?,
                });
            }
            "--equivalent" => {
                let values = take(args, &mut cursor, 4, flag)?;
                if !names.insert(values[0].clone()) {
                    return Err(invalid(format!(
                        "duplicate active-hydrogen slot {:?}",
                        values[0]
                    )));
                }
                additional_active_h.push(EquivalentInput {
                    name: values[0].clone(),
                    mass_g: q(&values[1])?,
                    equivalent_weight: EquivalentWeight::new(declared_range(
                        &values[2], &values[3],
                        "CLI active-H equivalent-weight bounds declared by user; sites must not also be entered as OH",
                    )?)?,
                });
            }
            "--water" => {
                if water.is_some() {
                    return Err(invalid("--water may occur only once"));
                }
                let values = take(args, &mut cursor, 1, flag)?;
                water = Some(QuantityInput::command(q(&values[0])?));
            }
            "--nco" => {
                if nco.is_some() {
                    return Err(invalid("--nco may occur only once"));
                }
                let values = take(args, &mut cursor, 2, flag)?;
                nco = Some(NcoContent::new(declared_range(
                    &values[0],
                    &values[1],
                    "CLI NCO mass-percent bounds declared by user; not a source-verified datasheet",
                )?)?);
            }
            "--index" => {
                if index.is_some() {
                    return Err(invalid("--index may occur only once"));
                }
                let values = take(args, &mut cursor, 1, flag)?;
                index = Some(IsocyanateIndex::new(q(&values[0])?)?);
            }
            "--help" | "-h" => return Err(invalid("--help must be requested by itself")),
            _ => return Err(invalid(format!("unknown option {flag:?}"))),
        }
    }
    Ok(PuRecipe {
        polyols,
        additional_active_h,
        acids: Vec::new(),
        acid_convention: AcidConvention::ExcludeDeclared,
        water_g: Some(water.ok_or_else(|| missing("--water MASS_G"))?),
        nco_content: nco.ok_or_else(|| missing("--nco LOW_PCT HIGH_PCT"))?,
        target_index: index.ok_or_else(|| missing("--index INDEX"))?,
    })
}

/// Escape all user-controlled text; numeric endpoints are JSON strings as well.
fn json_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if ch.is_control() || ch == '\u{2028}' || ch == '\u{2029}' => {
                out.push_str(&format!("\\u{:04x}", u32::from(ch)))
            }
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

fn unit(unit: Unit) -> &'static str {
    match unit {
        Unit::Grams => "g",
        Unit::MilligramsKohPerGram => "mg KOH/g",
        Unit::MassPercent => "mass %",
        Unit::GramsPerEquivalent => "g/eq",
        Unit::Equivalents => "eq",
        Unit::Index => "index",
    }
}

pub(crate) fn origin(kind: InputKind) -> &'static str {
    match kind {
        InputKind::Command => "command",
        InputKind::Specification => "user-declared specification",
        InputKind::Measurement => "measurement",
        InputKind::Illustrative => "illustrative",
        InputKind::Derived => "derived calculation",
    }
}

pub(crate) fn quantity(bounds: RationalInterval, unit_name: &str) -> String {
    format!(
        "{{\"lo\":{},\"hi\":{},\"unit\":{}}}",
        json_string(&bounds.lo().to_string()),
        json_string(&bounds.hi().to_string()),
        json_string(unit_name)
    )
}

fn convention_json() -> String {
    let c = pu_convention();
    format!(
        "{{\"id\":{},\"blake3\":{},\"source\":{},\"applicability\":{},\"status\":{}}}",
        json_string(c.id),
        json_string(&c.content_blake3),
        json_string(c.source),
        json_string(c.applicability),
        json_string(c.status)
    )
}

pub(crate) fn receipt_json(receipt: &ConversionReceipt) -> String {
    let inputs = receipt
        .inputs
        .iter()
        .map(|input| {
            format!(
                "{{\"name\":{},\"quantity\":{},\"origin\":{},\"source\":{}}}",
                json_string(&input.name),
                quantity(input.value.bounds(), unit(input.unit)),
                json_string(origin(input.value.kind())),
                json_string(input.value.source())
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"operation\":{},\"authority\":\"unadmitted\",\"convention\":{},\"inputs\":[{}],\"output\":{}}}",
        json_string(receipt.operation),
        convention_json(),
        inputs,
        quantity(receipt.output, unit(receipt.output_unit))
    )
}

fn balance_json(balance: &PuBalance) -> String {
    let quantities = [
        ("hydroxyl_equivalents", balance.hydroxyl_equivalents, "eq"),
        ("water_equivalents", balance.water_equivalents, "eq"),
        (
            "additional_equivalents",
            balance.additional_equivalents,
            "eq",
        ),
        ("acid_equivalents", balance.acid_equivalents, "eq"),
        (
            "total_active_h_equivalents",
            balance.total_active_h_equivalents,
            "eq",
        ),
        (
            "required_nco_equivalents",
            balance.required_nco_equivalents,
            "eq",
        ),
        (
            "nco_equivalent_weight",
            balance.nco_equivalent_weight,
            "g/eq",
        ),
        (
            "required_isocyanate_mass",
            balance.required_isocyanate_mass_g,
            "g",
        ),
    ]
    .into_iter()
    .map(|(name, bounds, unit)| format!("{}:{}", json_string(name), quantity(bounds, unit)))
    .collect::<Vec<_>>()
    .join(",");
    let receipts = balance
        .receipts
        .iter()
        .map(receipt_json)
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"schema\":\"fchem.pu.balance.v1\",\"ok\":true,\"scope\":\"conditional arithmetic\",\"authority\":\"unadmitted\",\"origin\":\"computed\",\"basis\":\"commanded grams; pphp evaluated on a 100 g polyol batch\",\"acid_convention\":\"excluded_declared\",\"water_accounting\":\"explicitly_declared\",\"convention\":{},\"quantities\":{{{}}},\"receipts\":[{}]}}",
        convention_json(),
        quantities,
        receipts
    )
}

fn help_json() -> String {
    let lines = [
        "cargo run -p fchem-formulation --example pu -- [OPTIONS]",
        "--polyol NAME MASS_G OH_LOW OH_HIGH   Repeat for each polyol.",
        "--equivalent NAME MASS_G EW_LOW EW_HIGH   Repeat for other active H (g/eq); do not double-count sites.",
        "--water MASS_G   Required once: total participating water including moisture. Zero is an explicit dry assumption.",
        "--nco LOW_PCT HIGH_PCT   Required once: NCO content as mass percent in (0, 100].",
        "--index INDEX   Required once: commanded index; 100 is stoichiometric.",
        "Exact decimals and integer fractions are accepted, for example 0.06 and 5257/150. Ranges retain both endpoints.",
        "Amounts are commanded grams. pphp inputs are numerically grams on a 100 g polyol reference batch.",
        "Acid sites are excluded by this example's declared convention. No laboratory evidence, admission, or physical performance claim is produced.",
        "Output: one JSON line. Exit 0 for success/help; exit 2 for a typed refusal.",
        "Example: --polyol diol 70 108 116 --polyol triol 10 320 340 --water 0.06 --nco 21.5 22.1 --index 105",
    ];
    format!(
        "{{\"schema\":\"fchem.pu.help.v1\",\"usage\":[{}]}}",
        lines
            .iter()
            .map(|line| json_string(line))
            .collect::<Vec<_>>()
            .join(",")
    )
}
