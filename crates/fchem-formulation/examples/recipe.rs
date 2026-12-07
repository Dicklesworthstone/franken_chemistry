#![forbid(unsafe_code)]

//! Execute the strict recipe compiler without introducing the gated M1 CLI crate.
//! All calculations remain conditional on the declared inputs and unadmitted.

#[path = "recipe/report.rs"]
mod report;

use std::fs::File;
use std::io::{self, Read};
use std::process::ExitCode;

use fchem_elements::RefusalCode;
use fchem_formulation::recipe::toml::MAX_DOCUMENT_BYTES;
use fchem_formulation::{FormulationCode, FormulationRefusal, RecipeDecl};

pub struct CliOutcome {
    pub output: String,
    pub exit_code: u8,
}

fn main() -> ExitCode {
    let args: Result<Vec<_>, _> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string())
        .collect();
    let outcome = match args {
        Ok(args) => execute(&args, &mut io::stdin().lock()),
        Err(_) => refused(invalid("a recipe argument is not valid UTF-8")),
    };
    println!("{}", outcome.output);
    ExitCode::from(outcome.exit_code)
}

/// Read one bounded file or standard-input document. Help does not consume input.
pub fn execute(args: &[String], stdin: &mut impl Read) -> CliOutcome {
    if args.len() != 1 || args[0].len() > 4096 {
        return refused(invalid(
            "expected one recipe path, `-` for stdin, or --help",
        ));
    }
    match args[0].as_str() {
        "--help" | "-h" => CliOutcome {
            output: report::help(),
            exit_code: 0,
        },
        "-" => read_document(stdin),
        name if name.starts_with('-') => {
            refused(invalid(format!("unknown recipe option {name:?}")))
        }
        name => match File::open(name) {
            Ok(file) => read_document(file),
            Err(error) => refused(invalid(format!("cannot open recipe {name:?}: {error}"))),
        },
    }
}

fn read_document(reader: impl Read) -> CliOutcome {
    let mut bytes = Vec::new();
    // Bound the read itself, not just the parser: a large file or stream cannot
    // allocate unbounded memory before MAX_DOCUMENT_BYTES is checked.
    if let Err(error) = reader
        .take((MAX_DOCUMENT_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
    {
        return refused(invalid(format!("cannot read recipe: {error}")));
    }
    if bytes.len() > MAX_DOCUMENT_BYTES {
        return refused(invalid(format!(
            "recipe document exceeds {MAX_DOCUMENT_BYTES} bytes"
        )));
    }
    match std::str::from_utf8(&bytes) {
        Ok(text) => execute_document(text),
        Err(error) => refused(invalid(format!("recipe is not UTF-8: {error}"))),
    }
}

/// Compile exactly the same document accepted by the public recipe API.
pub fn execute_document(text: &str) -> CliOutcome {
    let declared = match RecipeDecl::from_toml(text) {
        Ok(declared) => declared,
        Err(error) => return refused(error),
    };
    match declared.compile() {
        Ok(compiled) => CliOutcome {
            output: report::compiled(text, &declared, &compiled),
            exit_code: 0,
        },
        Err(error) => refused(error),
    }
}

fn invalid(reason: impl Into<String>) -> FormulationRefusal {
    FormulationRefusal::new(
        FormulationCode::Core(RefusalCode::CompositionUnclosed),
        reason,
        "Supply one UTF-8 fchem.recipe.v1 file (at most 256 KiB), or `-` for standard input; use --help for usage.",
    )
}

fn refused(error: FormulationRefusal) -> CliOutcome {
    CliOutcome {
        output: report::refusal(&error),
        exit_code: 2,
    }
}
