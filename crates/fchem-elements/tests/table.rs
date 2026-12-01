//! BD-032.01 and BD-032.02: the pinned atomic-weight pack and its loader.
//!
//! Green proves: the pinned pack parses; every element has a weight with provenance or an explicit absent row; the
//! digest matches the pin (and b3sum's); the transcribed values agree with an independent reference (the IUPAC abridged
//! table, from the checker's own knowledge, never from the transcription); and each planted defect refuses.
//! Green does NOT prove: that the transcription matches the live CIAAW page today (the second-agent CGO-03 check is
//! recorded in the pack metadata, not re-run here), or anything about a physical sample.

mod support;

use fchem_elements::table::{
    AtomicWeightTable, IsotopeListing, PACK_BLAKE3_HEX, PACK_FILE, PACK_TEXT, WeightForm,
};
use fchem_elements::{Element, Rational, RationalInterval, RefusalCode};
use std::time::Instant;

fn r(text: &str) -> Rational {
    text.parse().unwrap()
}

fn el(symbol: &str) -> Element {
    Element::parse(symbol).unwrap()
}

fn table() -> &'static AtomicWeightTable {
    AtomicWeightTable::pinned().expect("the pinned pack loads")
}

#[test]
fn every_weighted_element_loads_with_its_interval_and_provenance_row() {
    let started = Instant::now();
    let table = table();
    let weights: Vec<_> = table.weights().collect();
    assert_eq!(
        weights.len(),
        84,
        "CIAAW gives standard atomic weights for 84 elements"
    );
    assert_eq!(table.absent().count(), 34);
    for weight in &weights {
        assert!(
            weight.interval.lo() < weight.interval.hi(),
            "{}",
            weight.element
        );
        assert_eq!(weight.provenance.source_id, "ciaaw-saw-2024");
        assert_eq!(
            weight.provenance.locator,
            format!(
                "standard atomic weight table row Z={}",
                weight.element.atomic_number()
            )
        );
    }
    for number in 1..=118u8 {
        let element = Element::from_atomic_number(number).unwrap();
        let weighted = table.standard_atomic_weight(element).is_ok();
        let absent = table.absent().any(|e| e == element);
        assert!(
            weighted != absent,
            "{element} must be exactly one of weighted or absent"
        );
    }
    let line = support::LogLine {
        bead: "BD-032.02",
        journey: None,
        stage: "elements/table/all-elements-load",
        inputs: format!("{{\"pack_blake3\":{}}}", support::json_str(PACK_BLAKE3_HEX)),
        outcome: "\"pass\"".to_owned(),
        refusal: None,
        started,
    };
    support::emit("bd-032.02-table.jsonl", &[line.render()]);
}

#[test]
fn published_intervals_stay_intervals_and_uncertainty_values_become_their_interval() {
    let table = table();
    let h = table.standard_atomic_weight(el("H")).unwrap();
    assert_eq!(h.form, WeightForm::Interval);
    assert_eq!(h.printed, "[1.00784, 1.00811]");
    assert_eq!(
        h.interval,
        RationalInterval::new(r("1.00784"), r("1.00811")).unwrap()
    );

    let he = table.standard_atomic_weight(el("He")).unwrap();
    assert_eq!(
        he.form,
        WeightForm::ValueWithUncertainty {
            value: r("4.002602"),
            uncertainty: r("0.000002")
        }
    );
    assert_eq!(
        he.interval,
        RationalInterval::new(r("4.002600"), r("4.002604")).unwrap()
    );

    // Two-digit uncertainty: 173.045(10) is 173.045 ± 0.010.
    let yb = table.standard_atomic_weight(el("Yb")).unwrap();
    assert_eq!(
        yb.interval,
        RationalInterval::new(r("173.035"), r("173.055")).unwrap()
    );

    let f = table.standard_atomic_weight(el("F")).unwrap();
    assert_eq!(
        f.interval,
        RationalInterval::new(r("18.998403157"), r("18.998403167")).unwrap()
    );

    // The 2024 revisions the source page names.
    assert_eq!(
        table.standard_atomic_weight(el("Gd")).unwrap().printed,
        "157.249(2)"
    );
    assert_eq!(
        table.standard_atomic_weight(el("Lu")).unwrap().printed,
        "174.96669(5)"
    );
    assert_eq!(
        table.standard_atomic_weight(el("Zr")).unwrap().printed,
        "91.222(3)"
    );
}

