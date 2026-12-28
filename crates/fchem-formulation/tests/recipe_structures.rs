//! A structure or an id in a recipe file that cannot be read (fc-bd-001-1onvi). The refusal used to name neither the
//! ingredient nor the text, and it repeated its own code in the reason.
//!
//! What green does NOT prove: that a SMILES which can be read is the one of the ingredient.

mod support;

use fchem_formulation::{FormulationRefusal, RecipeDecl};
use support::fixture;

const FOAM: &str = "recipes/illustrative-visco-pcm-b.toml";
const SMILES: &str = "smiles = \"OCCNCCO\"";
const CORE: &str = "core = { smiles = \"CCCCCCCCCCCCCCCCCC\" }";

/// The refusal of the foam with `to` in the place of `from`.
#[track_caller]
fn refused(from: &str, to: &str) -> FormulationRefusal {
    let text = fixture(FOAM);
    assert_eq!(text.matches(from).count(), 1, "{from}");
    RecipeDecl::from_toml(&text)
        .and_then(|recipe| recipe.compile())
        .expect("the recipe as it is");
    RecipeDecl::from_toml(&text.replace(from, to))
        .and_then(|recipe| recipe.compile())
        .map(|_| ())
        .expect_err(to)
}

#[test]
fn a_structure_that_cannot_be_read_is_found_in_the_file() {
    for (from, to, code, start, end) in [
        (
            SMILES,
            "smiles = \"OCC(NCCO\"",
            "FCHEM-IO-SMILES-SYNTAX",
            "slot \"deoa\" smiles: unclosed branch '(' (byte 3)",
            " in the text \"OCC(NCCO\"",
        ),
        (
            CORE,
            "core = { smiles = \"CC(C)(C)(C)C\" }",
            "FCHEM-IO-SMILES-VALENCE",
            "subassembly \"mpcm-core-shell\" core smiles: ",
            " in the text \"CC(C)(C)(C)C\"",
        ),
    ] {
        let refusal = refused(from, to);
        assert_eq!(refusal.code.as_str(), code);
        assert!(refusal.reason.starts_with(start), "{}", refusal.reason);
        assert!(refusal.reason.ends_with(end), "{}", refusal.reason);
        // The code has a field of its own.
        assert!(!refusal.reason.contains("FCHEM-"), "{}", refusal.reason);
        assert!(refusal.next_actions[0].contains("SMILES"), "{refusal:?}");
    }
}

/// Sixty characters are enough to find the line, and a pasted file does not fill the screen.
#[test]
fn a_long_text_is_cut() {
    let long = format!("smiles = \"{}(\"", "C".repeat(5000));
    let refusal = refused(SMILES, &long);
    assert_eq!(refusal.code.as_str(), "FCHEM-IO-SMILES-SYNTAX");
    let end = format!(" in the text \"{}\" and so on", "C".repeat(60));
    assert!(refusal.reason.ends_with(&end), "{}", refusal.reason);
}

#[test]
fn an_id_that_is_none_of_a_polymer_says_what_to_write() {
    for (from, to, place) in [
        (SMILES, "polymer = \"PEG 400\"", "slot \"deoa\" polymer"),
        (
            SMILES,
            "polymer = \"fchem:polymer:0123\"",
            "slot \"deoa\" polymer",
        ),
        (
            CORE,
            "core = \"fchem:polymer:0123\"",
            "subassembly \"mpcm-core-shell\" core",
        ),
    ] {
        let refusal = refused(from, to);
        let typed = to.split('"').nth(1).unwrap();
        assert_eq!(
            refusal.reason,
            format!(
                "{place}: {typed:?} is not the id of a polymer: expected fchem:polymer: and 64 lowercase hex digits"
            )
        );
        assert!(refusal.next_actions[0].contains("grade"), "{refusal:?}");
    }
}
