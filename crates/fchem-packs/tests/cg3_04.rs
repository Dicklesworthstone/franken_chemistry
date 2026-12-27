//! BD-052.10: G-VV-CG3-04 through the pack data path. Values written in kcal/mol/Å(^2), kJ/mol/nm(^2) and SI are read
//! by the `material-tsv-v1` reader and agree within 4 ulp per conversion with the correctly rounded SI value; the
//! planted PD-29 reader (kcal read as kJ) is caught.
//!
//! The reference is exact: a value m·10^e kcal/mol/Å is m·4184·10^(e+10) J/mol/m, a decimal that `str::parse` rounds
//! correctly, so the reference never shares the code under test.
//!
//! Green does NOT prove: agreement for units outside these three systems, for affine units (refused), or for values
//! whose SI form leaves the f64 normal range.

mod support;

use fchem_packs::Rule;
use fchem_packs::emit::material_tsv;
use fchem_packs::pack::units::{self, from_si, parse_unit, to_si};
use std::time::Instant;
use support::{CASES, Line, Rng, Scalar, b3, case_seed, emit, json_str, master_seed, tsv};

const ULPS: u64 = 4;

fn ulps(a: f64, b: f64) -> u64 {
    assert!(
        a.is_finite() && b.is_finite() && a.is_sign_positive() == b.is_sign_positive(),
        "{a} {b}"
    );
    a.to_bits().abs_diff(b.to_bits())
}

/// The gate's agreement test.
fn agrees(value: f64, reference: f64) -> bool {
    ulps(value, reference) <= ULPS
}

/// Read one scalar through the pack reader and return its SI value.
fn read_through_pack(number: &str, unit: &str) -> f64 {
    read_files(tsv(
        "fchem-cg3-x",
        "unit source",
        "CC-BY-4.0",
        &[Scalar::new("bond_force", number, unit)],
    ))
}

fn read_files(files: material_tsv::TsvFiles) -> f64 {
    let pack = material_tsv::read(&files).expect("pack reads");
    let (_, claim) = pack
        .pack
        .claims()
        .claims_ordered()
        .next()
        .expect("one claim");
    match claim.value {
        fs_matdb::PropertyValue::Scalar { value, .. } => value,
        _ => panic!("scalar expected"),
    }
}

/// The planted PD-29 reader: kcal read as kJ, then the real reader.
fn pd29_read(number: &str, unit: &str) -> f64 {
    let mut files = tsv(
        "fchem-cg3-x",
        "unit source",
        "CC-BY-4.0",
        &[Scalar::new("bond_force", number, unit)],
    )
    .files;
    let src = String::from_utf8(files["properties.tsv"].clone())
        .expect("utf8")
        .replace("kcal", "kJ");
    files.insert("properties.tsv".to_owned(), src.into_bytes());
    read_files(material_tsv::TsvFiles { files })
}

struct Spellings {
    kcal: (String, String),
    kj: (String, String),
    si: (String, String),
}

/// m·10^e in kcal/mol/Å^p and the same quantity, exactly, in kJ/mol/nm^p and J/mol/m^p.
fn spellings(m: u64, e: i64, p: i64) -> Spellings {
    let (kcal_unit, kj_unit, si_unit) = if p == 1 {
        ("kcal/mol/Å", "kJ/mol/nm", "J/mol/m")
    } else {
        ("kcal/mol/Å^2", "kJ/mol/nm^2", "J/mol/m^2")
    };
    // kcal/mol/Å^p = 4184·10^(10p) J/mol/m^p ; kJ/mol/nm^p = 10^(3+9p) J/mol/m^p.
    let si_exp = e + 10 * p;
    Spellings {
        kcal: (format!("{m}e{e}"), kcal_unit.to_owned()),
        kj: (
            format!("{}e{}", m * 4184, si_exp - (3 + 9 * p)),
            kj_unit.to_owned(),
        ),
        si: (format!("{}e{si_exp}", m * 4184), si_unit.to_owned()),
    }
}

#[test]
fn three_unit_systems_agree_within_4_ulp() {
    let started = Instant::now();
    let mut lines = Vec::new();
    for (m, e, p) in [(1, 0, 1), (5, 2, 2), (31_415, -3, 1), (2, 1, 2)] {
        let s = spellings(m, e, p);
        let reference: f64 = s.si.0.parse().expect("reference");
        let mut worst = 0;
        for (number, unit) in [&s.kcal, &s.kj, &s.si] {
            let v = read_through_pack(number, unit);
            worst = worst.max(ulps(v, reference));
            assert!(agrees(v, reference), "{number} {unit}: {v} vs {reference}");
        }
        assert_eq!(
            read_through_pack(&s.si.0, &s.si.1).to_bits(),
            reference.to_bits(),
            "SI is read exactly"
        );
        lines.push(
            Line::check("BD-052.10", format!("cg3-04/honest/{}", s.kcal.1), started)
                .input("value", b3(format!("{} {}", s.kcal.0, s.kcal.1).as_bytes()))
                .extra("max_ulps", worst.to_string())
                .render(),
        );
    }
    emit("bd052_10_honest.jsonl", &lines);
}

