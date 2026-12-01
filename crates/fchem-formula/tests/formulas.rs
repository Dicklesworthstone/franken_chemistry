#![forbid(unsafe_code)]

use fchem_elements::{Element, RefusalCode};
use fchem_formula::{Atom, Formula, MAX_FORMULA_BYTES, MAX_GROUP_DEPTH};

fn count(formula: &Formula, symbol: &str, isotope: Option<u16>) -> i128 {
    formula
        .atoms()
        .get(&Atom {
            element: Element::parse(symbol).unwrap(),
            isotope,
        })
        .copied()
        .unwrap_or(0)
}

#[test]
fn plain_and_nested_formulas_have_exact_compositions() {
    let water = Formula::parse("H2O").unwrap();
    assert_eq!(count(&water, "H", None), 2);
    assert_eq!(count(&water, "O", None), 1);
    assert_eq!(water, Formula::parse("OH2").unwrap());
    let hydroxide = Formula::parse("Ca(OH)2").unwrap();
    assert_eq!(count(&hydroxide, "Ca", None), 1);
    assert_eq!(count(&hydroxide, "O", None), 2);
    assert_eq!(count(&hydroxide, "H", None), 2);
    let complex = Formula::parse("K4[Fe(CN)6]").unwrap();
    assert_eq!(count(&complex, "K", None), 4);
    assert_eq!(count(&complex, "Fe", None), 1);
    assert_eq!(count(&complex, "C", None), 6);
    assert_eq!(count(&complex, "N", None), 6);
    assert_eq!(complex.charge(), 0);
}

#[test]
fn adduct_multiplicity_scales_atoms_and_charge() {
    let hydrate = Formula::parse("CuSO4·5H2O").unwrap();
    assert_eq!(count(&hydrate, "Cu", None), 1);
    assert_eq!(count(&hydrate, "S", None), 1);
    assert_eq!(count(&hydrate, "O", None), 9);
    assert_eq!(count(&hydrate, "H", None), 10);
    let salt = Formula::parse("SO4-2·2NH4+").unwrap();
    assert_eq!(count(&salt, "N", None), 2);
    assert_eq!(count(&salt, "H", None), 8);
    assert_eq!(salt.charge(), 0);
    assert_eq!(salt, Formula::parse("(NH4)2SO4").unwrap());
    let multiple = Formula::parse("Na+·Cl-·H2O·2[2]H2O").unwrap();
    assert_eq!(multiple.charge(), 0);
    assert_eq!(count(&multiple, "H", None), 2);
    assert_eq!(count(&multiple, "H", Some(2)), 4);
    assert_eq!(count(&multiple, "O", None), 3);
}

#[test]
fn isotope_identity_is_preserved_without_a_mass_claim() {
    let heavy_water = Formula::parse("[2]H2O").unwrap();
    assert_eq!(count(&heavy_water, "H", Some(2)), 2);
    assert_eq!(count(&heavy_water, "H", None), 0);
    assert_ne!(heavy_water, Formula::parse("H2O").unwrap());
    assert_eq!(heavy_water.canonical(), "[2]H2O");
    let mixed = Formula::parse("[13]C([2]H)3[12]COH").unwrap();
    assert_eq!(mixed.canonical(), "H[2]H3[12]C[13]CO");
    assert_eq!(Formula::parse(&mixed.canonical()).unwrap(), mixed);
}

#[test]
fn sign_first_charges_are_not_guessed_from_atom_counts() {
    let complex = Formula::parse("[Cu(NH3)4]+2").unwrap();
    assert_eq!(complex.charge(), 2);
    assert_eq!(count(&complex, "Cu", None), 1);
    assert_eq!(count(&complex, "H", None), 12);
    let sulfate = Formula::parse("SO4-2").unwrap();
    assert_eq!(sulfate.charge(), -2);
    assert_eq!(count(&sulfate, "O", None), 4);
    // These are different literal formulas under §13.2. Guessing a presumed
    // intended charge would silently change their compositions.
    let literal = Formula::parse("SO42-").unwrap();
    assert_eq!(literal.charge(), -1);
    assert_eq!(count(&literal, "O", None), 42);
    let doubled = Formula::parse("[Cu(NH3)4]2+").unwrap();
    assert_eq!(doubled.charge(), 1);
    assert_eq!(count(&doubled, "Cu", None), 2);
    assert_eq!(count(&doubled, "H", None), 24);
}

#[test]
fn malformed_inputs_refuse_without_partial_results() {
    for input in [
        "",
        " ",
        "H2O ",
        " H2O",
        "H 2O",
        "h2O",
        "2H2O",
        "Fe0.95O",
        "H0",
        "(H)0",
        "H-1O",
        "H2O.5H2O",
        "H₂O",
        "H2O·",
        "H2O··H2O",
        "·H2O",
        "H2O·0H2O",
        "H2O·5",
        "()",
        "[]",
        "(H]",
        "[H)",
        "Ca(OH2",
        "H)",
        "H]",
        "(NH4+)2",
        "[2]",
        "[2H]",
        "[0]H",
        "[2]h",
        "H++",
        "H+-2",
        "SO4 2-",
        "H\0",
        "H2O\n",
    ] {
        assert_eq!(
            Formula::parse(input).unwrap_err().code,
            RefusalCode::FormulaSyntax,
            "{input:?}"
        );
    }
    for input in ["Xx", "D2O", "Uue", "H2Xx", "[2]Xx"] {
        assert_eq!(
            Formula::parse(input).unwrap_err().code,
            RefusalCode::UnknownElement,
            "{input:?}"
        );
    }
    assert_eq!(
        Formula::parse_bytes(&[0xff, 0xfe]).unwrap_err().code,
        RefusalCode::FormulaSyntax
    );
}

