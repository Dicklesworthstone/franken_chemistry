//! Ring-containing ingredients retain their constitution through the existing
//! recipe/route/candidate path without acquiring property claims.
#[allow(dead_code)]
#[path = "../examples/design.rs"]
mod cli;

use fchem_formulation::recipe::IngredientRef;

fn molecular_design(notation: &str) -> Vec<String> {
    [
        "--basis",
        "mass",
        "--molecule-slot",
        "ingredient",
        "20",
        "isocyanate",
        "A",
        "feed",
        notation,
        "--whole-feed",
        "--mix",
        "feed",
        "60",
        "100",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}

#[test]
fn cyclic_isocyanate_identity_survives_alternative_smiles_in_a_candidate() {
    let args = molecular_design("O=C=NC1CCCCC1");
    let (recipe, route) = cli::parse(&args).unwrap();
    let output = cli::execute(&args);
    assert_eq!(output.exit_code, 0, "{}", output.output);
    assert!(output.output.contains(r#""formula":"H11C7NO""#));
    assert!(output.output.contains(r#""authority":"unadmitted""#));
    assert!(output.output.contains(r#""colour":null,"grants":[]"#));
    for equivalent in ["C1CCC(CC1)N=C=O", "O=C=NC%12CCCCC%12"] {
        let (same_recipe, same_route) = cli::parse(&molecular_design(equivalent)).unwrap();
        assert_eq!(recipe.id().unwrap(), same_recipe.id().unwrap());
        assert_eq!(route.id().unwrap(), same_route.id().unwrap());
    }
    let IngredientRef::Molecule(molecule) = recipe.slots()["ingredient"].ingredient() else {
        panic!("ring-containing ingredient lost its graph")
    };
    let written = fchem_molgraph::smiles::write(molecule);
    let (round_trip, _) = cli::parse(&molecular_design(&written)).unwrap();
    assert_eq!(recipe.id().unwrap(), round_trip.id().unwrap());
}

#[test]
fn ring_and_open_chain_isomers_cannot_alias_in_recipe_identity() {
    let ring_args = molecular_design("C1CCCCC1");
    let chain_args = molecular_design("C=CCCCC");
    let (ring, ring_route) = cli::parse(&ring_args).unwrap();
    let (chain, chain_route) = cli::parse(&chain_args).unwrap();
    for args in [&ring_args, &chain_args] {
        let output = cli::execute(args);
        assert_eq!(output.exit_code, 0, "{}", output.output);
        assert!(output.output.contains(r#""formula":"H12C6""#));
    }
    assert_ne!(ring.id().unwrap(), chain.id().unwrap());
    assert_eq!(ring_route.id().unwrap(), chain_route.id().unwrap());
    let (one_three, _) = cli::parse(&molecular_design("O=C=NC1CC(N=C=O)CCC1")).unwrap();
    let (one_four, _) = cli::parse(&molecular_design("O=C=NC1CCC(N=C=O)CC1")).unwrap();
    assert_ne!(one_three.id().unwrap(), one_four.id().unwrap());
}

#[test]
fn cyclic_repeat_ports_flow_through_polymer_and_recipe_identity() {
    let candidate = |repeat: &str| {
        [
            "--basis",
            "mass",
            "--polymer-slot",
            "resin",
            "20",
            "polyol",
            "A",
            "feed",
            repeat,
            "1000",
            "1500",
            "number",
            "synthetic fixture",
            "illustrative",
            "unknown",
            "--whole-feed",
            "--mix",
            "feed",
            "60",
            "100",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect::<Vec<_>>()
    };
    let (first, route) = cli::parse(&candidate("*C1CCC(*)CC1")).unwrap();
    let (same, _) = cli::parse(&candidate("C1C(*)CCC(*)C1")).unwrap();
    let (different, other_route) = cli::parse(&candidate("*C1CC(*)CCC1")).unwrap();
    assert_eq!(first.id().unwrap(), same.id().unwrap());
    assert_ne!(first.id().unwrap(), different.id().unwrap());
    assert_eq!(route.id().unwrap(), other_route.id().unwrap());
    let output = cli::execute(&candidate("*C1CCC(*)CC1"));
    assert_eq!(output.exit_code, 0, "{}", output.output);
    assert!(output.output.contains(r#""formula":null"#));
}

#[test]
fn unsupported_aromaticity_and_assigned_stereo_still_refuse_the_whole_design() {
    for notation in ["c1ccccc1", "N[C@H]1CCCC1", "C1CC", "C11"] {
        let output = cli::execute(&molecular_design(notation));
        assert_eq!(output.exit_code, 2, "{notation}: {}", output.output);
        assert!(output.output.contains(r#""schema":"fchem.refusal.v1""#));
        assert!(!output.output.contains("fchem:candidate:"));
    }
}