/// Independent numerical check (CGO-03 style): IUPAC's abridged standard atomic weights, recalled by the checker
/// and not taken from the transcription, must agree with each pinned interval within the abridged value's own
/// rounding (half a unit in its last digit).
#[test]
fn abridged_values_agree_with_every_checked_interval_within_their_rounding() {
    let abridged = [
        ("H", "1.0080"),
        ("He", "4.0026"),
        ("Li", "6.94"),
        ("Be", "9.0122"),
        ("B", "10.81"),
        ("C", "12.011"),
        ("N", "14.007"),
        ("O", "15.999"),
        ("F", "18.998"),
        ("Ne", "20.180"),
        ("Na", "22.990"),
        ("Mg", "24.305"),
        ("Al", "26.982"),
        ("Si", "28.085"),
        ("P", "30.974"),
        ("S", "32.06"),
        ("Cl", "35.45"),
        ("Ar", "39.95"),
        ("K", "39.098"),
        ("Ca", "40.078"),
        ("Ti", "47.867"),
        ("Cr", "51.996"),
        ("Mn", "54.938"),
        ("Fe", "55.845"),
        ("Co", "58.933"),
        ("Ni", "58.693"),
        ("Cu", "63.546"),
        ("Zn", "65.38"),
        ("Br", "79.904"),
        ("Ag", "107.87"),
        ("Sn", "118.71"),
        ("I", "126.90"),
        ("Ba", "137.33"),
        ("Pt", "195.08"),
        ("Au", "196.97"),
        ("Hg", "200.59"),
        ("Pb", "207.2"),
        ("U", "238.03"),
    ];
    let table = table();
    for (symbol, value) in abridged {
        let places = value.split_once('.').map_or(0, |(_, f)| f.len()) as u32;
        let half_unit = Rational::new(5, 10_i128.pow(places + 1)).unwrap();
        let a = r(value);
        let widened = RationalInterval::new(
            a.checked_sub(half_unit).unwrap(),
            a.checked_add(half_unit).unwrap(),
        )
        .unwrap();
        let pinned = table.standard_atomic_weight(el(symbol)).unwrap().interval;
        assert!(
            widened.lo() <= pinned.hi() && pinned.lo() <= widened.hi(),
            "{symbol}: abridged {value} disagrees with pinned {pinned}"
        );
    }
}

#[test]
fn source_tier_digest_and_edition_are_readable_from_the_pack_metadata() {
    let table = table();
    assert!(table.source_tier().starts_with("evaluated-reference"));
    assert!(table.licence_tier().starts_with("unassigned"));
    assert_eq!(table.edition(), "CIAAW Standard Atomic Weights 2024");
    assert!(
        table
            .applicability()
            .starts_with("normal terrestrial materials")
    );
    assert_eq!(table.digest().to_hex(), PACK_BLAKE3_HEX);
    assert_eq!(
        table.source("ciaaw-saw-2024").unwrap().url,
        "https://www.ciaaw.org/atomic-weights.htm"
    );
    // The compiled-in text is the file on disk, byte for byte.
    let on_disk = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("data")
            .join(PACK_FILE),
    )
    .unwrap();
    assert_eq!(on_disk, PACK_TEXT.as_bytes());
    let m_u = table.molar_mass_constant();
    assert_eq!(m_u.value, r("1.00000000105"));
    assert_eq!(
        m_u.interval_g_per_mol,
        RationalInterval::new(r("0.9999999995"), r("1.0000000026")).unwrap()
    );
}

