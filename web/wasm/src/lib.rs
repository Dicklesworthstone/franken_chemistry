//! The frankenchemistry.com figures' bridge to FrankenChemistry's own Rust, compiled to `wasm32-unknown-unknown`.
//!
//! Nothing here re-implements chemistry. Three of the four entry points include the repository's command-line
//! examples **unchanged** (`#[path]` modules) and call the same `execute` functions their tests call, so a figure
//! receives byte for byte the JSON line the CLI prints for the same arguments:
//! - `fc_formula`: `cargo run -p fchem-formula --example formula -- <args>`;
//! - `fc_pu`: `cargo run -p fchem-formulation --example pu -- <args>`;
//! - `fc_recipe`: `cargo run -p fchem-formulation --example recipe -- -` with the TOML document on standard input.
//!
//! The fourth, `fc_smiles`, reads one SMILES string with `fchem_molgraph::read_smiles` and reports the canonical
//! SMILES, the canonical `MoleculeId` and the exact formula, or the typed refusal. A refusal is never repaired.
//!
//! **Calling convention.** No wasm-bindgen and no external crates. `fc_input(len)` sizes the input buffer and returns
//! its address; the page writes UTF-8 there (for `fc_formula` and `fc_pu`, the arguments joined by U+001F). The call
//! returns the CLI's exit status (0 on success, 2 on a typed refusal) and leaves its one JSON line in the output
//! buffer, read through `fc_output_ptr` and `fc_output_len`. The page copies it out at once, since a later call may
//! grow memory.

#![deny(unsafe_code)]

use std::sync::{Mutex, MutexGuard, PoisonError};

#[allow(dead_code, unused_imports, clippy::all)]
#[path = "../../../crates/fchem-formula/examples/formula.rs"]
mod formula_cli;

#[allow(dead_code, unused_imports, clippy::all)]
#[path = "../../../crates/fchem-formulation/examples/pu.rs"]
mod pu_cli;

#[allow(dead_code, unused_imports, clippy::all)]
#[path = "../../../crates/fchem-formulation/examples/recipe.rs"]
mod recipe_cli;

/// Separates arguments in the input buffer. It cannot appear in a formula, a number or a flag.
pub const ARG_SEPARATOR: char = '\u{1f}';

static INPUT: Mutex<Vec<u8>> = Mutex::new(Vec::new());
static OUTPUT: Mutex<String> = Mutex::new(String::new());

/// The buffers are only ever touched from one thread; a poisoned lock (impossible with `panic = "abort"`) is used
/// as is rather than turned into a panic.
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn input_buffer(len: usize) -> usize {
    let mut buf = lock(&INPUT);
    buf.clear();
    buf.resize(len, 0);
    buf.as_mut_ptr() as usize
}

/// The input as text. Invalid UTF-8 becomes a refusal-shaped line rather than a panic.
fn take_text() -> Result<String, String> {
    let bytes = std::mem::take(&mut *lock(&INPUT));
    String::from_utf8(bytes).map_err(|_| "the input is not valid UTF-8".to_string())
}

fn split_args(text: &str) -> Vec<String> {
    if text.is_empty() { Vec::new() } else { text.split(ARG_SEPARATOR).map(str::to_string).collect() }
}

fn finish(output: String, status: u8) -> i32 {
    *lock(&OUTPUT) = output;
    i32::from(status)
}

fn bridge_refusal(reason: &str) -> i32 {
    finish(format!("{{\"schema\":\"fchem.refusal.v1\",\"ok\":false,\"reason\":{}}}", json_string(reason)), 2)
}

/// `formula` with the given arguments, as the CLI runs it.
pub fn formula(args: &[String]) -> (String, u8) {
    let outcome = formula_cli::execute(args);
    (outcome.output, outcome.exit_code)
}

/// `pu` with the given arguments, as the CLI runs it.
pub fn pu(args: &[String]) -> (String, u8) {
    let outcome = pu_cli::execute(args);
    (outcome.output, outcome.exit_code)
}

/// `recipe -` with the document on standard input, as the CLI runs it.
pub fn recipe(document: &str) -> (String, u8) {
    let outcome = recipe_cli::execute(&["-".to_string()], &mut document.as_bytes());
    (outcome.output, outcome.exit_code)
}

