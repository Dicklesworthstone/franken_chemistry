//! FW-72.03: conservation laws, deficiency and the deficiency-zero verdict of a reaction network.

mod network;

use fchem_elements::{Rational, RefusalCode};
use fchem_formula::Formula;
use fchem_formula::conservation::crnt::{
    MAX_NETWORK_SPECIES, MassActionVerdict, NetworkReaction, NetworkStructure,
};
use network::{analyze, rank_mod_prime, reactions, shape, species};
use std::collections::{BTreeMap, BTreeSet};

/// Feinberg's running example, with formulas that close it.
const TEXTBOOK: [(&str, &str); 5] = [
    ("A", "H2"),
    ("B", "H"),
    ("C", "O"),
    ("D", "H2O"),
    ("E", "HO"),
];
const TEXTBOOK_STEPS: [&str; 4] = ["A = 2 B", "A + C = D", "D > B + E", "B + E > A + C"];

#[test]
fn published_and_hand_worked_networks_have_the_right_structure() {
    let textbook = analyze(&TEXTBOOK, &TEXTBOOK_STEPS).unwrap();
    let one = MassActionVerdict::OnePositiveEquilibrium;
    assert_eq!(shape(&textbook), ((5, 2, 3), 0, true, one));

    let ester = [
        ("acid", "C2H4O2"),
        ("alcohol", "C2H6O"),
        ("ester", "C4H8O2"),
        ("water", "H2O"),
    ];
    let reversible = analyze(&ester, &["ester + water = acid + alcohol"]).unwrap();
    assert_eq!(shape(&reversible), ((2, 1, 1), 0, true, one));
    assert_eq!(reversible.conservation_laws().len(), 3);
    let one_way = analyze(&ester, &["ester + water > acid + alcohol"]).unwrap();
    let none = MassActionVerdict::NoPositiveEquilibrium;
    assert_eq!(shape(&one_way), ((2, 1, 1), 0, false, none));

    // A catalyst is conserved although no element count says so: E + ES, and E - P - S.
    let enzyme = [("E", "CH4"), ("ES", "C2H6O"), ("P", "CH2O"), ("S", "CH2O")];
    let enzyme = analyze(&enzyme, &["E + S = ES", "ES > E + P"]).unwrap();
    assert_eq!(shape(&enzyme), ((3, 1, 2), 0, false, none));
    assert_eq!(enzyme.species(), ["E", "ES", "P", "S"]);
    assert_eq!(enzyme.conservation_laws(), [[1, 1, 0, 0], [1, 0, -1, -1]]);

    // A fed by its isomer X, with a shared intermediate: the shape alone decides nothing.
    let autocatalysis = [("A", "CH2"), ("B", "O"), ("C", "CH2O"), ("X", "CH2")];
    let autocatalysis =
        analyze(&autocatalysis, &["X + A = 2 A", "A + B = C", "C = B + X"]).unwrap();
    let open = MassActionVerdict::NotDecided;
    assert_eq!(shape(&autocatalysis), ((5, 2, 2), 1, true, open));
}

#[test]
fn a_reaction_that_loses_matter_or_charge_refuses_by_name() {
    let foam = [
        ("amine", "C6H7N"),
        ("carbon dioxide", "CO2"),
        ("isocyanate", "C7H5NO"),
        ("water", "H2O"),
    ];
    let step = |products: &[&str]| NetworkReaction {
        id: "blowing".to_owned(),
        reactants: [("isocyanate", 1), ("water", 1)]
            .map(|(s, n)| (s.to_owned(), Rational::integer(n)))
            .to_vec(),
        products: products
            .iter()
            .map(|s| ((*s).to_owned(), Rational::ONE))
            .collect(),
    };
    let run = |products: &[&str]| NetworkStructure::analyze(&species(&foam), &[step(products)]);
    run(&["amine", "carbon dioxide"]).unwrap();
    let refusal = run(&["amine"]).unwrap_err();
    assert_eq!(refusal.code, RefusalCode::CompositionUnclosed);
    assert_eq!(
        refusal.reason,
        "reaction blowing does not balance; it changes C by -1, O by -2"
    );

    for (list, steps, reason) in [
        (
            [("A", "[13]CH4"), ("B", "CH4")],
            ["A > B"],
            "it changes C by 1, [13]C by -1",
        ),
        (
            [("A", "Na+"), ("B", "Na")],
            ["A > B"],
            "it changes net charge by -1",
        ),
        (
            [("A", "CH4"), ("B", "CH4")],
            ["A > Q"],
            "undeclared species Q",
        ),
        (
            [("A", "CH4"), ("B", "CH4")],
            ["A > -1 B"],
            "one positive coefficient for B",
        ),
        (
            [("A", "CH4"), ("B", "CH4")],
            ["A + A > 2 B"],
            "one positive coefficient for A",
        ),
        (
            [("A", "CH4"), ("B", "CH4")],
            ["A > A"],
            "same reactants and products",
        ),
    ] {
        let refusal = analyze(&list, &steps).unwrap_err();
        assert_eq!(refusal.code, RefusalCode::CompositionUnclosed);
        assert!(refusal.reason.contains(reason), "{}", refusal.reason);
    }
}