#[test]
fn isotope_labels_in_the_pack_resolve_and_absent_ones_refuse_unknown_element() {
    let table = table();
    assert_eq!(table.isotope(el("H"), 2).unwrap().mass_number, 2);
    assert!(table.isotope(el("C"), 13).is_ok());
    assert!(table.isotope(el("U"), 235).is_ok());
    let (numbers, listing) = table.isotopes(el("Tc")).unwrap();
    assert_eq!(
        (numbers, listing),
        (&[97u16][..], IsotopeListing::LongestLived)
    );
    for (symbol, mass) in [("H", 3), ("C", 14), ("O", 15), ("Og", 294), ("Fe", 0)] {
        assert_eq!(
            table.isotope(el(symbol), mass).unwrap_err().code,
            RefusalCode::UnknownElement,
            "[{mass}]{symbol}"
        );
    }
    assert_eq!(
        Element::parse("Xx").unwrap_err().code,
        RefusalCode::UnknownElement
    );
}

#[test]
fn an_element_without_a_standard_atomic_weight_refuses_unknown_element() {
    for symbol in ["Tc", "Pm", "Po", "Og"] {
        let refusal = table().standard_atomic_weight(el(symbol)).unwrap_err();
        assert_eq!(refusal.code, RefusalCode::UnknownElement);
        assert!(refusal.reason.contains(symbol));
    }
}

// Planted defects on the pack itself. Each must refuse the whole pack.

fn without_line(prefix: &str) -> String {
    let mut removed = 0;
    let text: String = PACK_TEXT
        .lines()
        .filter(|line| {
            let drop = line.starts_with(prefix);
            removed += usize::from(drop);
            !drop
        })
        .map(|line| format!("{line}\n"))
        .collect();
    assert_eq!(removed, 1, "{prefix:?} must match exactly one line");
    text
}

#[test]
fn planted_unprovenanced_element_refuses_the_pack_naming_the_element() {
    let refusal = AtomicWeightTable::parse(&without_line("provenance\tCu\t")).unwrap_err();
    assert_eq!(refusal.code, RefusalCode::UnknownElement);
    assert!(
        refusal.reason.contains("Cu has no provenance row"),
        "{}",
        refusal.reason
    );
    // The honest control: the same text with the row present loads.
    assert!(AtomicWeightTable::parse(PACK_TEXT).is_ok());
}

#[test]
fn planted_pack_defects_refuse_the_whole_pack() {
    let duplicate = format!("{PACK_TEXT}weight\t1\tH\t[1.00784, 1.00811]\tm\n");
    let wrong_symbol = PACK_TEXT.replace("weight\t26\tFe\t", "weight\t26\tFr\t");
    let point_value = PACK_TEXT.replace("[1.00784, 1.00811]", "1.008");
    let missing_row = without_line("absent\t43\tTc\t");
    let bad_isotopes = PACK_TEXT.replace("isotopes\t8\tO\t16,17,18", "isotopes\t8\tO\t18,17,16");
    // A g/mol vs kg/mol slip: M_u written as if 1 kg/mol were stored in the g/mol slot.
    let mislabelled = PACK_TEXT.replace(
        "constant\tM_u\tg/mol\t1.00000000105",
        "constant\tM_u\tg/mol\t1000.00000105",
    );
    for (name, text) in [
        ("duplicate", duplicate),
        ("wrong symbol", wrong_symbol),
        ("conventional point value", point_value),
        ("element neither weighted nor absent", missing_row),
        ("unsorted isotopes", bad_isotopes),
        ("M_u unit mislabel", mislabelled),
    ] {
        assert_ne!(text, PACK_TEXT, "{name}: the plant must change the text");
        assert_eq!(
            AtomicWeightTable::parse(&text).unwrap_err().code,
            RefusalCode::UnknownElement,
            "{name}"
        );
    }
}

#[test]
fn planted_value_change_under_the_pinned_digest_refuses() {
    let tampered = PACK_TEXT.replace("[12.0096, 12.0116]", "[12.0096, 12.0117]");
    assert_ne!(tampered, PACK_TEXT);
    assert!(
        AtomicWeightTable::parse(&tampered).is_ok(),
        "the tamper is well-formed"
    );
    let refusal = AtomicWeightTable::parse_with_digest(&tampered, PACK_BLAKE3_HEX).unwrap_err();
    assert_eq!(refusal.code, RefusalCode::UnknownElement);
    assert!(refusal.reason.contains("digest"));
    assert!(AtomicWeightTable::parse_with_digest(PACK_TEXT, PACK_BLAKE3_HEX).is_ok());
}
