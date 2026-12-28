//! FW-58.04. Count agreement on the exact endpoints only. The second implementation
//! does not check fs-ivl's outward rounding, the admission decision or any physical lot.
mod support;

use MolarMassUnit::{GramPerMole, KilogramPerMole};
use fchem_admit::admit::checks::CheckOutcome;
use fchem_admit::{AdmissionRecord, Admitter, Definition, KVerRequest, MolarMassUnit, Query};
use fchem_elements::{Rational, RationalInterval};

fn receipt(def: Definition) -> AdmissionRecord {
    let mut verifier = Admitter::new();
    let claim = support::honest("independence.check", &def);
    let admission = verifier
        .admit_kver(&KVerRequest::new(&claim, &def, verifier.policy()))
        .unwrap();
    let handle = admission.handle();
    verifier
        .resolve(handle, &claim, &Query::matching(handle.scope()))
        .unwrap();
    verifier.record(handle.receipt()).unwrap().clone()
}

fn digest(bytes: &[u8]) -> String {
    format!("b3:{}", fs_blake3::hash_bytes(bytes).to_hex())
}

#[test]
fn site_formulas_have_two_passes_in_either_unit() {
    for formula in [
        "C9H6N2O2",
        "H2O",
        "C6H12O6",
        "C2H6O2",
        "CuSO4·5H2O",
        "K4[Fe(CN)6]",
        "[Pt(NH3)2Cl2]",
        "Na[BH4]",
    ] {
        for unit in [GramPerMole, KilogramPerMole] {
            let row = receipt(Definition::MolarMass {
                formula: formula.into(),
                unit,
            });
            let [main, other] = row.independent_checks() else {
                panic!("missing check: {row:?}")
            };
            assert_eq!(row.effective_passes(), 2, "{formula} {unit:?}: {row:?}");
            assert_eq!(main.checker, "K-VER");
            assert_eq!(other.checker, "fchem-xcheck");
            assert_eq!(main.tables.len(), 1);
            assert_eq!(
                main.tables[0].1,
                digest(include_bytes!("../../fchem-elements/data/ciaaw-2024.tsv"))
            );
            assert_eq!(other.tables.len(), 2);
            assert_eq!(
                other.tables[0].1,
                digest(fchem_xcheck::CIAAW_TSV.as_bytes())
            );
            assert_eq!(
                other.tables[1].1,
                digest(fchem_xcheck::CODATA_MU_TSV.as_bytes())
            );
            assert!(main.code.iter().any(|(name, _)| *name == "fchem-elements"));
            assert_eq!(other.code.len(), 1);
            assert_eq!(other.code[0].0, "fchem-xcheck");
            for check in [main, other] {
                assert!(check.toolchain.starts_with("rustc "));
                assert_eq!(check.outcome, CheckOutcome::Passed);
                for (_, hash) in check.code {
                    assert_eq!(hash.strip_prefix("b3:").unwrap().len(), 64);
                }
            }
            println!(
                "{formula} {} {} effective_passes={}",
                unit.symbol(),
                row.id().display(),
                row.effective_passes()
            );
        }
    }
}

#[test]
fn unsupported_isotopes_and_other_families_do_not_borrow_agreement() {
    let labelled = receipt(Definition::MolarMass {
        formula: "[2]H2O".into(),
        unit: GramPerMole,
    });
    assert_eq!(labelled.effective_passes(), 1);
    let [main, second] = labelled.independent_checks() else {
        panic!("missing attempt")
    };
    assert_eq!(main.tables.len(), 2);
    assert_eq!(
        second.outcome,
        CheckOutcome::Unavailable("xcheck/isotope-label")
    );
    let converted = receipt(Definition::MassUnitConversion {
        value: RationalInterval::point(Rational::ONE),
        from: GramPerMole,
        to: KilogramPerMole,
    });
    assert_eq!(converted.independent_checks().len(), 1);
    assert_eq!(converted.effective_passes(), 1);
    assert!(converted.independent_checks()[0].tables.is_empty());
}