#[test]
fn limits_and_overflow_refuse() {
    let many: BTreeMap<_, _> = (0..=MAX_NETWORK_SPECIES)
        .map(|i| (format!("S{i}"), Formula::parse("CH2").unwrap()))
        .collect();
    let refusal = NetworkStructure::analyze(&many, &reactions(&["S0 > S1"])).unwrap_err();
    assert_eq!(refusal.code, RefusalCode::Overflow);
    let huge = format!("{} A > {} B", i128::MAX, i128::MAX);
    let refusal = analyze(&[("A", "CH4"), ("B", "CH4")], &[&huge]).unwrap_err();
    assert_eq!(refusal.code, RefusalCode::Overflow);
}

fn next(seed: &mut u64) -> u64 {
    *seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *seed >> 33
}

/// Distinct complexes and linkage classes, by merging labels instead of walking the graph.
fn complexes_and_classes(steps: &[(Vec<i128>, Vec<i128>)]) -> (usize, usize) {
    let mut class: BTreeMap<&[i128], usize> = BTreeMap::new();
    for complex in steps.iter().flat_map(|(from, to)| [from, to]) {
        let next = class.len();
        class.entry(complex).or_insert(next);
    }
    for (from, to) in steps {
        let (keep, merged) = (class[from.as_slice()], class[to.as_slice()]);
        for label in class.values_mut().filter(|label| **label == merged) {
            *label = keep;
        }
    }
    let labels: BTreeSet<_> = class.values().collect();
    (class.len(), labels.len())
}

#[test]
fn the_laws_of_random_networks_are_complete_and_ignore_declaration_order() {
    let mut seed = 72_03;
    let mut deficiencies = BTreeMap::new();
    let mut refused = 0;
    for _ in 0..500 {
        let count = 3 + (next(&mut seed) % 7) as usize;
        let names: Vec<String> = (0..count).map(|i| format!("S{i}")).collect();
        // Isomers, so a reaction closes whenever both sides hold the same number of molecules.
        let table: BTreeMap<_, _> = names
            .iter()
            .map(|n| (n.clone(), Formula::parse("CH2").unwrap()))
            .collect();
        let mut steps = Vec::new();
        while steps.len() < 1 + count / 2 {
            let mut draw = || {
                let mut side = vec![0_i128; count];
                for _ in 0..2 {
                    side[next(&mut seed) as usize % count] += 1;
                }
                side
            };
            let (from, to) = (draw(), draw());
            if from != to {
                steps.push((from, to));
            }
        }
        let side = |x: &[i128]| -> Vec<_> {
            let used = names.iter().zip(x).filter(|(_, n)| **n > 0);
            used.map(|(name, n)| (name.clone(), Rational::integer(*n)))
                .collect()
        };
        let mut network: Vec<_> = steps
            .iter()
            .enumerate()
            .map(|(i, (from, to))| NetworkReaction {
                id: i.to_string(),
                reactants: side(from),
                products: side(to),
            })
            .collect();
        let found = NetworkStructure::analyze(&table, &network).unwrap();
        let change: Vec<Vec<i128>> = steps
            .iter()
            .map(|(from, to)| to.iter().zip(from).map(|(a, b)| a - b).collect())
            .collect();
        for law in found.conservation_laws() {
            for row in &change {
                assert_eq!(law.iter().zip(row).map(|(a, b)| a * b).sum::<i128>(), 0);
            }
        }
        let (complexes, classes) = complexes_and_classes(&steps);
        assert_eq!(found.complexes(), complexes);
        assert_eq!(found.linkage_classes(), classes);
        assert_eq!(found.deficiency() + classes + found.rank(), complexes);
        *deficiencies.entry(found.deficiency()).or_insert(0) += 1;
        assert_eq!(found.conservation_laws().len(), count - found.rank());
        assert_eq!(
            rank_mod_prime(found.conservation_laws().to_vec()),
            count - found.rank()
        );

        // Holding S0 and S1 removes their columns, unless some reaction only turns one into the other.
        let held = names[..2].iter().cloned().collect();
        let open = NetworkStructure::analyze_open(&table, &held, &network);
        let rest: Vec<Vec<i128>> = change.iter().map(|row| row[2..].to_vec()).collect();
        assert_eq!(found.rank(), rank_mod_prime(change));
        if rest.iter().any(|row| row.iter().all(|x| *x == 0)) {
            let refusal = open.unwrap_err();
            assert!(refusal.reason.contains("only held species"), "{refusal}");
            refused += 1;
        } else {
            let open = open.unwrap();
            let cut: Vec<_> = steps
                .iter()
                .map(|(from, to)| (from[2..].to_vec(), to[2..].to_vec()))
                .collect();
            let shape = (open.complexes(), open.linkage_classes());
            assert_eq!(shape, complexes_and_classes(&cut));
            assert_eq!(open.rank(), rank_mod_prime(rest));
        }

        network.reverse();
        for reaction in &mut network {
            reaction.reactants.reverse();
        }
        assert_eq!(NetworkStructure::analyze(&table, &network).unwrap(), found);
    }
    println!(
        "seed 7203, 500 networks by deficiency: {deficiencies:?}; {refused} refused when held"
    );
    assert!(deficiencies.len() > 1 && refused > 0);
}

