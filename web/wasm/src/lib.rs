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
//! SMILES, the canonical `MoleculeId`, the exact formula and the graph itself (atoms, one Kekulé assignment of the
//! bonds, ring membership and each stereo element's tri-state), or the typed refusal. A refusal is never repaired.
//!
//! The fifth, `fc_mwd`, builds an `fchem_polymer::Mwd` from a tabulated GPC trace and reports its exact Mn, Mw and
//! dispersity as rationals, or the typed refusal.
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

mod more;
mod weighing;
#[cfg(test)]
mod edges;
pub use more::{admit, history};
pub use weighing::weighed;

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
    use fchem_molgraph::{AromaticForm, WriteError, read_smiles, write_canonical_smiles};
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
        Err(WriteError::Canonicalization(r) | WriteError::Kekule(r)) => return refused(r),
        Err(e) => {
            let reason = json_string(&format!("the graph was read but has no canonical SMILES: {e}"));
            return (
                format!("{{\"schema\":\"fchem.refusal.v1\",\"ok\":false,\"code\":\"FCHEM-IO-BRIDGE\",\"reason\":{reason},\"next_actions\":[\"Check the graph and stereochemistry against the supported SMILES subset.\"]}}"),
                2,
            );
        }
    };
    let id = match molecule.id() {
        Ok(id) => id.to_string(),
        Err(r) => return refused(r),
    };
    let (formula, molar_mass) = match molecule.formula() {
        Ok(f) => (json_string(&f.canonical()), more::molar_mass_json(&f.canonical())),
        Err(_) => ("null".to_string(), "null".to_string()),
    };
    let stereo = match molecule.stereo_elements() {
        Ok(list) => list,
        Err(r) => return refused(r),
    };
    (
        format!(
            "{{\"schema\":\"fchem.smiles.v1\",\"ok\":true,\"input\":{},\"canonical\":{},\"molecule_id\":{},\"formula\":{},\"molar_mass\":{},\"heavy_atoms\":{},\"rings\":{},\"admission\":\"unadmitted\",{}}}",
            json_string(text),
            json_string(&canonical),
            json_string(&id),
            formula,
            molar_mass,
            molecule.graph().heavy_atom_count(),
            molecule.rings().cyclomatic_number(),
            graph_json(&molecule, &stereo)
        ),
        0,
    )
}

/// The graph for drawing: atoms, bonds (Kekulé orders where the aromatic system has one) and stereo tri-states.
/// Indices are the input's vertex order, so the drawing follows what was typed.
fn graph_json(molecule: &fchem_molgraph::Molecule, stereo: &[fchem_molgraph::StereoAssignment]) -> String {
    use fchem_molgraph::{BondOrder, StereoElement, StereoState, Vertex};
    let graph = molecule.graph();
    let rings = molecule.rings();
    let atoms: Vec<String> = graph
        .vertices()
        .iter()
        .enumerate()
        .map(|(i, vertex)| match vertex {
            Vertex::Atom(atom) => format!(
                "{{\"el\":{},\"h\":{},\"q\":{},\"iso\":{},\"ring\":{}}}",
                json_string(atom.symbol()),
                atom.hydrogens,
                atom.charge,
                atom.isotope().map_or_else(|| "null".to_string(), |m| m.to_string()),
                rings.is_ring_atom(i)
            ),
            Vertex::AttachmentSite => format!("{{\"el\":\"*\",\"h\":0,\"q\":0,\"iso\":null,\"ring\":{}}}", rings.is_ring_atom(i)),
        })
        .collect();
    let kekule = molecule.kekule_graph().ok();
    let bonds: Vec<String> = graph
        .bonds()
        .iter()
        .enumerate()
        .map(|(i, bond)| {
            let drawn = kekule.as_ref().and_then(|k| k.bond_order(bond.a, bond.b)).unwrap_or(bond.order);
            let order = match drawn {
                BondOrder::Single => 1,
                BondOrder::Double => 2,
                BondOrder::Triple => 3,
                BondOrder::Quadruple => 4,
                BondOrder::Aromatic => 5,
            };
            format!(
                "{{\"a\":{},\"b\":{},\"o\":{},\"aromatic\":{},\"ring\":{}}}",
                bond.a,
                bond.b,
                order,
                bond.order == BondOrder::Aromatic,
                rings.is_ring_bond(i)
            )
        })
        .collect();
    let elements: Vec<String> = stereo
        .iter()
        .filter(|s| s.state != StereoState::NotStereogenic)
        .map(|s| {
            let state = if s.state == StereoState::Specified { "specified" } else { "unspecified" };
            match s.element {
                StereoElement::Tetrahedral { center } => {
                    format!("{{\"kind\":\"tetrahedral\",\"atoms\":[{center}],\"state\":\"{state}\"}}")
                }
                StereoElement::DoubleBond { begin, end } => {
                    format!("{{\"kind\":\"double-bond\",\"atoms\":[{begin},{end}],\"state\":\"{state}\"}}")
                }
            }
        })
        .collect();
    format!(
        "\"ring_sizes\":[{}],\"atoms\":[{}],\"bonds\":[{}],\"stereo\":[{}]",
        rings.ring_sizes().iter().map(ToString::to_string).collect::<Vec<_>>().join(","),
        atoms.join(","),
        bonds.join(","),
        elements.join(",")
    )
}

