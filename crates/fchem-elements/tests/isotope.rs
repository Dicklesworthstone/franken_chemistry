//! BD-551.02: isotope-specific masses from the pinned nuclide-mass table; the ordinary and the `[2]H`-labelled formula
//! carry distinct molar-mass claims; an isotope without a row refuses `FCHEM-ID-UNKNOWN-ELEMENT`.
//!
//! Green proves: the AME2020 table loads under its pin with one provenance row and one independent check row per value
//! (the loader refuses any difference), the rowed elements' sets equal CIAAW's listed isotopes for them, and each
//! standard atomic-weight interval lies between its lightest and heaviest stable nuclide; ordinary and labelled
//! 1,4-butanediol and ethanol give distinct claims (disjoint enclosures, different bases, the labelled one naming the
//! nuclide table), each enclosing its point value; unrowed isotopes refuse; over 1,000 seeded formulas, relabelling one
//! atom always changes the claim; planted table defects refuse the whole table.
//! Green does NOT prove: that any sample is enriched or how much (a label is the requester's statement of which nuclide
//! an atom is), purity, identity, or nuclide masses beyond the nine rowed ones.

mod support;

use fchem_elements::isotope::{
    AtomKey, IsotopicDeclaration, LabelledCounts, MassBasis, MolarMassClaim, molar_mass_claim,
    ordinary_molar_mass_claim,
};
use fchem_elements::molar_mass::{ElementCounts, MolarMassUnit};
use fchem_elements::nuclide::{
    NUCLIDE_PACK_BLAKE3_HEX, NUCLIDE_PACK_FILE, NUCLIDE_PACK_TEXT, NuclideMassTable,
};
use fchem_elements::table::{AtomicWeightTable, PACK_TEXT};
use fchem_elements::{Element, Rational, RationalInterval, RefusalCode};
use std::collections::BTreeSet;
use std::time::Instant;
use support::log56::{Line, b3, seed};
use support::{Rng, json_str, master_seed};

const BEAD: &str = "BD-551.02";

fn el(symbol: &str) -> Element {
    Element::parse(symbol).unwrap()
}

fn r(text: &str) -> Rational {
    text.parse().unwrap()
}

fn tables() -> (&'static AtomicWeightTable, &'static NuclideMassTable) {
    (
        AtomicWeightTable::pinned().expect("atomic-weight pack"),
        NuclideMassTable::pinned().expect("nuclide-mass table"),
    )
}

/// Parse a tiny labelled formula of the form `C4[2]H2H8O2` (no groups, no charge): enough for these fixtures.
fn counts(formula: &str) -> LabelledCounts {
    let bytes = formula.as_bytes();
    let mut out = LabelledCounts::new();
    let mut i = 0;
    while i < bytes.len() {
        let mut mass = None;
        if bytes[i] == b'[' {
            let end = formula[i..].find(']').unwrap() + i;
            mass = Some(formula[i + 1..end].parse::<u16>().unwrap());
            i = end + 1;
        }
        let start = i;
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_lowercase() {
            i += 1;
        }
        let element = el(&formula[start..i]);
        let digits = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        let n: i128 = if digits == i {
            1
        } else {
            formula[digits..i].parse().unwrap()
        };
        *out.entry(AtomKey {
            element,
            mass_number: mass,
        })
        .or_insert(0) += n;
    }
    out
}

fn claim(formula: &str, declared: &IsotopicDeclaration) -> MolarMassClaim {
    let (table, nuclides) = tables();
    molar_mass_claim(
        table,
        nuclides,
        &counts(formula),
        declared,
        MolarMassUnit::GramPerMole,
    )
    .unwrap_or_else(|e| panic!("{formula}: {e}"))
}

/// A point value under the tables: each labelled atom at its nuclide's printed value, each unlabelled atom at the
/// midpoint of its standard interval (a point inside it), times `M_u`'s value.
fn point_value(formula: &str) -> Rational {
    let (table, nuclides) = tables();
    let mut sum = Rational::ZERO;
    for (key, n) in counts(formula) {
        let w = match key.mass_number {
            Some(a) => nuclides.mass(key.element, a).unwrap().value,
            None => {
                let i = table.standard_atomic_weight(key.element).unwrap().interval;
                i.lo()
                    .checked_add(i.hi())
                    .unwrap()
                    .checked_div(Rational::integer(2))
                    .unwrap()
            }
        };
        sum = sum
            .checked_add(Rational::integer(n).checked_mul(w).unwrap())
            .unwrap();
    }
    sum.checked_mul(table.molar_mass_constant().value).unwrap()
}

