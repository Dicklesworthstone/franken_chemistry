//! FW-60.05. Formula identity survives re-expression, whereas a K-VER
//! receipt is scoped to the exact definition (including the declared unit).
mod support;

use MolarMassUnit::{GramPerMole, KilogramPerMole};
use fchem_admit::{
    Admitter, Definition, KVerRequest, MolarMassUnit, NoAdmissionCause, Query, RefusalCode,
};
use fchem_elements::{Rational, RationalInterval};
use fchem_formula::Formula;
use support::{Rng, case_seed, honest, master_seed};

fn mass(formula: &str) -> Definition {
    Definition::MolarMass {
        formula: formula.into(),
        unit: GramPerMole,
    }
}

#[test]
fn hydrate_expansion_and_element_permutations_preserve_the_mass() {
    let seed = master_seed(0x6005_0000_0002);
    for i in 0..512 {
        let mut rng = Rng::new(case_seed(seed, i));
        let metals = ["Cu", "Mg", "Zn", "Ni", "Fe", "Ca"];
        let (metal, n) = if i == 0 {
            ("Cu", 5)
        } else {
            (metals[rng.index(metals.len())], 2 + rng.below(99))
        };
        let hydrate = format!("{metal}SO4·{n}H2O");
        let expanded = format!("{metal}SO{}H{}", n + 4, 2 * n);
        let reordered = format!("H{}O{}S{metal}", 2 * n, n + 4);
        let parsed = Formula::parse(&hydrate).unwrap();
        let original = mass(&hydrate).recompute().unwrap();
        for text in [&expanded, &reordered] {
            let other = Formula::parse(text).unwrap();
            assert_eq!(parsed, other, "seed={seed} case={i}");
            let result = mass(text).recompute().unwrap();
            assert_eq!(result.exact, original.exact, "{hydrate} vs {text}");
            assert_eq!(
                (result.lo.to_bits(), result.hi.to_bits()),
                (original.lo.to_bits(), original.hi.to_bits())
            );
            // A spelling-based identity would distinguish equivalent inputs.
            assert_ne!(&hydrate, text);
        }
        // Plant a lost adduct multiplier, while retaining a parseable formula.
        let lost = mass(&format!("{metal}SO4·H2O")).recompute().unwrap();
        assert!(lost.exact.hi() < original.exact.lo(), "{hydrate}");
    }
    println!("hydrate seed={seed} cases=512 spellings=1024 lost_multipliers=512");
}

#[test]
fn exact_round_trip_and_admission_do_not_transfer_between_units() {
    let seed = master_seed(0x6005_0000_0003);
    for i in 0..512 {
        let mut rng = Rng::new(case_seed(seed, i));
        let formula = format!(
            "C{}H{}O{}",
            2 + rng.below(99),
            2 + rng.below(199),
            2 + rng.below(50)
        );
        let grams = mass(&formula);
        let g = grams.recompute().unwrap();
        let convert = Definition::MassUnitConversion {
            value: g.exact,
            from: GramPerMole,
            to: KilogramPerMole,
        };
        let kg = convert.recompute().unwrap();
        let scale = RationalInterval::point(Rational::integer(1000));
        assert_eq!(
            kg.exact.checked_mul(scale).unwrap(),
            g.exact,
            "seed={seed} case={i}"
        );
        let direct = Definition::MolarMass {
            formula,
            unit: KilogramPerMole,
        };
        assert_eq!(direct.recompute().unwrap().exact, kg.exact);
        let back = Definition::MassUnitConversion {
            value: kg.exact,
            from: KilogramPerMole,
            to: GramPerMole,
        };
        assert_eq!(back.recompute().unwrap().exact, g.exact);

        let mut verifier = Admitter::new();
        let policy = verifier.policy();
        let original = honest("mass.g", &grams);
        let admitted = verifier
            .admit_kver(&KVerRequest::new(&original, &grams, policy))
            .unwrap();
        let converted = honest("mass.kg", &convert);
        let new = verifier
            .admit_kver(&KVerRequest::new(&converted, &convert, policy))
            .unwrap();
        let query = Query::matching(new.handle().scope());
        verifier.resolve(new.handle(), &converted, &query).unwrap();
        // An unchanged g/mol certificate offered under kg/mol is not a conversion.
        for target in [&convert, &direct] {
            let denied = verifier
                .admit_kver(&KVerRequest::new(&original, target, policy))
                .unwrap_err();
            assert_eq!(
                denied.code,
                RefusalCode::VerifierDeny,
                "seed={seed} case={i}"
            );
        }
        let stale = verifier
            .resolve(admitted.handle(), &original, &query)
            .unwrap_err();
        assert_eq!(
            stale.code,
            RefusalCode::NoAdmission(NoAdmissionCause::OutOfScope)
        );
    }
    println!("units seed={seed} round_trips=512 mislabels=1024 stale_handles=512");
}
