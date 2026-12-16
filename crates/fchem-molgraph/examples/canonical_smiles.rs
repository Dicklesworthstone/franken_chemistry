//! Print a canonical SMILES for each argument.
use fchem_molgraph::{AromaticForm, read_smiles, write_canonical_smiles};
use std::{env, process::ExitCode};

/// The single-input CLI operation. Preserve the library's typed diagnostic.
pub fn canonicalize(input: &str) -> Result<String, String> {
    let molecule = read_smiles(input).map_err(|e| e.to_string())?;
    write_canonical_smiles(&molecule, AromaticForm::Perceived)
        .map(|output| output.text)
        .map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    let mut inputs = env::args().skip(1).peekable();
    if inputs.peek().is_none() {
        eprintln!("Usage: canonical_smiles SMILES [SMILES ...]");
        return ExitCode::FAILURE;
    }
    for input in inputs {
        match canonicalize(&input) {
            Ok(output) => println!("{output}"),
            Err(reason) => {
                eprintln!("{input:?}: {reason}");
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}