/// Unit: the pinned table loads with its provenance and check rows, under its pin, and agrees with the CIAAW pack.
#[test]
fn the_nuclide_table_loads_sourced_and_consistent_with_the_atomic_weight_pack() {
    let started = Instant::now();
    let (table, nuclides) = tables();
    assert_eq!(nuclides.digest().to_hex(), NUCLIDE_PACK_BLAKE3_HEX);
    assert_eq!(
        nuclides.digest(),
        fs_blake3::hash_bytes(NUCLIDE_PACK_TEXT.as_bytes())
    );
    let on_disk = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("data")
            .join(NUCLIDE_PACK_FILE),
    )
    .unwrap();
    assert_eq!(on_disk, NUCLIDE_PACK_TEXT.as_bytes());
    assert_eq!(nuclides.coverage_k(), Rational::integer(6));
    assert!(nuclides.meta("coverage_basis").unwrap().contains("k = 6"));
    assert_eq!(
        nuclides.source("ame2020-mas").unwrap().url,
        "https://www-nds.iaea.org/amdc/ame2020/mass_1.mas20.txt"
    );
    let rowed: Vec<_> = nuclides.masses().collect();
    assert_eq!(rowed.len(), 9, "H, C, N and O stable sets");
    for m in &rowed {
        assert_eq!(m.provenance.source_id, "ame2020-mas");
        assert_eq!(m.check.source_id, "ciaaw-am-2021");
        let k = nuclides.coverage_k();
        let half = m.standard_uncertainty.checked_mul(k).unwrap();
        assert_eq!(
            m.interval,
            RationalInterval::new(
                m.value.checked_sub(half).unwrap(),
                m.value.checked_add(half).unwrap()
            )
            .unwrap()
        );
    }
    // Transcribed values (AME2020 mass_1.mas20, micro-u): spot checks of the printed text and its exact reading.
    let d = nuclides.mass(el("H"), 2).unwrap();
    assert_eq!(d.printed, "2014101.777844");
    assert_eq!(d.value, r("2.014101777844"));
    assert_eq!(d.standard_uncertainty, r("0.000000000015"));
    let c12 = nuclides.mass(el("C"), 12).unwrap();
    assert_eq!(
        c12.interval,
        RationalInterval::point(Rational::integer(12)),
        "12C is exactly 12 Da"
    );
    // The rowed set of each element is CIAAW's listed natural set, and the standard atomic weight lies between the
    // lightest and the heaviest stable nuclide.
    let elements: BTreeSet<Element> = rowed.iter().map(|m| m.label.element).collect();
    for element in elements {
        let numbers: Vec<u16> = rowed
            .iter()
            .filter(|m| m.label.element == element)
            .map(|m| m.label.mass_number)
            .collect();
        let (listed, _) = table.isotopes(element).unwrap();
        assert_eq!(numbers, listed, "{element}: rowed set = CIAAW's listed set");
        let lightest = nuclides.mass(element, numbers[0]).unwrap().interval.lo();
        let heaviest = nuclides
            .mass(element, *numbers.last().unwrap())
            .unwrap()
            .interval
            .hi();
        let w = table.standard_atomic_weight(element).unwrap().interval;
        assert!(lightest <= w.lo() && w.hi() <= heaviest, "{element}: {w}");
    }
    let line = Line::check(BEAD, "isotope/table", started)
        .input("nuclides", b3(NUCLIDE_PACK_TEXT.as_bytes()))
        .input("pack", b3(PACK_TEXT.as_bytes()))
        .extra("nuclides", rowed.len().to_string())
        .extra("table", json_str(&nuclides.stamp().display()))
        .render();
    support::emit("bd551_02_table.jsonl", &[line]);
}

/// Unit (planted): table defects refuse the whole table; the honest table loads.
#[test]
fn planted_nuclide_table_defects_refuse_the_whole_table() {
    let started = Instant::now();
    let text = NUCLIDE_PACK_TEXT;
    let drop = |prefix: &str| -> String {
        let kept: Vec<&str> = text.lines().filter(|l| !l.starts_with(prefix)).collect();
        assert_eq!(kept.len() + 1, text.lines().count(), "{prefix:?}");
        format!("{}\n", kept.join("\n"))
    };
    let plants = [
        ("no-provenance-row", drop("provenance\tH\t2\t")),
        ("no-check-row", drop("check\tO\t17\t")),
        (
            "check-disagrees",
            text.replace(
                "check\tH\t2\t2.014101777844\t",
                "check\tH\t2\t2.014101777845\t",
            ),
        ),
        (
            "value-retyped",
            text.replace("2014101.777844", "2014101.778"),
        ),
        (
            "wrong-symbol",
            text.replace("nuclide\t8\tO\t16\t", "nuclide\t8\tF\t16\t"),
        ),
        (
            "unit-mislabel",
            text.replace("meta\tunit\tmicro-u", "meta\tunit\tu"),
        ),
        ("no-coverage", drop("meta\tcoverage_k\t")),
        (
            "duplicate-nuclide",
            format!("{text}nuclide\t1\tH\t1\t1007825.031898\t0.000014\n"),
        ),
    ];
    let mut lines = Vec::new();
    for (case, planted) in &plants {
        assert_ne!(planted, text, "{case}: the plant must change the text");
        let refusal = NuclideMassTable::parse(planted).unwrap_err();
        assert_eq!(refusal.code, RefusalCode::UnknownElement, "{case}");
        assert!(
            refusal.reason.starts_with("nuclide-mass table refused"),
            "{case}: {}",
            refusal.reason
        );
        lines.push(
            Line::check(BEAD, format!("isotope/table-{case}"), started)
                .input("nuclides", b3(planted.as_bytes()))
                .refusal(Some(refusal.code.as_str()))
                .extra("reason", json_str(&refusal.reason))
                .render(),
        );
    }
    let refusal = NuclideMassTable::parse_with_digest(text, "").unwrap_err();
    assert!(refusal.reason.contains("no pinned content hash"));
    assert!(NuclideMassTable::parse_with_digest(text, NUCLIDE_PACK_BLAKE3_HEX).is_ok());
    support::emit("bd551_02_table_plants.jsonl", &lines);
}