#[test]
fn every_checked_integer_path_refuses_overflow() {
    let maximum = i128::MAX;
    let beyond = maximum as u128 + 1;
    for input in [
        format!("H{beyond}"),
        format!("H{maximum}H"),
        format!("(H{maximum})2"),
        format!("H·{maximum}H2"),
        format!("H+{beyond}"),
        format!("H+{maximum}·H+"),
        format!("H·2H-{maximum}"),
        "[65536]H".to_owned(),
        format!("H{}", "9".repeat(128)),
    ] {
        assert_eq!(
            Formula::parse(&input).unwrap_err().code,
            RefusalCode::Overflow,
            "{input}"
        );
    }
    let min_charge = Formula::parse(&format!("H-{beyond}")).unwrap();
    assert_eq!(min_charge.charge(), i128::MIN);
    assert_eq!(Formula::parse(&min_charge.canonical()).unwrap(), min_charge);
    let max_count = Formula::parse(&format!("H{maximum}")).unwrap();
    assert_eq!(count(&max_count, "H", None), maximum);
}

#[test]
fn parser_enforces_bounded_nesting_and_encoding() {
    let nested = format!(
        "{}H{}",
        "(".repeat(MAX_GROUP_DEPTH),
        ")".repeat(MAX_GROUP_DEPTH)
    );
    assert_eq!(
        Formula::parse(&nested).unwrap(),
        Formula::parse("H").unwrap()
    );
    let too_deep = format!("({nested})");
    assert_eq!(
        Formula::parse(&too_deep).unwrap_err().code,
        RefusalCode::FormulaSyntax
    );
    assert_eq!(
        Formula::parse(&"H".repeat(MAX_FORMULA_BYTES + 1))
            .unwrap_err()
            .code,
        RefusalCode::FormulaSyntax
    );
    assert_eq!(
        Formula::parse(&"H".repeat(MAX_FORMULA_BYTES))
            .unwrap()
            .canonical(),
        "H16384"
    );
    // A compact group must not expand to a successful value that cannot be
    // parsed again under the same bounds.
    let isotopes: String = (1..=500).map(|mass| format!("[{mass}]H")).collect();
    let expanding = format!("({isotopes}){}", i128::MAX);
    assert!(expanding.len() < MAX_FORMULA_BYTES);
    assert_eq!(
        Formula::parse(&expanding).unwrap_err().code,
        RefusalCode::FormulaSyntax
    );
}

#[test]
fn term_group_and_adduct_permutations_are_identical() {
    let spellings = [
        "C6H12O6",
        "H12C6O6",
        "O6H12C6",
        "(CH2O)6",
        "((H2)CO)6",
        "C6·6H2O",
    ];
    let expected = Formula::parse(spellings[0]).unwrap();
    for spelling in spellings {
        let actual = Formula::parse(spelling).unwrap();
        assert_eq!(actual, expected);
        assert_eq!(actual.canonical(), expected.canonical());
        assert_eq!(actual.canonical(), "H12C6O6");
    }
}

#[test]
fn cancelling_large_adduct_charges_are_order_independent() {
    let maximum = i128::MAX;
    let magnitude_minimum = maximum as u128 + 1;
    let positive = Formula::parse(&format!("H+{maximum}·He+·Li-{maximum}")).unwrap();
    assert_eq!(positive.charge(), 1);
    assert_eq!(
        positive,
        Formula::parse(&format!("Li-{maximum}·He+·H+{maximum}")).unwrap()
    );
    let negative = Formula::parse(&format!("H-{magnitude_minimum}·He-·Li+{maximum}")).unwrap();
    assert_eq!(negative.charge(), -2);
    assert_eq!(
        negative,
        Formula::parse(&format!("Li+{maximum}·H-{magnitude_minimum}·He-")).unwrap()
    );
}

#[test]
fn generated_compositions_roundtrip_without_loss() {
    for carbon in 1..=20 {
        for hydrogen in 1..=20 {
            let input = format!("C{carbon}(H{hydrogen}O)3·2[2]H2O+2");
            let parsed = Formula::parse(&input).unwrap();
            let canonical = parsed.canonical();
            assert_eq!(Formula::parse(&canonical).unwrap(), parsed);
            assert_eq!(parsed.charge(), 4);
        }
    }
}

#[test]
fn bounded_arbitrary_bytes_never_panic() {
    let mut seed = 0x5725_5146_79ad_beef_u64;
    for length in 0..128 {
        for _ in 0..32 {
            let bytes: Vec<u8> = (0..length)
                .map(|_| {
                    seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    (seed >> 32) as u8
                })
                .collect();
            if let Ok(parsed) = Formula::parse_bytes(&bytes) {
                assert_eq!(Formula::parse(&parsed.canonical()).unwrap(), parsed);
            }
        }
    }
}

#[test]
fn direct_atomic_counts_have_the_same_domain_as_parsed_formulas() {
    let source = Formula::parse("[13]CH4+").unwrap();
    assert_eq!(
        Formula::from_counts(source.atoms().clone(), 1).unwrap(),
        source
    );
    let key = *source.atoms().keys().next().unwrap();
    for count in [0, -1] {
        assert!(Formula::from_counts([(key, count)].into(), 0).is_err());
    }
    let invalid_isotope = fchem_formula::Atom {
        isotope: Some(0),
        ..key
    };
    assert!(Formula::from_counts([(invalid_isotope, 1)].into(), 0).is_err());
    assert!(Formula::from_counts(Default::default(), 0).is_err());
}
