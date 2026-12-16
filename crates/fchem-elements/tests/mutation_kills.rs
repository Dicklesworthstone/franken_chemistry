//! FW-60.03 (KILL-VV-04): tests that kill the mutants a cargo-mutants 27.1.0 audit of `exact.rs`, `molar_mass.rs` and
//! `table.rs` found surviving the crate's own tests. Each test names the mutants it kills; docs/rigor/MUTATION_AUDIT.md
//! lists every survivor with its killing test or its equivalence argument.
//!
//! Green proves: enclosure equality reads the exact interval and both f64 bits, containment is closed at the exact ends
//! and false outside them, the unit symbols, the interval display and pack metadata are pinned, and eight planted pack
//! defects refuse the pack, naming the right line.
//! Green does NOT prove: that every remaining mutant is killed (the audit's rerun on these files is the evidence), or
//! anything about a physical sample.

use fchem_elements::molar_mass::{MassEnclosure, MolarMassUnit, f64_at_or_above, f64_at_or_below};
use fchem_elements::table::{AtomicWeightTable, PACK_TEXT};
use fchem_elements::{Rational, RationalInterval};

fn q(numerator: i128, denominator: i128) -> Rational {
    Rational::new(numerator, denominator).unwrap()
}

fn interval(lo: Rational, hi: Rational) -> RationalInterval {
    RationalInterval::new(lo, hi).unwrap()
}

fn enclosure(lo: Rational, hi: Rational) -> MassEnclosure {
    MassEnclosure::from_exact(interval(lo, hi)).unwrap()
}

/// Kills `MassEnclosure::eq -> true` and both `&& -> ||` mutants in its body (molar_mass.rs:56-58).
#[test]
fn enclosure_equality_reads_the_exact_interval_and_both_f64_bounds() {
    let third_half = enclosure(q(1, 3), q(1, 2));
    // Honest control: the same exact interval gives an equal enclosure.
    assert_eq!(third_half, enclosure(q(1, 3), q(1, 2)));
    // Everything differs.
    assert_ne!(third_half, enclosure(q(2, 1), q(3, 1)));
    // The low ends differ, exactly and in f64; the high f64 bound is bit-identical.
    let quarter_half = enclosure(q(1, 4), q(1, 2));
    assert_eq!(
        quarter_half.enclosure().hi().to_bits(),
        third_half.enclosure().hi().to_bits()
    );
    assert_ne!(
        quarter_half.enclosure().lo().to_bits(),
        third_half.enclosure().lo().to_bits()
    );
    assert_ne!(quarter_half, third_half);
    // The exact low ends differ by 1e-30, far less than one f64 step near 1/3, so both f64 bounds are bit-identical
    // and only the exact interval tells the two apart.
    let nudged = q(1, 3).checked_add(q(1, 10_i128.pow(30))).unwrap();
    let close = enclosure(nudged, q(1, 2));
    assert_eq!(
        close.enclosure().lo().to_bits(),
        third_half.enclosure().lo().to_bits()
    );
    assert_eq!(
        close.enclosure().hi().to_bits(),
        third_half.enclosure().hi().to_bits()
    );
    assert_ne!(close, third_half);
}

/// Kills `MassEnclosure::contains -> true` (molar_mass.rs:84).
#[test]
fn enclosure_containment_is_closed_at_the_exact_ends_and_false_outside() {
    let third_half = enclosure(q(1, 3), q(1, 2));
    assert!(
        third_half.contains(q(1, 3))
            && third_half.contains(q(2, 5))
            && third_half.contains(q(1, 2))
    );
    assert!(!third_half.contains(q(1, 4)));
    assert!(!third_half.contains(q(1, 1)));
    // Just below the exact low end, though the f64 enclosure rounds outward past it.
    let below = q(1, 3).checked_sub(q(1, 10_i128.pow(30))).unwrap();
    assert!(!third_half.contains(below));
}

