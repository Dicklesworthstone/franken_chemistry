#![forbid(unsafe_code)]

//! Execute the strict recipe compiler without introducing the gated M1 CLI crate.
//! All calculations remain conditional on the declared inputs and unadmitted.

#[path = "recipe/report.rs"]
mod report;
#[path = "recipe/weighed.rs"]
mod weighed;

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
    if args.iter().any(|arg| arg.len() > 4096) {
        return refused(invalid("a recipe argument exceeds 4096 bytes"));
    }
    if let [mode, recipe, record, options @ ..] = args
        && mode == "weighed"
    {
        let mut options = options;
        let checks = weighed::Checks::take(&mut options);
        let replay_stdin = matches!(options, [flag, path]
            if matches!(flag.as_str(), "--replay-sample" | "--replay-point") && path == "-");
        if (recipe == "-" && record == "-") || (replay_stdin && (recipe == "-" || record == "-")) {
            return refused(invalid("only one input may use standard input"));
        }
        let result = weighed::Selection::parse(options, stdin).and_then(|selection| {
            let recipe_text = read_path(recipe, stdin)?;
            let record_text = read_path(record, stdin)?;
            weighed::report(&recipe_text, &record_text, selection, checks)
        });
        return match result {
            Ok(output) => CliOutcome { output, exit_code: 0 },
            Err(error) => refused(error),
        };
    }
    let [path] = args else {
        return refused(invalid("expected one recipe path, weighed RECIPE RECORD, or --help"));
    };
    if path == "--help" || path == "-h" {
        return CliOutcome { output: report::help(), exit_code: 0 };
    }
    match read_path(path, stdin) {
        Ok(text) => execute_document(&text),
        Err(error) => refused(error),
    }
}

fn read_path(name: &str, stdin: &mut impl Read) -> Result<String, FormulationRefusal> {
    match name {
        "-" => read_document(stdin),
        name if name.starts_with('-') => Err(invalid(format!("unknown recipe option {name:?}"))),
        name => {
            let file = File::open(name).map_err(|error| invalid(format!("cannot open input {name:?}: {error}")))?;
            read_document(file)
        }
    }
}

fn read_document(reader: impl Read) -> Result<String, FormulationRefusal> {
    let mut bytes = Vec::new();
    reader.take((MAX_DOCUMENT_BYTES + 1) as u64).read_to_end(&mut bytes)
        .map_err(|error| invalid(format!("cannot read input: {error}")))?;
    if bytes.len() > MAX_DOCUMENT_BYTES {
        return Err(invalid(format!("input document exceeds {MAX_DOCUMENT_BYTES} bytes")));
    }
    String::from_utf8(bytes).map_err(|error| invalid(format!("input is not UTF-8: {error}")))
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
        "Supply a UTF-8 recipe, optionally with a separate weighing record. Use --help for usage.",
    )
}

fn refused(error: FormulationRefusal) -> CliOutcome {
    CliOutcome {
        output: report::refusal(&error),
        exit_code: 2,
    }
}
