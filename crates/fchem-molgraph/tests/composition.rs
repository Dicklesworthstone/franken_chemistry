use fchem_formula::Formula;
use fchem_molgraph::smiles;

#[test]
fn counts_are_shared_with_formula_chemistry_and_preserve_labels_and_charge() {
    for (notation, expected) in [
        ("OCCNCCO", "C4H11NO2"),
        ("[2H]O[2H]", "[2]H2O"),
        ("[13CH3]O", "[13]CH4O"),
        ("[NH4+].[Cl-]", "NH4Cl"),
        ("[NH4+]", "NH4+"),
        ("[H][H]", "H2"),
    ] {
        assert_eq!(
            smiles::parse(notation).unwrap().formula().unwrap(),
            Formula::parse(expected).unwrap(),
            "{notation}"
        );
    }
    let alcohol = smiles::parse("CCO").unwrap();
    let ether = smiles::parse("COC").unwrap();
    assert_eq!(alcohol.formula().unwrap(), ether.formula().unwrap());
    assert_ne!(alcohol.id().unwrap(), ether.id().unwrap());
}