/// Kills `>` to `>=` in `f64_at_or_below` and `<` to `<=` in `f64_at_or_above` (molar_mass.rs:241, 253). At an exactly
/// representable value whose neighbour has no exact i128 rational (zero, 2^-126), the mutated loop steps past the value
/// and refuses instead of returning it.
#[test]
fn outward_rounding_returns_a_representable_value_whose_neighbours_overflow() {
    let tiny = 2f64.powi(-126);
    assert_eq!(f64_at_or_below(q(0, 1)).unwrap().to_bits(), 0f64.to_bits());
    assert_eq!(f64_at_or_above(q(0, 1)).unwrap().to_bits(), 0f64.to_bits());
    assert_eq!(f64_at_or_below(q(1, 1 << 126)).unwrap(), tiny);
    assert_eq!(f64_at_or_above(q(1, 1 << 126)).unwrap(), tiny);
}

/// Kills `MolarMassUnit::symbol -> ""` and `-> "xyzzy"` (molar_mass.rs:38) and the `RationalInterval` `Display`
/// mutant that writes nothing (exact.rs:550).
#[test]
fn unit_symbols_and_interval_display_are_pinned() {
    assert_eq!(MolarMassUnit::GramPerMole.symbol(), "g/mol");
    assert_eq!(MolarMassUnit::KilogramPerMole.symbol(), "kg/mol");
    assert_eq!(interval(q(1, 3), q(1, 2)).to_string(), "[1/3,1/2]");
    assert_eq!(interval(q(2, 1), q(3, 1)).to_string(), "[2,3]");
    assert_eq!(interval(q(-1, 2), q(0, 1)).to_string(), "[-1/2,0]");
}

/// Kills `1u128 << 127 -> 1u128 >> 127` in `Rational::from_magnitudes_coprime` (exact.rs:127): the most negative
/// numerator is representable and must not be refused as an overflow.
#[test]
fn the_most_negative_numerator_is_representable() {
    let min = Rational::new(i128::MIN, 1).unwrap();
    assert_eq!(min.to_string(), i128::MIN.to_string());
    assert!(min.is_negative());
    assert_eq!(
        Rational::new(i128::MIN, 3).unwrap().to_string(),
        format!("{}/3", i128::MIN)
    );
}

/// Kills the three `AtomicWeightTable::meta` mutants (table.rs:483).
#[test]
fn pack_metadata_is_read_back_by_key() {
    let table = AtomicWeightTable::pinned().unwrap();
    assert_eq!(
        table.meta("edition"),
        Some("CIAAW Standard Atomic Weights 2024")
    );
    assert_eq!(table.meta("m_u_coverage_k"), Some("5"));
    assert_eq!(table.meta("no such key"), None);
}

/// Kills the validation mutants in `AtomicWeightTable::parse`, `parse_mass_numbers`, `parse_weight`, `decimal` and
/// `molar_mass_constant` (table.rs:302, 591, 617, 641, 642, 647, 663), and `index + 1 -> index * 1` in the line
/// numbering (table.rs:204). Each plant changes one line of the pinned text; each must refuse the whole pack.
#[test]
fn planted_pack_value_defects_refuse_and_name_their_line() {
    let m_u = PACK_TEXT
        .lines()
        .find(|l| l.starts_with("constant\tM_u\t"))
        .unwrap();
    let plants = [
        (
            "mass number zero",
            PACK_TEXT.replace("isotopes\t8\tO\t16,17,18", "isotopes\t8\tO\t0,17,18"),
        ),
        (
            "signed decimal",
            PACK_TEXT.replace("[1.00784, 1.00811]", "[+1.00784, 1.00811]"),
        ),
        (
            "zero decimal",
            PACK_TEXT.replace("[1.00784, 1.00811]", "[0.0, 1.00811]"),
        ),
        (
            "signed uncertainty",
            PACK_TEXT.replace("\t4.002602(2)\t", "\t4.002602(+2)\t"),
        ),
        (
            "zero-led uncertainty",
            PACK_TEXT.replace("\t4.002602(2)\t", "\t4.002602(02)\t"),
        ),
        (
            "a constant other than M_u",
            PACK_TEXT.replace("constant\tM_u\tg/mol\t", "constant\tM_x\tg/mol\t"),
        ),
        ("a second M_u", format!("{PACK_TEXT}{m_u}\n")),
        (
            "zero coverage factor",
            PACK_TEXT.replace("meta\tm_u_coverage_k\t5\n", "meta\tm_u_coverage_k\t0\n"),
        ),
    ];
    for (name, text) in &plants {
        assert_ne!(text, PACK_TEXT, "{name}: the plant must change the text");
        assert!(
            AtomicWeightTable::parse(text).is_err(),
            "{name}: the planted pack loaded"
        );
    }
    // The honest control loads.
    assert!(AtomicWeightTable::parse(PACK_TEXT).is_ok());
    // The refusal names the planted line, counted from 1.
    let line = PACK_TEXT
        .lines()
        .position(|l| l.starts_with("isotopes\t8\tO\t"))
        .unwrap()
        + 1;
    let reason = AtomicWeightTable::parse(&plants[0].1).unwrap_err().reason;
    assert!(reason.contains(&format!("line {line}:")), "{reason}");
}

