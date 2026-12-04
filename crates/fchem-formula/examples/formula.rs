#![forbid(unsafe_code)]

//! A bounded JSON interface to formula composition and exact reaction bookkeeping.
//! No result establishes molecular identity, physical feasibility or admission.

use std::process::ExitCode;

use fchem_elements::{Rational, Refusal, RefusalCode, Result};
use fchem_formula::conservation::{ConservationCertificate, MAX_REACTION_TERMS, verify_reaction};
use fchem_formula::{
    BalancedReaction, BalancedTerm, Formula, MAX_BALANCE_CELLS, MAX_BALANCE_OPERATIONS,
    MAX_BALANCE_SPECIES, MAX_FORMULA_BYTES, MAX_GROUP_DEPTH, balance_reaction,
};

const MAX_ARGUMENTS: usize = 1 + 2 * MAX_REACTION_TERMS;
const MAX_TOTAL_ARGUMENT_BYTES: usize = 1_048_576;

/// Kept separate from process I/O so tests exercise the actual CLI implementation.
pub struct CliOutcome {
    pub output: String,
    pub exit_code: u8,
}

fn main() -> ExitCode {
    let outcome = match process_arguments() {
        Ok(args) => execute(&args),
        Err(error) => refused(error),
    };
    println!("{}", outcome.output);
    ExitCode::from(outcome.exit_code)
}

fn process_arguments() -> Result<Vec<String>> {
    let mut args = Vec::new();
    let mut total_bytes = 0;
    for argument in std::env::args_os().skip(1) {
        if args.len() == MAX_ARGUMENTS {
            return Err(invalid("argument count exceeds the bounded input envelope"));
        }
        let argument = argument
            .into_string()
            .map_err(|_| invalid("an argument is not valid Unicode; provide UTF-8 formula text"))?;
        check_argument(&argument, &mut total_bytes)?;
        args.push(argument);
    }
    Ok(args)
}

/// Every result, help response and refusal is exactly one JSON object with no newline.
pub fn execute(args: &[String]) -> CliOutcome {
    match evaluate(args) {
        Ok(output) => CliOutcome {
            output,
            exit_code: 0,
        },
        Err(error) => refused(error),
    }
}

fn evaluate(args: &[String]) -> Result<String> {
    if args.len() > MAX_ARGUMENTS {
        return Err(invalid("argument count exceeds the bounded input envelope"));
    }
    let mut total_bytes = 0;
    for argument in args {
        check_argument(argument, &mut total_bytes)?;
    }
    let Some(first) = args.first() else {
        return Err(invalid(
            "supply one formula, --reaction with coefficient/formula pairs, --balance with declared sides, or --help",
        ));
    };
    match first.as_str() {
        "--help" | "-h" if args.len() == 1 => Ok(help_json()),
        "--help" | "-h" => Err(invalid("--help must be requested by itself")),
        "--balance" => Ok(balance_json(&parse_balance(&args[1..])?)),
        "--reaction" => {
            let pairs = &args[1..];
            if pairs.is_empty() || !pairs.len().is_multiple_of(2) {
                return Err(invalid(
                    "--reaction requires complete COEFFICIENT FORMULA pairs",
                ));
            }
            let mut terms = Vec::with_capacity(pairs.len() / 2);
            for pair in pairs.as_chunks::<2>().0 {
                if pair.iter().any(|value| value.starts_with("--")) {
                    return Err(invalid(
                        "options cannot occur inside --reaction coefficient/formula pairs",
                    ));
                }
                let coefficient: Rational = pair[0].parse()?;
                let formula = Formula::parse(&pair[1])?;
                terms.push((formula, coefficient));
            }
            let certificate = verify_reaction(&terms)?;
            Ok(reaction_json(&certificate))
        }
        flag if flag.starts_with('-') => Err(invalid(format!("unknown option {flag:?}"))),
        _ if args.len() != 1 => Err(invalid(
            "formula mode accepts exactly one complete formula argument",
        )),
        _ => Ok(formula_json(&Formula::parse(first)?)),
    }
}

