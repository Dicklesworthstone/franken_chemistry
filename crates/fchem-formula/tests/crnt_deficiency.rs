//! FW-72.04: known structures of real networks, planted conservation leaks, and species held at fixed amounts.

mod network;

use fchem_elements::{RefusalCode, Result};
use fchem_formula::conservation::crnt::{MassActionVerdict, NetworkStructure};
use network::{analyze, rank_mod_prime, reactions, shape, species};

const ESTER: [(&str, &str); 4] = [
    ("acid", "C2H4O2"),
    ("alcohol", "C2H6O"),
    ("ester", "C4H8O2"),
    ("water", "H2O"),
];
/// Phenyl isocyanate with methanol, and with water through diphenylurea.
const FOAM: [(&str, &str); 6] = [
    ("CO2", "CO2"),
    ("alcohol", "CH4O"),
    ("isocyanate", "C7H5NO"),
    ("urea", "C13H12N2O"),
    ("urethane", "C8H9NO2"),
    ("water", "H2O"),
];

fn hold(list: &[(&str, &str)], held: &[&str], steps: &[&str]) -> Result<NetworkStructure> {
    let held = held.iter().map(|name| (*name).to_owned()).collect();
    NetworkStructure::analyze_open(&species(list), &held, &reactions(steps))
}

#[test]
fn the_laws_of_ester_hydrolysis_are_its_element_counts() {
    let found = analyze(&ESTER, &["ester + water = acid + alcohol"]).unwrap();
    let one = MassActionVerdict::OnePositiveEquilibrium;
    assert_eq!(shape(&found), ((2, 1, 1), 0, true, one));
    // C, H and O in the order acid, alcohol, ester, water. Adding them to the laws adds no direction.
    let elements = [[2, 2, 4, 0], [4, 6, 8, 2], [2, 1, 2, 1]].map(Vec::from);
    let laws = found.conservation_laws();
    assert_eq!(laws.len(), 3);
    assert_eq!(rank_mod_prime(elements.to_vec()), 3);
    assert_eq!(rank_mod_prime([laws, &elements].concat()), 3);
}

#[test]
fn irreversible_foaming_has_deficiency_zero_and_no_positive_equilibrium() {
    let steps = [
        "alcohol + isocyanate > urethane",
        "2 isocyanate + water > urea + CO2",
    ];
    let found = analyze(&FOAM, &steps).unwrap();
    let none = MassActionVerdict::NoPositiveEquilibrium;
    assert_eq!(shape(&found), ((4, 2, 2), 0, false, none));
    assert_eq!(found.conservation_laws().len(), FOAM.len() - 2);
}

#[test]
fn a_dropped_water_or_carbon_dioxide_is_reported_element_by_element() {
    for (list, step, reason) in [
        (
            &ESTER[..],
            "ester > acid + alcohol",
            "it changes H by 2, O by 1",
        ),
        (
            &FOAM,
            "2 isocyanate + water > urea",
            "it changes C by -1, O by -2",
        ),
    ] {
        let refusal = analyze(list, &[step]).unwrap_err();
        assert_eq!(refusal.code, RefusalCode::CompositionUnclosed);
        assert!(refusal.reason.ends_with(reason), "{}", refusal.reason);
    }
}

#[test]
fn deficiency_one_networks_get_no_deficiency_zero_verdict() {
    let open = MassActionVerdict::NotDecided;
    let isomers = [("A", "CH2"), ("B", "CH2"), ("X", "CH2")];
    let closed = analyze(&isomers[..2], &["A + B = 2 B", "A = B"]).unwrap();
    assert_eq!(shape(&closed), ((4, 2, 1), 1, true, open));

    // Schlögl's network: deficiency zero while its feeds A and B run down, one when they are held.
    let schloegl = ["A + 2 X = 3 X", "X = B"];
    let free = analyze(&isomers, &schloegl).unwrap();
    let one = MassActionVerdict::OnePositiveEquilibrium;
    assert_eq!(shape(&free), ((4, 2, 2), 0, true, one));
    assert_eq!(hold(&isomers, &[], &schloegl).unwrap(), free);
    let held = hold(&isomers, &["A", "B"], &schloegl).unwrap();
    assert_eq!(shape(&held), ((4, 2, 1), 1, true, open));
    assert_eq!(held.species(), ["X"]);
    assert!(held.conservation_laws().is_empty());
    // "One equilibrium" would be false here: at rates 6, 1, 11 and 6 the amounts 1, 2 and 3 are all steady.
    for x in 1..=3_i32 {
        assert_eq!(6 * x.pow(2) - x.pow(3) - 11 * x + 6, 0);
    }
}

#[test]
fn a_held_species_still_counts_in_every_balance() {
    let step = "ester + water = acid + alcohol";
    let humid = hold(&ESTER, &["water"], &[step]).unwrap();
    assert_eq!(humid.species(), ["acid", "alcohol", "ester"]);
    assert_eq!(humid.conservation_laws(), [[1, -1, 0], [1, 0, 1]]);

    let everything = ["acid", "alcohol", "ester", "water"];
    for (held, step, reason) in [
        (
            &["water"][..],
            "ester > acid + alcohol",
            "it changes H by 2, O by 1",
        ),
        (&["vapour"], step, "held species vapour is not declared"),
        (&everything, step, "a species whose amount can change"),
    ] {
        let refusal = hold(&ESTER, held, &[step]).unwrap_err();
        assert_eq!(refusal.code, RefusalCode::CompositionUnclosed);
        assert!(refusal.reason.contains(reason), "{}", refusal.reason);
    }
    let isomers = [("A", "CH2"), ("B", "CH2"), ("C", "CH2")];
    let refusal = hold(&isomers, &["A", "B"], &["A + C > B + C"]).unwrap_err();
    assert!(refusal.reason.contains("changes only held species"));
}
