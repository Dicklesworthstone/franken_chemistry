//! Every refusal of a value of an ingredient names the ingredient, once (fc-bd-001-6rrsr).
//!
//! What green does NOT prove: that a refusal which needs the whole recipe (the index, the totals) names a slot.

mod support;

use fchem_formulation::RecipeDecl;
use support::fixture;

const COATING: &str = "recipes/illustrative-2k-pu-a.toml";

/// What the reader says about the coating with `to` in the place of `from`.
#[track_caller]
fn said(from: &str, to: &str) -> String {
    let text = fixture(COATING);
    assert_eq!(text.matches(from).count(), 1, "{from}");
    RecipeDecl::from_toml(&text).expect("the recipe as it is");
    RecipeDecl::from_toml(&text.replace(from, to))
        .map(|_| ())
        .expect_err(to)
        .reason
}

#[test]
fn a_value_that_its_type_refuses_is_found_in_the_file() {
    let triol = "oh_number = [320, 340], nominal = 330, amount = \"10\"";
    let solvent = "package = \"A\", smiles = \"CCCCOC(C)=O\"";
    for (from, to, start, rule) in [
        (
            triol,
            "oh_number = [320, 340], nominal = 33, amount = \"10\"",
            "slot \"triol\": nominal 33 ",
            "outside the declared range",
        ),
        (
            triol,
            "eq_weight = \"-170\", amount = \"10\"",
            "slot \"triol\": equivalent weight ",
            "strictly positive",
        ),
        (
            triol,
            "eq_weight = [0, 180], amount = \"10\"",
            "slot \"triol\": equivalent weight ",
            "strictly positive",
        ),
        (
            solvent,
            "package = \"\", smiles = \"CCCCOC(C)=O\"",
            "slot \"solvent\": package or stage label \"\" ",
            "blank",
        ),
        (
            solvent,
            "package = \"A\", stage = \" \", smiles = \"CCCCOC(C)=O\"",
            "slot \"solvent\": package or stage label \" \" ",
            "blank",
        ),
        // These named the slot already.
        (
            "oh_number = [320, 340]",
            "oh_number = [340, 320]",
            "slot \"triol\"",
            "reversed",
        ),
        (
            "nco_pct = [21.5, 22.1], nominal = 21.8",
            "nco_pct = [0.215, 0.221], nominal = 0.218",
            "slot \"hdi_trimer\" nco_pct: ",
            "mass fraction",
        ),
        (
            solvent,
            "package = \"A\"",
            "slot \"solvent\"",
            "no ingredient",
        ),
    ] {
        let reason = said(from, to);
        assert!(reason.starts_with(start), "{to}: {reason}");
        assert!(reason.contains(rule), "{to}: {reason}");
        assert_eq!(reason.matches("slot \"").count(), 1, "{to}: {reason}");
    }
}

/// A slot without a name is found by its place.
#[test]
fn a_slot_without_a_name_is_counted() {
    let reason = said("name = \"triol\", ", "");
    assert!(reason.starts_with("slot[1]: "), "{reason}");
    assert!(!reason.contains("slot \""), "{reason}");
}
