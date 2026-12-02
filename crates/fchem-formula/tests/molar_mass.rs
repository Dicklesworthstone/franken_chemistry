//! Synthetic mass tables exercise interval arithmetic and table selection.
//! Their deliberately coarse values are not reference atomic weights.
use fchem_elements::mass_table::{MAX_TABLE_BYTES, MassTable, MassTableKind};
use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_formula::Formula;
use fchem_formula::mass::{
    IsotopeConvention::{ExplicitOnly, NormalTerrestrial},
    molar_mass,
};

const STANDARD: &str = "fchem.mass-table.v1\tnormal-terrestrial\tg/mol\tstd-r1\tfixture-A\nH\t-\t1\t11/10\nO\t-\t16\t81/5\n";
const NUCLIDES: &str = "fchem.mass-table.v1\tnuclides\tg/mol\tiso-r2\tfixture-B\nH\t2\t2.01\t2.02\nO\t16\t15.99\t16.01\n";

fn bounds(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(lo.parse().unwrap(), hi.parse().unwrap()).unwrap()
}

#[test]
fn mixed_isotopes_hydrates_and_unlabelled_sites_use_their_own_intervals() {
    let std = MassTable::parse(STANDARD.as_bytes()).unwrap();
    let iso = MassTable::parse(NUCLIDES.as_bytes()).unwrap();
    // H[2]HO·2H2O counts 5 natural H, one labelled H and 3 natural O.
    let formula = Formula::parse("H[2]HO·2H2O").unwrap();
    let mass = molar_mass(&formula, NormalTerrestrial, Some(&std), Some(&iso)).unwrap();
    assert_eq!(mass.grams_per_mole, bounds("55.01", "56.12"));
    assert_eq!(mass.canonical_formula, formula.canonical());
    assert_eq!(mass.convention, NormalTerrestrial);
    assert_eq!(mass.standard_table.as_ref(), Some(std.reference()));
    assert_eq!(mass.nuclide_table.as_ref(), Some(iso.reference()));
    let equivalent = Formula::parse("O3[2]HH5").unwrap();
    assert_eq!(
        molar_mass(&equivalent, NormalTerrestrial, Some(&std), Some(&iso)).unwrap(),
        mass
    );
}

#[test]
fn only_consumed_tables_are_bound_to_the_receipt() {
    let std = MassTable::parse(STANDARD.as_bytes()).unwrap();
    let iso = MassTable::parse(NUCLIDES.as_bytes()).unwrap();
    let water = Formula::parse("H2O").unwrap();
    let light = molar_mass(&water, NormalTerrestrial, Some(&std), Some(&iso)).unwrap();
    assert_eq!(light.grams_per_mole, bounds("18", "18.4"));
    assert!(light.nuclide_table.is_none());
    let labelled = Formula::parse("[2]H2[16]O").unwrap();
    let heavy = molar_mass(&labelled, ExplicitOnly, Some(&std), Some(&iso)).unwrap();
    assert_eq!(heavy.grams_per_mole, bounds("20.01", "20.05"));
    assert!(heavy.standard_table.is_none());
    assert_eq!(heavy.nuclide_table.as_ref(), Some(iso.reference()));
}

#[test]
fn source_version_and_even_unused_table_rows_are_bound_by_the_fingerprint() {
    let formula = Formula::parse("O").unwrap();
    let receipt = |input: &str| {
        let table = MassTable::parse(input.as_bytes()).unwrap();
        molar_mass(&formula, NormalTerrestrial, Some(&table), None).unwrap()
    };
    let original = receipt(STANDARD);
    assert_eq!(receipt(STANDARD), original);
    let reference = original.standard_table.as_ref().unwrap();
    assert_eq!(reference.version, "std-r1");
    assert_eq!(reference.source, "fixture-A");
    assert_eq!(reference.kind, MassTableKind::NormalTerrestrial);
    assert_eq!(reference.fingerprint.len(), 64);
    for altered in [
        STANDARD.replace("std-r1", "std-r2"),
        STANDARD.replace("fixture-A", "fixture-C"),
        STANDARD.replace("11/10", "1.1"),
    ] {
        let changed = receipt(&altered);
        assert_eq!(changed.grams_per_mole, original.grams_per_mole);
        assert_ne!(
            changed.standard_table.unwrap().fingerprint,
            reference.fingerprint
        );
    }
}