/// One SMILES string: canonical form, identity and exact formula, or the typed refusal.
pub fn smiles(text: &str) -> (String, u8) {
    use fchem_molgraph::{AromaticForm, read_smiles, write_canonical_smiles};
    let refused = |r: fchem_molgraph::Refusal| {
        let actions: Vec<String> = r.next_actions.iter().map(|a| json_string(a)).collect();
        (
            format!(
                "{{\"schema\":\"fchem.refusal.v1\",\"ok\":false,\"code\":{},\"reason\":{},\"offset\":{},\"next_actions\":[{}]}}",
                json_string(&r.code.to_string()),
                json_string(&r.reason),
                r.offset.map_or_else(|| "null".to_string(), |o| o.to_string()),
                actions.join(",")
            ),
            2,
        )
    };
    let molecule = match read_smiles(text) {
        Ok(m) => m,
        Err(r) => return refused(r),
    };
    let canonical = match write_canonical_smiles(&molecule, AromaticForm::Perceived) {
        Ok(c) => c.text,
        Err(e) => {
            let reason = json_string(&format!("the graph was read but has no canonical SMILES: {e}"));
            return (format!("{{\"schema\":\"fchem.refusal.v1\",\"ok\":false,\"code\":null,\"reason\":{reason}}}"), 2);
        }
    };
    let id = match molecule.id() {
        Ok(id) => id.to_string(),
        Err(r) => return refused(r),
    };
    let formula = match molecule.formula() {
        Ok(f) => json_string(&f.canonical()),
        Err(_) => "null".to_string(),
    };
    (
        format!(
            "{{\"schema\":\"fchem.smiles.v1\",\"ok\":true,\"input\":{},\"canonical\":{},\"molecule_id\":{},\"formula\":{},\"heavy_atoms\":{},\"rings\":{},\"admission\":\"unadmitted\"}}",
            json_string(text),
            json_string(&canonical),
            json_string(&id),
            formula,
            molecule.graph().heavy_atom_count(),
            molecule.rings().cyclomatic_number()
        ),
        0,
    )
}

fn json_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn run(call: impl FnOnce(String) -> (String, u8)) -> i32 {
    match take_text() {
        Ok(text) => {
            let (output, status) = call(text);
            finish(output, status)
        }
        Err(reason) => bridge_refusal(&reason),
    }
}

/// The thin, named entry points. `#[unsafe(no_mangle)]` counts as unsafe code; there is no `unsafe` block here.
#[allow(unsafe_code)]
mod exports {
    use super::*;

    #[unsafe(no_mangle)]
    pub extern "C" fn fc_input(len: usize) -> usize {
        input_buffer(len)
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn fc_formula() -> i32 {
        run(|text| formula(&split_args(&text)))
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn fc_pu() -> i32 {
        run(|text| pu(&split_args(&text)))
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn fc_recipe() -> i32 {
        run(|text| recipe(&text))
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn fc_smiles() -> i32 {
        run(|text| smiles(text.trim()))
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn fc_output_ptr() -> usize {
        lock(&OUTPUT).as_ptr() as usize
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn fc_output_len() -> usize {
        lock(&OUTPUT).len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn formula_matches_the_documented_cli_output() {
        let (out, status) = formula(&args(&["CuSO4·5H2O"]));
        assert_eq!(status, 0, "{out}");
        assert!(out.contains("H10O9SCu"), "{out}");
    }

    #[test]
    fn unbalanced_reaction_is_refused() {
        let (out, status) = formula(&args(&["--reaction", "-1", "H2", "-1", "O2", "1", "H2O"]));
        assert_eq!(status, 2, "{out}");
        assert!(out.contains("FCHEM-ID-COMPOSITION-UNCLOSED"), "{out}");
    }

    #[test]
    fn smiles_valence_error_is_refused_not_repaired() {
        let (out, status) = smiles("C(C)(C)(C)(C)C");
        assert_eq!(status, 2, "{out}");
        let (ok, status) = smiles("OCCO");
        assert_eq!(status, 0, "{ok}");
        assert!(ok.contains("\"formula\""), "{ok}");
    }
}