fn parse_balance(args: &[String]) -> Result<BalancedReaction> {
    let Some(separator) = args.iter().position(|argument| argument == "--to") else {
        return Err(invalid(
            "--balance requires reactant formulas followed by --to and product formulas",
        ));
    };
    if separator == 0 || separator + 1 == args.len() {
        return Err(invalid(
            "--balance requires at least one formula on each side",
        ));
    }
    if args.len() - 1 > MAX_BALANCE_SPECIES {
        return Err(invalid(format!(
            "--balance accepts at most {MAX_BALANCE_SPECIES} total reactant and product formulas"
        )));
    }
    let reactants = &args[..separator];
    let products = &args[separator + 1..];
    if reactants
        .iter()
        .chain(products)
        .any(|argument| argument.starts_with("--"))
    {
        return Err(invalid(
            "--balance accepts exactly one --to separator and no options inside either side",
        ));
    }
    let parse = |side: &[String]| {
        side.iter()
            .map(|text| Formula::parse(text))
            .collect::<Result<Vec<_>>>()
    };
    balance_reaction(&parse(reactants)?, &parse(products)?)
}

fn check_argument(argument: &str, total_bytes: &mut usize) -> Result<()> {
    if argument.len() > MAX_FORMULA_BYTES {
        return Err(invalid("an argument exceeds the 16 KiB input limit"));
    }
    *total_bytes = total_bytes
        .checked_add(argument.len())
        .ok_or_else(|| invalid("total argument length overflow"))?;
    if *total_bytes > MAX_TOTAL_ARGUMENT_BYTES {
        return Err(invalid("total argument bytes exceed the 1 MiB input limit"));
    }
    Ok(())
}

fn invalid(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::FormulaSyntax,
        reason,
        "Use --help; quote each formula as one argument. Supply signed coefficient/formula pairs for --reaction, or reactant formulas --to product formulas for --balance.",
    )
}

