#![forbid(unsafe_code)]

//! One JSON-line response for the bounded fixed-bond connectivity identity slice.

use fchem_elements::{Refusal, RefusalCode, Result};
use fchem_molgraph::{MAX_ATOMS, smiles};
use std::process::ExitCode;

fn quoted(value: &str) -> String {
    let mut text = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => text.push_str("\\\""),
            '\\' => text.push_str("\\\\"),
            c if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') => {
                text.push_str(&format!("\\u{:04x}", u32::from(c)));
            }
            c => text.push(c),
        }
    }
    text.push('"');
    text
}

fn arguments_error() -> Refusal {
    Refusal::new(
        RefusalCode::SmilesSyntax,
        "expected one SMILES argument",
        "Pass one quoted SMILES, --repeat-unit followed by one PSMILES, or --help.",
    )
}

fn run() -> Result<String> {
    let mut args = std::env::args_os().skip(1);
    let input = args.next().ok_or_else(arguments_error)?;
    let repeat = input == "--repeat-unit";
    let input = if repeat {
        args.next().ok_or_else(arguments_error)?
    } else {
        input
    };
    if args.next().is_some() {
        return Err(arguments_error());
    }
    if !repeat && (input == "--help" || input == "-h") {
        return Ok(format!(
            r#"{{"schema":"fchem.smiles.help.v1","ok":true,"usage":"smiles SMILES | smiles --repeat-unit PSMILES","scope":"aliphatic closed-shell H/C/N/O/F/Cl/Br/I subset with bounded rings, unperceived aromaticity and unspecified stereochemistry","input_bytes_max":{},"input_atoms_max":{MAX_ATOMS}}}"#,
            smiles::MAX_SMILES_BYTES
        ));
    }
    let input = input.to_str().ok_or_else(|| {
        Refusal::new(
            RefusalCode::SmilesSyntax,
            "SMILES is not UTF-8",
            "Use ASCII SMILES tokens.",
        )
    })?;
    if repeat {
        let unit = smiles::parse_repeat_unit(input)?;
        let id = unit.id()?;
        let psmiles = smiles::write_repeat_unit(&unit);
        let ports = unit.sites().len();
        return Ok(format!(
            r#"{{"schema":"fchem.repeat-unit.v1","ok":true,"repeat_unit_id":"{id}","plain_psmiles":"{psmiles}","attachment_sites":{ports},"stereochemistry":"unassigned","authority":"unadmitted","colour":null,"grants":[]}}"#,
        ));
    }
    let molecule = smiles::parse(input)?;
    let id = molecule.id()?;
    let plain_smiles = smiles::write(&molecule);
    let atoms = molecule
        .atoms()
        .iter()
        .map(|atom| {
            let isotope = atom
                .isotope
                .map_or_else(|| "null".into(), |n| n.to_string());
            format!(
                r#"{{"element":"{}","isotope":{isotope},"charge":{},"hydrogens":{}}}"#,
                atom.element.symbol(),
                atom.charge,
                atom.hydrogens
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let bonds = molecule
        .bonds()
        .iter()
        .map(|bond| {
            format!(
                r#"{{"a":{},"b":{},"order":{}}}"#,
                bond.a, bond.b, bond.order as u8
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    Ok(format!(
        r#"{{"schema":"fchem.smiles.v1","ok":true,"molecule_id":"{id}","plain_smiles":"{plain_smiles}","atoms":[{atoms}],"bonds":[{bonds}],"scope":"fixed-bond connectivity identity","stereochemistry":"unassigned","authority":"unadmitted","colour":null,"grants":[]}}"#,
    ))
}

fn main() -> ExitCode {
    match run() {
        Ok(line) => {
            println!("{line}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            let actions = error
                .next_actions
                .iter()
                .map(|a| quoted(a))
                .collect::<Vec<_>>()
                .join(",");
            println!(
                r#"{{"schema":"fchem.refusal.v1","ok":false,"code":"{}","reason":{},"next_actions":[{actions}]}}"#,
                error.code,
                quoted(&error.reason)
            );
            ExitCode::from(2)
        }
    }
}