#[test]
fn planted_pd29_is_caught_through_the_pack_read_path() {
    let started = Instant::now();
    let s = spellings(4_184, 0, 2);
    let reference: f64 = s.si.0.parse().expect("reference");
    let honest = read_through_pack(&s.kcal.0, &s.kcal.1);
    let planted = pd29_read(&s.kcal.0, &s.kcal.1);
    assert!(agrees(honest, reference), "honest control");
    assert!(
        !agrees(planted, reference),
        "PD-29 (kcal read as kJ) passed the gate: {planted} vs {reference}"
    );
    // The planted value is off by exactly the kcal/kJ ratio, the signature of PD-29.
    assert!(((reference / planted) - 4.184).abs() < 1e-12);
    let line = Line::check("BD-052.10", "cg3-04/planted-pd29", started)
        .input("value", b3(format!("{} {}", s.kcal.0, s.kcal.1).as_bytes()))
        .extra("planted_ulps", ulps(planted, reference).to_string())
        .extra("caught", json_str("true"))
        .render();
    emit("bd052_10_planted.jsonl", &[line]);
}

/// Property: seeded values over several decades in each unit system round-trip within 4 ulp per conversion.
#[test]
fn seeded_values_round_trip_within_4_ulp_per_conversion() {
    let started = Instant::now();
    let master = master_seed(0x5eed_0052_0010);
    let mut worst = 0;
    for case in 0..CASES {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let m = 1 + rng.below(999_999);
        let e = rng.below(25) as i64 - 12;
        let p = 1 + rng.below(2) as i64;
        let s = spellings(m, e, p);
        let reference: f64 = s.si.0.parse().expect("reference");
        let exact_kcal: f64 = s.kcal.0.parse().expect("kcal");
        let exact_kj: f64 = s.kj.0.parse().expect("kJ");
        // Forward: each spelling to SI through the pack reader.
        for (number, unit) in [&s.kcal, &s.kj, &s.si] {
            let v = read_through_pack(number, unit);
            let d = ulps(v, reference);
            worst = worst.max(d);
            assert!(
                d <= ULPS,
                "seed {seed}: {number} {unit} -> {v}, reference {reference}, {d} ulp"
            );
        }
        // Back: SI to each system, one conversion each.
        for (unit, exact) in [(&s.kcal.1, exact_kcal), (&s.kj.1, exact_kj)] {
            let v = from_si(reference, unit).expect("from SI");
            let d = ulps(v, exact);
            worst = worst.max(d);
            assert!(
                d <= ULPS,
                "seed {seed}: {reference} J/mol/m^{p} -> {v} {unit}, exact {exact}, {d} ulp"
            );
        }
        // The planted reader never agrees.
        let planted = pd29_read(&s.kcal.0, &s.kcal.1);
        assert!(!agrees(planted, reference), "seed {seed}: PD-29 agreed");
    }
    let line = Line::check("BD-052.10", "cg3-04/property", started)
        .seed(master)
        .extra("cases", CASES.to_string())
        .extra("max_ulps", worst.to_string())
        .render();
    emit("bd052_10_property.jsonl", &[line]);
}