/// Unit (G-ID-92's distinct-claims input): ordinary and `[2]H`-labelled 1,4-butanediol, and C2H6O with and without
/// `[2]H`, give distinct claims with distinct provenance, each enclosing its point value.
#[test]
fn ordinary_and_deuterated_formulas_give_distinct_claims_each_enclosing_its_point_value() {
    let started = Instant::now();
    let (table, nuclides) = tables();
    let mut lines = Vec::new();
    for (ordinary, labelled) in [
        ("C4H10O2", "C4H8[2]H2O2"),
        ("C4H10O2", "C4[2]H10O2"),
        ("C2H6O", "C2[2]H6O"),
        ("C2H6O", "C2H5[2]HO"),
    ] {
        let plain = claim(ordinary, &IsotopicDeclaration::Undeclared);
        let heavy = claim(labelled, &IsotopicDeclaration::Undeclared);
        assert_ne!(plain, heavy, "{ordinary} vs {labelled}: one claim");
        assert_eq!(plain.basis, MassBasis::StandardAtomicWeights);
        match &heavy.basis {
            MassBasis::IsotopeSpecific {
                nuclides: stamp,
                labels,
            } => {
                assert_eq!(stamp, &nuclides.stamp(), "{labelled}");
                let d = labels
                    .iter()
                    .find(|(l, _)| l.element == el("H") && l.mass_number == 2)
                    .map(|(_, n)| *n);
                assert!(d.is_some_and(|n| n > 0), "{labelled}: {labels:?}");
            }
            other => panic!("{labelled}: {other:?}"),
        }
        // Both name the atomic-weight table version, hash and predicate.
        assert_eq!(plain.pack, table.metadata());
        assert_eq!(heavy.pack, table.metadata());
        // Disjoint enclosures: one more neutron per labelled H moves the mass by about 1 g/mol each.
        let (a, b) = (plain.enclosure.exact(), heavy.enclosure.exact());
        assert!(a.hi() < b.lo(), "{ordinary} {a} vs {labelled} {b}");
        for (formula, c) in [(ordinary, &plain), (labelled, &heavy)] {
            let p = point_value(formula);
            assert!(
                c.enclosure.contains(p),
                "{formula}: point {p} outside {}",
                c.enclosure.exact()
            );
            let f = c.enclosure.enclosure();
            assert!(
                fchem_elements::molar_mass::f64_at_or_below(c.enclosure.exact().lo()).unwrap()
                    >= f.lo()
                    && fchem_elements::molar_mass::f64_at_or_above(c.enclosure.exact().hi())
                        .unwrap()
                        <= f.hi(),
                "{formula}: the f64 enclosure contains the exact one"
            );
        }
        lines.push(
            Line::check(BEAD, format!("isotope/distinct/{labelled}"), started)
                .input("pack", b3(PACK_TEXT.as_bytes()))
                .input("nuclides", b3(NUCLIDE_PACK_TEXT.as_bytes()))
                .extra("ordinary", json_str(&format!("{ordinary} {}", a)))
                .extra("labelled", json_str(&format!("{labelled} {}", b)))
                .extra("conditions", json_str(&heavy.conditions()))
                .render(),
        );
    }
    // The unlabelled path is the BD-032 molar mass exactly.
    let mut plain = ElementCounts::new();
    plain.insert(el("C"), 4);
    plain.insert(el("H"), 10);
    plain.insert(el("O"), 2);
    let ordinary = ordinary_molar_mass_claim(table, &plain, MolarMassUnit::GramPerMole).unwrap();
    assert_eq!(ordinary, claim("C4H10O2", &IsotopicDeclaration::Undeclared));
    support::emit("bd551_02_distinct.jsonl", &lines);
}