/// Mass-action rates of the textbook network, species in the order A, B, C, D, E.
fn textbook_rate(c: [f64; 5], k: [f64; 6]) -> [f64; 5] {
    let [a, b, o, d, e] = c;
    let dimer = k[0] * a - k[1] * b * b;
    let bind = k[2] * a * o - k[3] * d;
    let (split, close) = (k[4] * d, k[5] * b * e);
    [
        close - dimer - bind,
        2.0 * dimer + split - close,
        close - bind,
        bind - split,
        split - close,
    ]
}

fn step(c: [f64; 5], k: [f64; 6], h: f64) -> [f64; 5] {
    let shifted = |d: [f64; 5], by: f64| std::array::from_fn(|i| c[i] + by * d[i]);
    let k1 = textbook_rate(c, k);
    let k2 = textbook_rate(shifted(k1, h / 2.0), k);
    let k3 = textbook_rate(shifted(k2, h / 2.0), k);
    let k4 = textbook_rate(shifted(k3, h), k);
    std::array::from_fn(|i| c[i] + h / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]))
}

#[test]
fn a_deficiency_zero_network_settles_to_one_state_and_its_free_energy_never_rises() {
    let verdict = analyze(&TEXTBOOK, &TEXTBOOK_STEPS)
        .unwrap()
        .mass_action_verdict();
    assert_eq!(verdict, MassActionVerdict::OnePositiveEquilibrium);
    let mut seed = 2019;
    for _ in 0..8 {
        let k: [f64; 6] = std::array::from_fn(|_| 0.3 + (next(&mut seed) % 1000) as f64 / 400.0);
        // Both starts hold 5 hydrogen and 2 oxygen atoms.
        let starts = [[1.0, 1.5, 1.0, 0.5, 0.5], [0.2, 2.4, 0.4, 0.6, 1.0]];
        let end = |start| (0..40_000).fold(start, |c, _| step(c, k, 0.005));
        let (one, other): ([f64; 5], [f64; 5]) = (end(starts[0]), end(starts[1]));
        for (x, y) in one.iter().zip(&other) {
            assert!(*x > 0.0 && (x - y).abs() < 1e-9, "{one:?} {other:?}");
        }
        let energy = |c: [f64; 5]| -> f64 {
            c.iter()
                .zip(&one)
                .map(|(c, at)| c * ((c / at).ln() - 1.0) + at)
                .sum()
        };
        let mut c = starts[1];
        for _ in 0..2_000 {
            let after = step(c, k, 0.005);
            assert!(energy(after) <= energy(c) + 1e-13, "{c:?}");
            c = after;
        }
        assert!(energy(starts[1]) > 1e-3 && energy(one).abs() < 1e-12);
    }
}