#[test]
fn missing_or_inapplicable_inputs_refuse_and_never_substitute_nominal_masses() {
    let std = MassTable::parse(STANDARD.as_bytes()).unwrap();
    let iso = MassTable::parse(NUCLIDES.as_bytes()).unwrap();
    for (formula, convention, standard, nuclides, code) in [
        (
            "H[2]H",
            ExplicitOnly,
            Some(&std),
            Some(&iso),
            RefusalCode::IsotopeConvention,
        ),
        (
            "H",
            NormalTerrestrial,
            None,
            Some(&iso),
            RefusalCode::IsotopeConvention,
        ),
        (
            "[2]H",
            ExplicitOnly,
            Some(&std),
            None,
            RefusalCode::IsotopeConvention,
        ),
        (
            "H",
            NormalTerrestrial,
            Some(&iso),
            None,
            RefusalCode::IsotopeConvention,
        ),
        (
            "[2]H",
            ExplicitOnly,
            None,
            Some(&std),
            RefusalCode::IsotopeConvention,
        ),
        (
            "[3]H",
            ExplicitOnly,
            None,
            Some(&iso),
            RefusalCode::UnknownElement,
        ),
        (
            "Cl",
            NormalTerrestrial,
            Some(&std),
            None,
            RefusalCode::UnknownElement,
        ),
        (
            "H+",
            NormalTerrestrial,
            Some(&std),
            None,
            RefusalCode::IsotopeConvention,
        ),
        (
            "[2]H-",
            ExplicitOnly,
            None,
            Some(&iso),
            RefusalCode::IsotopeConvention,
        ),
    ] {
        let err = molar_mass(
            &Formula::parse(formula).unwrap(),
            convention,
            standard,
            nuclides,
        )
        .unwrap_err();
        assert_eq!(err.code, code, "{formula}");
        assert!(!err.next_actions.is_empty());
    }
}

#[test]
fn malformed_or_ambiguous_tables_refuse_the_entire_file() {
    for invalid in [
        STANDARD.replace("g/mol", "kg/mol"),
        STANDARD.replace("std-r1", " "),
        STANDARD.replace("fixture-A", ""),
        STANDARD.replace("H\t-\t", "H\t2\t"),
        STANDARD.replace("1\t11/10", "0\t11/10"),
        STANDARD.replace("1\t11/10", "12/10\t11/10"),
        STANDARD.replace("H\t-\t", "Xx\t-\t"),
        STANDARD.replace("11/10", "unknown"),
        format!("{STANDARD}H\t-\t1\t1\n"),
        format!("{NUCLIDES}H\t02\t2.01\t2.02\n"),
        NUCLIDES.replace("H\t2\t", "H\t0\t"),
        NUCLIDES.replace("H\t2\t", "H\t-\t"),
        NUCLIDES.lines().next().unwrap().to_owned(),
    ] {
        assert!(MassTable::parse(invalid.as_bytes()).is_err(), "{invalid:?}");
    }
    assert!(MassTable::parse(&[0xff]).is_err());
    assert!(MassTable::parse(&vec![b' '; MAX_TABLE_BYTES + 1]).is_err());
}

#[test]
fn overflow_in_either_multiplication_or_accumulation_refuses() {
    let source = STANDARD.replace("1\t11/10", &format!("1\t{}", i128::MAX));
    let table = MassTable::parse(source.as_bytes()).unwrap();
    let upper = molar_mass(
        &Formula::parse("H").unwrap(),
        NormalTerrestrial,
        Some(&table),
        None,
    )
    .unwrap();
    assert_eq!(upper.grams_per_mole.hi(), Rational::integer(i128::MAX));
    for formula in ["H2", "HO"] {
        let err = molar_mass(
            &Formula::parse(formula).unwrap(),
            NormalTerrestrial,
            Some(&table),
            None,
        )
        .unwrap_err();
        assert_eq!(err.code, RefusalCode::Overflow, "{formula}");
    }
}
