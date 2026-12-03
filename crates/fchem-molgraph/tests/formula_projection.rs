//! Composition projection tests (`Molecule::formula`, harmonized from `origin/main`).

use fchem_formula::FormulaRefusalCode;
use fchem_molgraph::read_smiles;

#[test]
fn projects_exact_formula_preserving_isotopes_charges_and_hydrogens() {
    let ethanol = read_smiles("CCO").unwrap();
    assert_eq!(
        ethanol.formula().unwrap().canonical(),
        fchem_formula::Formula::parse("C2H6O").unwrap().canonical()
    );
    assert_eq!(ethanol.formula().unwrap().canonical(), "H6C2O");

    let deuterated = read_smiles("[2H]Cl").unwrap();
    assert_eq!(deuterated.formula().unwrap().canonical(), "[2]HCl");

    let ammonium = read_smiles("[NH4+]").unwrap();
    assert_eq!(ammonium.formula().unwrap().canonical(), "H4N+");

    let repeat_unit = read_smiles("[*]CC[*]").unwrap();
    assert_eq!(
        repeat_unit.formula().unwrap_err().code,
        FormulaRefusalCode::CompositionUnclosed
    );
}