/// Kills the `Rational::from_f64_exact` mutants in the factor-of-two strip loop (exact.rs:270: `<` to `==` or `>`,
/// and both `&` mutants; `<` to `<=` is equivalent), the significant-bit count (274), the overflow test (277) and the
/// shift limit (283).
#[test]
fn exact_f64_conversion_at_its_shift_and_overflow_boundaries() {
    let two = |e: i32| 2f64.powi(e);
    // 2^-100 fits only after the factors of two are stripped from the 53-bit mantissa.
    assert_eq!(Rational::from_f64_exact(two(-100)).unwrap(), q(1, 1 << 100));
    // 2^-126: the largest denominator shift allowed.
    assert_eq!(Rational::from_f64_exact(two(-126)).unwrap(), q(1, 1 << 126));
    // 2^126: 53 significant bits and exponent 74 make exactly 127, which still fits i128.
    assert_eq!(Rational::from_f64_exact(two(126)).unwrap(), q(1 << 126, 1));
    assert!(Rational::from_f64_exact(two(127)).is_err());
    // (2^52 + 1)·2^76 is about 3.4e38, past i128; shifting its mantissa would wrap a u128.
    assert!(Rational::from_f64_exact((two(52) + 1.0) * two(76)).is_err());
}

/// Kills the `FromStr for Rational` mutants on the length limit, the ratio checks and the `+` sign (exact.rs:318, 322,
/// 329) and the `parse_integer` emptiness check (368), each of which changes the outcome or the refusal reason.
#[test]
fn rational_text_boundaries_and_refusal_reasons() {
    let at_limit = format!("1.{}", "0".repeat(254));
    assert_eq!(at_limit.len(), 256);
    assert_eq!(at_limit.parse::<Rational>().unwrap(), q(1, 1));
    let over = format!("1.{}", "0".repeat(255));
    assert_eq!(
        over.parse::<Rational>().unwrap_err().reason,
        "invalid or overlong rational encoding"
    );
    assert_eq!("+1.5".parse::<Rational>().unwrap(), q(3, 2));
    for text in ["1.5/2", "1/2.5", "1/2/3"] {
        assert_eq!(
            text.parse::<Rational>().unwrap_err().reason,
            "a ratio requires two integers",
            "{text}"
        );
    }
    for text in ["1/", "/2", "1a/2", "-/2"] {
        assert_eq!(
            text.parse::<Rational>().unwrap_err().reason,
            "invalid integer encoding",
            "{text}"
        );
    }
}

/// Kills the three `| -> ^` mutants in `compare_unsigned`'s fast-path test (exact.rs:391). With XOR, operands whose
/// high bits cancel take the u64 fast path and their u128 cross product overflows; with OR they never do.
#[test]
fn comparisons_of_large_fractions_whose_high_bits_cancel_under_xor() {
    let big = |k: i128| (1_i128 << 100) + k;
    let mid = |k: i128| (1_i128 << 40) + k;
    let near_one_big = q(big(1), big(3));
    let near_one_mid = q(mid(5), mid(7));
    assert!(near_one_big > near_one_mid);
    assert!(near_one_mid < near_one_big);
    let small_over_big = q(5, big(3));
    let big_over_small = q(big(1), 7);
    assert!(small_over_big < big_over_small);
    assert!(big_over_small > small_over_big);
}
