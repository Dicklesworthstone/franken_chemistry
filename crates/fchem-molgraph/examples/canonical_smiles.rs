//! Print a canonical SMILES for each argument.
use fchem_molgraph::{AromaticForm, read_smiles, write_canonical_smiles};
use std::{env, process::ExitCode};

fn main() -> ExitCode {
    let mut inputs = env::args().skip(1).peekable();
    if inputs.peek().is_none() {
        eprintln!("Usage: canonical_smiles SMILES [SMILES ...]");
        return ExitCode::FAILURE;
    }
    for input in inputs {
        let output = read_smiles(&input)
            .map_err(|e| e.to_string())
            .and_then(|m| {
                write_canonical_smiles(&m, AromaticForm::Perceived).map_err(|e| e.to_string())
            });
        match output {
            Ok(output) => println!("{}", output.text),
            Err(reason) => {
                eprintln!("{input:?}: {reason}");
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}
