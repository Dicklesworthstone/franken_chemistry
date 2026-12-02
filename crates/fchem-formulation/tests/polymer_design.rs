//! Exercise the same command parser and formulation types used by the design
//! and bound-PU examples. All distribution and source data here are synthetic.
#[allow(dead_code)]
#[path = "../examples/design.rs"]
mod cli;

use fchem_elements::RefusalCode;
use fchem_formulation::recipe::IngredientRef;

fn design(repeat: &str, mw: &str, basis: &str, ends: &[&str]) -> Vec<String> {
    let mut words = vec![
        "--basis",
        "mass",
        "--polymer-slot",
        "resin",
        "70",
        "polyol",
        "A",
        "feed",
        repeat,
        "1000",
        mw,
        basis,
        "fixture rev 1",
        "supplier nominal",
    ];
    words.extend_from_slice(ends);
    words.extend([
        "--molecule-slot",
        "solvent",
        "30",
        "solvent",
        "A",
        "feed",
        "O",
        "--whole-feed",
        "--mix",
        "feed",
        "60",
        "300",
    ]);
    words.into_iter().map(str::to_owned).collect()
}

#[test]
fn design_reports_declared_moments_and_refuses_a_single_chain_formula() {
    let args = design("*CCO*", "1500", "number", &["unknown"]);
    let outcome = cli::execute(&args);
    assert_eq!(outcome.exit_code, 0, "{}", outcome.output);
    let (recipe, _) = cli::parse(&args).unwrap();
    let resin = recipe.slots()["resin"].ingredient();
    let IngredientRef::Polymer(polymer) = resin else {
        panic!("polymer reference lost")
    };
    assert_eq!(
        resin.require_resolved_composition().unwrap_err().code,
        RefusalCode::UnknownComposition
    );
    assert!(
        recipe.slots()["solvent"]
            .ingredient()
            .require_resolved_composition()
            .is_ok()
    );
    let output = outcome.output;
    assert!(output.contains(&polymer.id().unwrap().display()));
    assert!(output.contains(&polymer.repeat_unit().id().unwrap().display()));
    assert!(
        output
            .contains(r#""mn_g_mol":"1000","mw_g_mol":"1500","dispersity":"3/2","basis":"number""#)
    );
    assert!(output.contains(r#""source":"fixture rev 1","calibration":"supplier nominal""#));
    assert!(output.contains(r#""end_groups":{"kind":"unknown"}"#));
    assert!(output.contains(r#""formula":null"#));
    assert!(output.contains(r#""colour":null,"grants":[]"#));
}

#[test]
fn polymer_spec_changes_flow_to_the_recipe_independently_of_the_route() {
    let base = design("*CCO*", "1500", "weight", &["pair", "*C", "*O"]);
    let (recipe, route) = cli::parse(&base).unwrap();
    for equivalent in [
        design("*OCC*", "1500", "weight", &["pair", "O*", "C*"]),
        design("*CCO*", "3000/2", "weight", &["pair", "*C", "*O"]),
    ] {
        let (other, _) = cli::parse(&equivalent).unwrap();
        assert_eq!(recipe.id().unwrap(), other.id().unwrap());
    }
    for changed in [
        design("*CCO*", "2000", "weight", &["pair", "*C", "*O"]),
        design("*CCO*", "1500", "number", &["pair", "*C", "*O"]),
        design("*CCO*", "1500", "weight", &["unknown"]),
        design("*COC*", "1500", "weight", &["pair", "*C", "*O"]),
        base.iter()
            .map(|s| {
                if s == "fixture rev 1" {
                    "fixture rev 2".into()
                } else {
                    s.clone()
                }
            })
            .collect(),
    ] {
        let (other, same_route) = cli::parse(&changed).unwrap();
        assert_ne!(recipe.id().unwrap(), other.id().unwrap());
        assert_eq!(route.id().unwrap(), same_route.id().unwrap());
    }
}

#[test]
fn missing_or_invalid_polymer_declarations_refuse_the_whole_candidate() {
    for args in [
        design("*CCO*", "999", "number", &["unknown"]),
        design("*CCO*", "1500", "unknown", &["unknown"]),
        design("*CCO", "1500", "number", &["unknown"]),
        design("*CCO*", "1500", "number", &["pair", "*CO*", "*O"]),
        design("*CCO*", "1500", "number", &["pair", "*C"]),
        design("CCO", "1500", "number", &["unknown"]),
    ] {
        let outcome = cli::execute(&args);
        assert_eq!(outcome.exit_code, 2, "{}", outcome.output);
        assert!(outcome.output.contains(r#""schema":"fchem.refusal.v1""#));
    }
}

#[test]
fn material_design_retains_the_discrete_molar_mass_population() {
    let mut args = design("*CCO*", "1500", "weight", &["pair", "*C", "*O"]);
    args.splice(
        9..14,
        [
            "bins",
            "weight",
            "fixture rev 1",
            "supplier nominal",
            "2",
            "300",
            "3/4",
            "100",
            "1/4",
        ]
        .map(str::to_owned),
    );
    let outcome = cli::execute(&args);
    assert_eq!(outcome.exit_code, 0, "{}", outcome.output);
    assert!(
        outcome
            .output
            .contains(r#""mn_g_mol":"200","mw_g_mol":"250","dispersity":"5/4""#)
    );
    assert!(outcome.output.contains(r#""distribution":{"kind":"discrete-point-bins","basis":"weight","bins":[{"molar_mass_g_mol":"100","fraction":"1/4"},{"molar_mass_g_mol":"300","fraction":"3/4"}]}"#));
    args[17] = "1/5".into();
    let invalid = cli::execute(&args);
    assert_eq!(invalid.exit_code, 2, "{}", invalid.output);
    assert!(invalid.output.contains("FCHEM-IO-MWD-INVALID"));
}