fn refused(error: Refusal) -> CliOutcome {
    let actions = error
        .next_actions
        .iter()
        .map(|value| json_string(value))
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

fn formula_json(formula: &Formula) -> String {
    let atoms = formula
        .atoms()
        .iter()
        .map(|(atom, count)| {
            let isotope = atom
                .isotope
                .map_or_else(|| "null".to_owned(), |mass| mass.to_string());
            format!(
                "{{\"symbol\":{},\"isotope\":{},\"count\":{}}}",
                json_string(atom.element.symbol()),
                isotope,
                json_string(&count.to_string()),
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"schema\":\"fchem.formula.v1\",\"ok\":true,\"canonical\":{},\"atoms\":[{}],\"charge\":{},\"scope\":\"composition identity only\",\"authority\":\"unadmitted\",\"colour\":null,\"grants\":[],\"limitations\":[\"Equal composition does not establish equal molecular structure or a physical species identity.\",\"Isotope labels are syntactic; no nuclide existence or mass is inferred.\"]}}",
        json_string(&formula.canonical()),
        atoms,
        json_string(&formula.charge().to_string()),
    )
}

fn reaction_json(certificate: &ConservationCertificate) -> String {
    format!(
        "{{\"schema\":\"fchem.conservation.v1\",\"ok\":true,\"certificate\":{{\"algorithm\":\"BLAKE3\",\"hash\":{}}},\"scope\":\"element and charge conservation only\",\"authority\":\"unadmitted\",\"colour\":null,\"grants\":[],\"limitations\":[\"A bookkeeping certificate does not establish kinetics, thermodynamics, physical feasibility or molecular identity.\",\"Isomers are indistinguishable by composition in this calculation; isotope-bearing reactions are refused.\"]}}",
        json_string(&certificate.identity().to_hex()),
    )
}

fn balance_terms_json(terms: &[BalancedTerm]) -> String {
    terms
        .iter()
        .map(|term| {
            format!(
                "{{\"canonical\":{},\"coefficient\":{}}}",
                json_string(&term.formula().canonical()),
                json_string(&term.coefficient().to_string()),
            )
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn balance_json(balance: &BalancedReaction) -> String {
    let scope = if balance.distinct_isotope_labels() == 0 {
        "element and charge conservation only"
    } else {
        "element, declared isotope-label and charge conservation only"
    };
    format!(
        "{{\"schema\":\"fchem.balance.v1\",\"ok\":true,\"reactants\":[{}],\"products\":[{}],\"distinct_isotope_labels\":{},\"certificate\":{{\"algorithm\":\"BLAKE3\",\"hash\":{}}},\"scope\":{},\"authority\":\"unadmitted\",\"colour\":null,\"grants\":[],\"limitations\":[\"Coefficients are the unique strictly positive primitive integers on the declared sides; ambiguous reactions are refused.\",\"A bookkeeping certificate does not establish kinetics, thermodynamics, physical feasibility or molecular identity.\",\"Isotope labels are conserved as declared; no nuclide existence, isotope mass or physical isotope distribution is inferred.\"]}}",
        balance_terms_json(balance.reactants()),
        balance_terms_json(balance.products()),
        balance.distinct_isotope_labels(),
        json_string(&balance.certificate().identity().to_hex()),
        json_string(scope),
    )
}

fn help_json() -> String {
    format!(
        "{{\"schema\":\"fchem.formula.help.v1\",\"ok\":true,\"usage\":[\"formula FORMULA\",\"formula --reaction COEFFICIENT FORMULA [COEFFICIENT FORMULA ...]\",\"formula --balance REACTANT [REACTANT ...] --to PRODUCT [PRODUCT ...]\",\"formula --help\"],\"examples\":[\"formula 'CuSO4·5H2O'\",\"formula 'SO4-2'\",\"formula --reaction -2 H2 -1 O2 2 H2O\",\"formula --balance H2 O2 --to H2O\",\"formula --balance '[2]H2' O2 --to '[2]H2O'\"],\"rules\":[\"Counts are positive integers. Charge is sign-first: SO4-2 has four oxygens and charge minus two.\",\"Reaction coefficients are exact integers, decimals or fractions. Negative means reactant; positive means product.\",\"Balance mode solves unique strictly positive primitive integer coefficients, preserving the submitted order and sides. It refuses duplicates, unused species and ambiguous balances.\",\"Balance mode preserves explicit isotope labels; manual --reaction retains its ordinary-element-only contract.\",\"No physical or scientific authority is granted. This example is an arithmetic interface, not the planned fchem application.\"],\"limits\":{{\"formula_bytes\":{},\"group_depth\":{},\"reaction_terms\":{},\"balance_species\":{},\"balance_cells\":{},\"balance_operations\":{},\"argument_bytes_total\":{}}},\"exit_codes\":{{\"0\":\"result or help\",\"2\":\"typed refusal\"}}}}",
        MAX_FORMULA_BYTES,
        MAX_GROUP_DEPTH,
        MAX_REACTION_TERMS,
        MAX_BALANCE_SPECIES,
        MAX_BALANCE_CELLS,
        MAX_BALANCE_OPERATIONS,
        MAX_TOTAL_ARGUMENT_BYTES,
    )
}

/// All user-controlled text is encoded as JSON, including text on refusal paths.
fn json_string(value: &str) -> String {
    let mut output = String::with_capacity(value.len() + 2);
    output.push('"');
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            '<' => output.push_str("\\u003c"),
            '>' => output.push_str("\\u003e"),
            '&' => output.push_str("\\u0026"),
            character
                if character.is_control() || character == '\u{2028}' || character == '\u{2029}' =>
            {
                output.push_str(&format!("\\u{:04x}", u32::from(character)));
            }
            character => output.push(character),
        }
    }
    output.push('"');
    output
}