/// A GPC trace as text: the basis (`number` or `weight`) on the first line, the calibration standard on the second,
/// then one `molar_mass amount` pair per line, each an integer or a decimal. Returns exact Mn, Mw and Đ.
pub fn mwd(text: &str) -> (String, u8) {
    use fchem_polymer::{CalibrationBasis, GpcTrace, Mwd, MwdBasis, MwdForm};
    let refused = |code: &str, reason: &str, actions: &[String]| {
        let actions: Vec<String> = actions.iter().map(|a| json_string(a)).collect();
        (
            format!(
                "{{\"schema\":\"fchem.refusal.v1\",\"ok\":false,\"code\":{},\"reason\":{},\"next_actions\":[{}]}}",
                json_string(code),
                json_string(reason),
                actions.join(",")
            ),
            2,
        )
    };
    let from_polymer = |r: fchem_polymer::Refusal| refused(r.code.as_str(), &r.reason, &r.next_actions);
    // The first two lines are positional: a blank calibration line stays blank and is refused, not skipped.
    let mut lines = text.lines().map(str::trim);
    let basis = match lines.next() {
        Some("number") => MwdBasis::Number,
        Some("weight") => MwdBasis::Weight,
        _ => {
            return refused(
                "FCHEM-IO-MWD-INVALID",
                "the trace does not state its basis (number or weight fractions)",
                &["State whether the amounts are number fractions or weight fractions.".to_string()],
            );
        }
    };
    let calibration = lines.next().unwrap_or("").to_string();
    // Without its standard, the first slice would sit on this line and silently leave the averages.
    if !calibration.is_empty() && (calibration.split_whitespace().all(numeric_token) || calibration.chars().any(char::is_control)) {
        return refused(
            "FCHEM-IO-MWD-INVALID",
            "line 2 needs a calibration standard before the first slice",
            &["Name the standard (for example, polystyrene) on its own line after number or weight.".to_string()],
        );
    }
    let mut points = Vec::new();
    for line in lines.filter(|l| !l.is_empty()) {
        let mut parts = line.split_whitespace();
        let (Some(m), Some(a), None) = (parts.next(), parts.next(), parts.next()) else {
            return refused("FCHEM-IO-MWD-INVALID", &format!("the slice {line:?} is not one molar mass and one amount"), &[]);
        };
        match (decimal(m), decimal(a)) {
            (Some(m), Some(a)) => points.push((m, a)),
            _ => return refused("FCHEM-IO-MWD-INVALID", &format!("the slice {line:?} is not two exact decimals"), &[]),
        }
    }
    let trace = match GpcTrace::new(points) {
        Ok(t) => t,
        Err(r) => return from_polymer(r),
    };
    let slices = trace.points().count();
    let mwd = match Mwd::new(basis, MwdForm::Tabulated { trace, calibration: CalibrationBasis::Conventional(calibration.clone()) }) {
        Ok(m) => m,
        Err(r) => return from_polymer(r),
    };
    let pair = |i: fchem_elements::RationalInterval| format!("{{\"lo\":\"{}\",\"hi\":\"{}\"}}", i.lo(), i.hi());
    (
        format!(
            "{{\"schema\":\"fchem.mwd.v1\",\"ok\":true,\"basis\":\"{}\",\"calibration\":{},\"slices\":{},\"mn\":{},\"mw\":{},\"dispersity\":{},\"unit\":\"g/mol\"}}",
            basis.name(),
            json_string(&calibration),
            slices,
            pair(mwd.mn()),
            pair(mwd.mw()),
            pair(mwd.dispersity())
        ),
        0,
    )
}