/// Unit (planted): an isotope absent from the pinned nuclide-mass table refuses `FCHEM-ID-UNKNOWN-ELEMENT`, naming it;
/// no standard atomic weight is substituted.
#[test]
fn an_isotope_without_a_row_refuses_unknown_element() {
    let started = Instant::now();
    let (table, nuclides) = tables();
    let mut lines = Vec::new();
    for (formula, isotope) in [
        ("C2H5[3]HO", "[3]H"),
        ("[14]CH4", "[14]C"),
        ("[235]UF6", "[235]U"),
        ("[13]NH3", "[13]N"),
        ("C2H6[19]O", "[19]O"),
    ] {
        let refusal = molar_mass_claim(
            table,
            nuclides,
            &counts(formula),
            &IsotopicDeclaration::Undeclared,
            MolarMassUnit::GramPerMole,
        )
        .unwrap_err();
        assert_eq!(refusal.code, RefusalCode::UnknownElement, "{formula}");
        assert!(
            refusal.reason.contains(isotope),
            "{formula}: {}",
            refusal.reason
        );
        lines.push(
            Line::check(BEAD, format!("isotope/unrowed/{isotope}"), started)
                .input("nuclides", b3(NUCLIDE_PACK_TEXT.as_bytes()))
                .refusal(Some(refusal.code.as_str()))
                .extra("formula", json_str(formula))
                .render(),
        );
    }
    support::emit("bd551_02_unrowed.jsonl", &lines);
}

/// Property: over 1,000 seeded random formulas over the rowed elements, relabelling one atom with a rowed isotope of
/// its element always changes the claim (basis and exact enclosure), never giving the unlabelled formula's claim. A
/// failing case prints its seed, both formulas and both claims. Replay with `FCHEM_TEST_SEED`.
#[test]
fn relabelling_any_atom_with_an_isotope_changes_the_claim() {
    let started = Instant::now();
    let master = master_seed(0x0551_0002);
    let mut rng = Rng::new(master);
    let (_, nuclides) = tables();
    let rowed: Vec<(Element, u16)> = nuclides
        .masses()
        .map(|m| (m.label.element, m.label.mass_number))
        .collect();
    let elements: Vec<Element> = rowed
        .iter()
        .map(|(e, _)| *e)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    const CASES: u64 = 1_000;
    for case in 0..CASES {
        let mut formula = LabelledCounts::new();
        for element in &elements {
            if rng.below(4) > 0 {
                formula.insert(AtomKey::unlabelled(*element), rng.range(1, 30));
            }
        }
        if formula.is_empty() {
            formula.insert(AtomKey::unlabelled(elements[0]), 1);
        }
        let present: Vec<Element> = formula.keys().map(|k| k.element).collect();
        let target = present[rng.below(present.len() as u64) as usize];
        let isotopes: Vec<u16> = rowed
            .iter()
            .filter(|(e, _)| *e == target)
            .map(|(_, a)| *a)
            .collect();
        let a = isotopes[rng.below(isotopes.len() as u64) as usize];
        let mut relabelled = formula.clone();
        *relabelled.get_mut(&AtomKey::unlabelled(target)).unwrap() -= 1;
        *relabelled.entry(AtomKey::labelled(target, a)).or_insert(0) += 1;
        let (table, nuclides) = tables();
        let unit = MolarMassUnit::GramPerMole;
        let before = molar_mass_claim(
            table,
            nuclides,
            &formula,
            &IsotopicDeclaration::Undeclared,
            unit,
        )
        .unwrap_or_else(|e| panic!("seed {master} case {case}: {formula:?}: {e}"));
        let after = molar_mass_claim(
            table,
            nuclides,
            &relabelled,
            &IsotopicDeclaration::Undeclared,
            unit,
        )
        .unwrap_or_else(|e| panic!("seed {master} case {case}: {relabelled:?}: {e}"));
        let fail = || {
            format!(
                "seed {master} case {case}: {formula:?} -> {relabelled:?}: claims {:?} / {:?}",
                before, after
            )
        };
        assert_ne!(before, after, "{}", fail());
        assert!(
            after.is_isotope_specific() && !before.is_isotope_specific(),
            "{}",
            fail()
        );
        assert_ne!(
            before.enclosure.exact(),
            after.enclosure.exact(),
            "{}",
            fail()
        );
    }
    let line = Line::check(BEAD, "isotope/relabel-property", started)
        .input("nuclides", b3(NUCLIDE_PACK_TEXT.as_bytes()))
        .input("pack", b3(PACK_TEXT.as_bytes()))
        .input("seed", seed(master))
        .extra("cases", CASES.to_string())
        .render();
    support::emit("bd551_02_relabel.jsonl", &[line]);
}