#[test]
fn unit_grammar_and_numeric_refusals() {
    for bad in [
        "furlong",
        "m^0",
        "m^13",
        "kcal//mol",
        "",
        "degC",
        "k",
        "m^x",
        "m^",
        "m^/s",
        "kcal/mol^",
        "kg*m^·s",
    ] {
        assert_eq!(
            parse_unit(bad).expect_err(bad).rule,
            Rule::EmitGrammar,
            "{bad:?}"
        );
    }
    let metre = parse_unit("m").expect("m");
    assert!(metre.is_coherent());
    for spelling in ["m^1", "m1"] {
        assert_eq!(parse_unit(spelling).expect(spelling), metre, "{spelling:?}");
    }
    for bad in ["nan", "inf", "1e", ".5", "1.", "0x10", "1e99999"] {
        assert!(units::parse_number(bad).is_err(), "{bad:?}");
    }
    assert_eq!(
        to_si("1e308", "kcal/mol/Å").expect_err("overflow").code(),
        Some("FCHEM-NUM-OVERFLOW")
    );
    assert_eq!(
        units::parse_number("1e400").expect_err("non-finite").code(),
        Some("FCHEM-NUM-NONFINITE")
    );
    for literal in ["-0", "-0.000e5", "1e-400", "-1.0E-400"] {
        assert_eq!(
            units::parse_number(literal).expect_err(literal).rule,
            Rule::EmitGrammar
        );
    }
    assert_eq!(to_si("+0.0e-400", "g").unwrap().0.to_bits(), 0);
    let tiny = f64::from_bits(1);
    assert_eq!(to_si("5e-324", "kg").unwrap().0.to_bits(), tiny.to_bits());
    for input in ["5e-324", "-5e-324"] {
        assert_eq!(to_si(input, "g").expect_err(input).rule, Rule::Overflow);
    }
    assert_eq!(
        units::from_si(tiny, "kPa").expect_err("underflow").rule,
        Rule::Overflow
    );
    // Coherent spellings round-trip through si_unit with scale exactly 1.
    for u in [
        "kg/m3",
        "J/kg/K",
        "W/m/K",
        "K^-1",
        "GPa",
        "kV/mm",
        "J/mol/m^2",
        "m^7*m^6",
        "W^5",
        "W^-5",
        "s^-12*s^-12",
        "s^12*s^12",
        // A negative dimension of -128 must not be negated in i8.
        "s^-12*s^-12*s^-12*s^-12*s^-12*s^-12*s^-12*s^-12*s^-12*s^-12*s^-8",
    ] {
        let parsed = parse_unit(u).expect(u);
        let canonical = units::si_unit(parsed.dims);
        let back = parse_unit(&canonical).expect(&canonical);
        assert!(
            back.is_coherent() && back.dims == parsed.dims,
            "{u} -> {canonical}"
        );
        assert_eq!(units::si_unit(back.dims), canonical);
    }
    assert_eq!(units::si_unit(parse_unit("kg/m3").unwrap().dims), "m^-3*kg");
    assert_eq!(
        units::si_unit(parse_unit("W^5").unwrap().dims),
        "m^10*kg^5*s^-12*s^-3"
    );
    assert_eq!(
        units::si_unit(parse_unit("m^7*m^6").unwrap().dims),
        "m^12*m"
    );
}

/// FW-60.02d: the null run of G-VV-CG3-04 on the pack data path, at 1,024 seeded values instead of `CASES`. Each value
/// gives five variants: its kcal, kJ and SI spellings read to SI, and SI converted back to kcal and to kJ. A false
/// alarm is a variant beyond 4 ulp of the correctly rounded reference. The planted PD-29 reader must disagree on the
/// same values.
#[test]
fn fw60_02d_cg3_04_pack_null_variants_over_seeded_values() {
    const VALUES: u64 = 1_024;
    let master = master_seed(600_213);
    let (mut variants, mut false_alarms, mut planted, mut worst) = (0usize, 0usize, 0usize, 0u64);
    let mut first = Vec::new();
    for case in 0..VALUES {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let s = spellings(
            1 + rng.below(999_999),
            rng.below(25) as i64 - 12,
            1 + rng.below(2) as i64,
        );
        let reference: f64 = s.si.0.parse().expect("reference");
        let mut check = |value: f64, exact: f64, what: String| {
            variants += 1;
            let d = ulps(value, exact);
            worst = worst.max(d);
            if d > ULPS {
                false_alarms += 1;
                if first.len() < 5 {
                    first.push(format!("seed {seed}: {what} is {d} ulp off"));
                }
            }
        };
        for (number, unit) in [&s.kcal, &s.kj, &s.si] {
            check(
                read_through_pack(number, unit),
                reference,
                format!("{number} {unit}"),
            );
        }
        for (unit, exact) in [
            (&s.kcal.1, s.kcal.0.parse().unwrap()),
            (&s.kj.1, s.kj.0.parse().unwrap()),
        ] {
            check(
                from_si(reference, unit).expect("from SI"),
                exact,
                format!("{reference} SI to {unit}"),
            );
        }
        planted += usize::from(!agrees(pd29_read(&s.kcal.0, &s.kcal.1), reference));
    }
    println!(
        "FW60NULL {{\"seed\":{master},\"gates\":[\"G-VV-CG3-04\"],\"arm\":\"pack-units\",\"values\":{VALUES},\
         \"variants\":{variants},\"false_alarms\":{false_alarms},\"worst_ulp\":{worst},\"planted_pd29_alarms\":{planted}}}"
    );
    assert_eq!(false_alarms, 0, "{first:#?}");
    assert_eq!(planted, VALUES as usize, "PD-29 agreed on some value");
}