/// A word made only of digits, signs, separators and an exponent. `fchem polymer mwd` uses the same rule.
fn numeric_token(word: &str) -> bool {
    word.bytes().enumerate().all(|(i, c)| c.is_ascii_digit() || b"+.,/-".contains(&c) || (i > 0 && matches!(c, b'e' | b'E')))
}

/// An exact decimal ("1500", "0.25") as a rational; `None` for anything else.
fn decimal(text: &str) -> Option<fchem_elements::Rational> {
    let (whole, frac) = text.split_once('.').unwrap_or((text, ""));
    if whole.is_empty() || !whole.bytes().all(|b| b.is_ascii_digit()) || !frac.bytes().all(|b| b.is_ascii_digit()) || frac.len() > 12 {
        return None;
    }
    let digits: i128 = format!("{whole}{frac}").parse().ok()?;
    fchem_elements::Rational::new(digits, 10_i128.pow(frac.len() as u32)).ok()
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

/// The FW-71.03 source manifest. The crate names come from the same list as the digest.
pub fn build_manifest() -> (String, u8) {
    let closure_b3 = env!("FCHEM_WASM_CLOSURE_B3");
    let file_count = env!("FCHEM_WASM_FILE_COUNT");
    let json = format!(
        concat!(
            "{{\"schema\":\"fchem.wasm-manifest.v1\",",
            "\"closure_b3\":\"{}\",",
            "\"crates\":[\"fchem-web\",\"",
            env!("FCHEM_WASM_CRATES"),
            "\"],",
            "\"file_count\":{}}}"
        ),
        closure_b3, file_count
    );
    (json, 0)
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
    pub extern "C" fn fc_build_manifest() -> i32 {
        run(|_| build_manifest())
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
        // The reader owns record termination. Unicode trim can turn an
        // invalid record into a different, accepted molecular identity.
        run(|text| smiles(&text))
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn fc_admit() -> i32 {
        run(|text| admit(&text))
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn fc_history() -> i32 {
        run(|text| history(&text))
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn fc_weighed() -> i32 {
        run(|text| weighed(&text))
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn fc_mwd() -> i32 {
        run(|text| mwd(&text))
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
    fn smiles_reports_the_graph_with_kekule_bonds_and_stereo() {
        let (out, status) = smiles("c1ccccc1O");
        assert_eq!(status, 0, "{out}");
        assert!(out.contains("\"o\":2"), "benzene draws with Kekulé double bonds: {out}");
        assert!(out.contains("\"ring_sizes\":[6]"), "{out}");
        let (out, _) = smiles("CC(N)C(=O)O");
        assert!(out.contains("\"state\":\"unspecified\""), "{out}");
        let (out, _) = smiles("C[C@H](N)C(=O)O");
        assert!(out.contains("\"state\":\"specified\""), "{out}");
    }

    #[test]
    fn mwd_moments_are_exact_and_basis_matters() {
        // Two slices, equal number fractions at 1000 and 3000 g/mol: Mn = 2000, Mw = 10000000/4000 = 2500.
        let (out, status) = mwd("number\npolystyrene\n1000 1\n3000 1");
        assert_eq!(status, 0, "{out}");
        assert!(out.contains("\"mn\":{\"lo\":\"2000\""), "{out}");
        assert!(out.contains("\"mw\":{\"lo\":\"2500\""), "{out}");
        // The same amounts read as weight fractions: Mw = 2000, Mn = 2 / (1/1000 + 1/3000) = 1500.
        let (out, _) = mwd("weight\npolystyrene\n1000 1\n3000 1");
        assert!(out.contains("\"mn\":{\"lo\":\"1500\""), "{out}");
        let (out, status) = mwd("1000 1");
        assert_eq!(status, 2, "{out}");
        let (out, status) = mwd("number\n\n1000 1\n3000 1");
        assert_eq!(status, 2, "a blank calibration is refused: {out}");
    }

    /// Without this check the first slice became the standard, and the other slices gave the wrong averages (fc-bd-001-oaj6r).
    #[test]
    fn mwd_does_not_take_the_first_slice_for_the_calibration_standard() {
        for row in ["100 1", "100. 0.5", "100\u{85}1", "1e2 1", "1/2 2", "2,5 1", "8", "PS\tlot 8"] {
            let (out, status) = mwd(&format!("weight\r\n{row}\r\n200 1\r\n"));
            assert_eq!(status, 2, "{row:?}: {out}");
            assert!(out.contains("FCHEM-IO-MWD-INVALID") && out.contains("calibration standard before the first slice"), "{row:?}: {out}");
        }
        for name in ["polystyrene", "PS \\\"batch 1\\\"", "1,4-polyisoprene", "PMMA 2024-11"] {
            let (out, status) = mwd(&format!("number\n{}\n100. 1\n200 1", name.replace('\\', "")));
            assert_eq!(status, 0, "{name}: {out}");
            assert!(out.contains(&format!("\"calibration\":\"{name}\"")) && out.contains("\"slices\":2"), "{name}: {out}");
            assert!(out.contains("\"mn\":{\"lo\":\"150\""), "{name}: {out}");
        }
    }

    #[test]
    fn smiles_valence_error_is_refused_not_repaired() {
        let (out, status) = smiles("C(C)(C)(C)(C)C");
        assert_eq!(status, 2, "{out}");
        let (ok, status) = smiles("OCCO");
        assert_eq!(status, 0, "{ok}");
        assert!(ok.contains("\"formula\""), "{ok}");
    }

    #[test]
    fn admission_reports_only_checks_that_ran_on_this_formula() {
        for formula in ["C9H6N2O2", "H2O", "C6H12O6", "C2H6O2", "CuSO4·5H2O"] {
            let (out, status) = admit(&format!("formula {formula}\nsubmit honest"));
            assert_eq!(status, 0, "{out}");
            assert!(out.contains("\"effective_passes\":2,"), "{out}");
            assert!(out.contains("\"independent_checks\":[{\"checker\":\"K-VER\""), "{out}");
            assert!(out.contains("\"checker\":\"fchem-xcheck\""), "{out}");
            assert_eq!(out.matches("\"outcome\":\"passed\"").count(), 2, "{out}");
            println!("{out}");
        }
        let (labelled, status) = admit("formula [2]H2O");
        assert_eq!(status, 0, "{labelled}");
        assert!(labelled.contains("\"effective_passes\":1,"), "{labelled}");
        assert!(labelled.contains("\"outcome\":\"xcheck/isotope-label\""), "{labelled}");
        let (refused, status) = admit("formula H2O\nsubmit wide");
        assert_eq!(status, 2, "{refused}");
        assert!(!refused.contains("effective_passes"), "{refused}");
    }

    #[test]
    fn kver_admits_only_its_own_recomputed_interval() {
        let (ok, status) = admit("formula H2O\nunit g/mol\nsubmit honest");
        assert_eq!(status, 0, "{ok}");
        assert!(ok.contains("\"colour\":\"Verified\""), "{ok}");
        for submit in ["wide", "narrow", "shift", "model"] {
            let (out, status) = admit(&format!("formula H2O\nunit g/mol\nsubmit {submit}"));
            assert_eq!(status, 2, "{submit}: {out}");
            assert!(out.contains("FCHEM-CLM-VERIFIER-DENY"), "{submit}: {out}");
        }
        let (out, status) = admit("formula Xx2O\nunit g/mol\nsubmit honest");
        assert_eq!(status, 2, "an unknown element keeps its own code: {out}");
    }

    #[test]
    fn exposure_order_changes_the_history_id() {
        let wet = "exposure 604800 313.15 0.85 air 0 0";
        let hot = "exposure 7200 353.15 0 air 0 0";
        let (a, sa) = history(&format!("{wet}\n{hot}"));
        let (b, sb) = history(&format!("{hot}\n{wet}"));
        assert_eq!((sa, sb), (0, 0), "{a} {b}");
        let id = |s: &str| s.split("\"id\":").nth(1).unwrap().split(',').next().unwrap().to_string();
        assert_ne!(id(&a), id(&b), "wet then hot and hot then wet share a dose but not an identity");
        let (bad, status) = history("exposure 0 313.15 0.85 air 0 0");
        assert_eq!(status, 2, "{bad}");
        // A refusal names the segment, the field and the unit in words, not as a Rust value.
        let (cold, status) = history(&format!("{wet}\n\n{}", hot.replace("353.15", "80")));
        assert_eq!(status, 2, "{cold}");
        assert!(cold.contains("segment 2: temperature_k = 80 is outside its domain") && cold.contains("305.15 K"), "{cold}");
        assert!(!cold.contains("OutOfDomain"), "{cold}");
    }

    #[test]
    fn weighing_check_runs_on_the_repository_records() {
        let recipe = include_str!("../../../crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml");
        let record = include_str!("../../../crates/fchem-formulation/tests/data/weighings/illustrative-2k-pu-a.toml");
        let run = |text: &str| {
            let (out, status) = weighed(&format!("{recipe}\n%%RECORD%%\n{text}\n%%ARGS%%\n--check-command"));
            assert_eq!(status, 0, "{out}");
            assert!(out.contains(r#""command_match":{"#), "{out}");
            out
        };
        let original = run(record);
        assert!(original.contains(r#""witness":{"scale":"1","offset_g":"0""#), "{original}");
        assert!(!original.contains(r#""conflict":"#), "{original}");
        for (water, slots, ceiling) in [
            ("0.061", r#"["catalyst","water"]"#, "10/11"),
            ("0.078", r#"["water"]"#, "35/39"),
        ] {
            let out = run(&record.replace(r#"water = "0.06""#, &format!(r#"water = "{water}""#)));
            assert!(out.contains(r#""status":"incompatible","feasible_scale":null,"witness":null"#), "{out}");
            assert!(out.contains(&format!(r#""conflict":{{"kind":"crossing","slots":{slots},"#)), "{out}");
            assert!(out.contains(r#""floor":{"source":"calibration","scale":"99/100"}"#), "{out}");
            assert!(out.contains(&format!(r#""ceiling":{{"source":"pair","scale":"{ceiling}""#)), "{out}");
        }
    }

    #[test]
    fn smiles_reports_an_interval_molar_mass() {
        let (out, status) = smiles("O");
        assert_eq!(status, 0, "{out}");
        assert!(out.contains("\"molar_mass\":{\"lo\":"), "{out}");
    }

    #[test]
    fn build_manifest_emits_valid_closure_digest() {
        let (out, status) = build_manifest();
        assert_eq!(status, 0, "{out}");
        assert!(out.contains("\"schema\":\"fchem.wasm-manifest.v1\""), "{out}");
        assert!(out.contains("\"closure_b3\":\"b3:"), "{out}");
        assert!(out.contains("\"fchem-registry\""), "{out}");
        assert!(out.contains("\"fchem-xcheck\""), "{out}");
        assert!(out.contains("\"fchem-web\""), "{out}");
    }
}
