//! FW-60.03 (KILL-VV-04): tests that kill the mutants a cargo-mutants 27.1.0 audit of `exact.rs`, `molar_mass.rs` and
//! `table.rs` found surviving the crate's own tests. Each test names the mutants it kills; docs/rigor/MUTATION_AUDIT.md
//! lists every survivor with its killing test or its equivalence argument.
//!
//! Green proves: enclosure equality reads the exact interval and both f64 bits, containment is closed at the exact ends
//! and false outside them, the unit symbols, the interval display and pack metadata are pinned, and eight planted pack
//! defects refuse the pack, naming the right line.
//! Green does NOT prove: that every remaining mutant is killed (the audit's rerun on these files is the evidence), or
//! anything about a physical sample.

use fchem_elements::codec::bound::DomainId;
use fchem_elements::codec::properties::{
    EstimandDeclaration, NumericalSemantics, OperationProperties, Portability, ReplayScope,
    StochasticEstimand, portability_from_cell,
};
use fchem_elements::codec::{
    Canonical, Decoder, Encoder, Field, Id, IdKind, SourceF64, decode, encode, is_valid_kind,
};
use fchem_elements::enclosure::phase_tpd::{Composition, FloryHuggins};
use fchem_elements::isotope::{
    AtomKey, BasisKind, IsotopicDeclaration, LabelledCounts, MassBasis, check_predicate,
    molar_mass_claim,
};
use fchem_elements::molar_mass::{MassEnclosure, MolarMassUnit, f64_at_or_above, f64_at_or_below};
use fchem_elements::nuclide::{self, NUCLIDE_PACK_TEXT, NuclideMassTable};
use fchem_elements::table::{AtomicWeightTable, IsotopeLabel, PACK_TEXT};
use fchem_elements::{Element, Rational, RationalInterval, Refusal, RefusalCode};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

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

/// Kills `Display` mutants on `RefusalCode` and `Refusal` (refusal.rs:91, 118) and `DomainId::as_str` (codec/bound.rs:43).
#[test]
fn refusal_display_and_domain_id_as_str_are_pinned() {
    assert_eq!(RefusalCode::Overflow.to_string(), "FCHEM-NUM-OVERFLOW");
    assert_eq!(
        RefusalCode::FormulaSyntax.to_string(),
        "FCHEM-ID-FORMULA-SYNTAX"
    );
    let refusal = Refusal::new(RefusalCode::Overflow, "count overflow", "shrink input");
    assert_eq!(refusal.to_string(), "FCHEM-NUM-OVERFLOW: count overflow");

    assert_eq!(
        DomainId::new("  ethanol-298k  ").as_str(),
        "ethanol-298k"
    );
    assert_eq!(DomainId::new("").as_str(), "");
}

struct AuditProbeKind;
impl IdKind for AuditProbeKind {
    const KIND: &'static str = "audit-probe";
}

/// Kills the `is_valid_kind` max-length boundary (`> 57 -> >= 57`, codec/id.rs:45) and `Id<K>`'s `kind`,
/// `PartialOrd::partial_cmp`, `Hash`, and `Debug` mutants (codec/id.rs:127, 164, 176, 188).
#[test]
fn id_kind_length_boundary_and_id_trait_impls_are_pinned() {
    assert!(is_valid_kind(&"a".repeat(57)));
    assert!(!is_valid_kind(&"a".repeat(58)));

    let a: Id<AuditProbeKind> = Id::from_full_bytes([1u8; 32]);
    let b: Id<AuditProbeKind> = Id::from_full_bytes([2u8; 32]);
    assert_eq!(a.kind(), "audit-probe");
    assert_eq!(a.partial_cmp(&b), Some(Ordering::Less));
    assert_eq!(a.partial_cmp(&a), Some(Ordering::Equal));
    assert_eq!(b.partial_cmp(&a), Some(Ordering::Greater));
    assert_eq!(format!("{a:?}"), a.display());

    let hash_of = |id: Id<AuditProbeKind>| {
        let mut hasher = DefaultHasher::new();
        id.hash(&mut hasher);
        hasher.finish()
    };
    assert_eq!(hash_of(a), hash_of(Id::from_full_bytes([1u8; 32])));
    assert_ne!(hash_of(a), hash_of(b));
}

/// Kills all 15 survivors in `enclosure/phase_tpd.rs`: `Composition::fractions` (50), `FloryHuggins::segments` (82),
/// all 11 upper-triangular pair-index mutants in `FloryHuggins::chi` (89) via a 4-component mixture with distinct pair
/// interactions, and both `|| -> &&` validation mutants in `FloryHuggins::tangent_plane_distance` (100).
#[test]
fn phase_tpd_four_component_chi_indexing_accessors_and_validation_guards() {
    let comp4 = Composition::new(vec![q(1, 4), q(1, 4), q(1, 4), q(1, 4)]).unwrap();
    assert_eq!(comp4.fractions(), &[q(1, 4), q(1, 4), q(1, 4), q(1, 4)]);
    let comp3 = Composition::new(vec![q(1, 3), q(1, 3), q(1, 3)]).unwrap();
    let zero_feed = Composition::new(vec![q(0, 1), q(1, 2), q(1, 4), q(1, 4)]).unwrap();

    let segs = [
        interval(q(1, 1), q(1, 1)),
        interval(q(2, 1), q(2, 1)),
        interval(q(3, 1), q(3, 1)),
        interval(q(4, 1), q(4, 1)),
    ];
    let chis = [
        interval(q(1, 1), q(1, 1)), // (0, 1)
        interval(q(2, 1), q(2, 1)), // (0, 2)
        interval(q(3, 1), q(3, 1)), // (0, 3)
        interval(q(4, 1), q(4, 1)), // (1, 2)
        interval(q(5, 1), q(5, 1)), // (1, 3)
        interval(q(6, 1), q(6, 1)), // (2, 3)
    ];
    let fh = FloryHuggins::new(&segs, &chis).unwrap();
    assert_eq!(fh.segments().len(), 4);
    for (idx, seg) in fh.segments().iter().enumerate() {
        let want = (idx + 1) as f64;
        assert!(seg.lo() <= want && seg.hi() >= want);
    }

    let expected_pairs = [
        (0, 1, 1.0),
        (0, 2, 2.0),
        (0, 3, 3.0),
        (1, 2, 4.0),
        (1, 3, 5.0),
        (2, 3, 6.0),
    ];
    for (i, j, want) in expected_pairs {
        let forward = fh.chi(i, j);
        let reverse = fh.chi(j, i);
        assert!(
            forward.lo() <= want && forward.hi() >= want && (forward.hi() - forward.lo()) < 1e-12,
            "chi({i},{j}) = [{}, {}] != {want}",
            forward.lo(),
            forward.hi()
        );
        assert_eq!(forward.lo().to_bits(), reverse.lo().to_bits());
        assert_eq!(forward.hi().to_bits(), reverse.hi().to_bits());
    }

    // Honest 4-component control succeeds.
    assert!(fh.tangent_plane_distance(&comp4, &comp4).is_ok());
    // Each of the three guard clauses triggers independently when the other two are false.
    assert_eq!(
        fh.tangent_plane_distance(&comp3, &comp4).unwrap_err().code,
        RefusalCode::NetworkDomain
    );
    assert_eq!(
        fh.tangent_plane_distance(&comp4, &comp3).unwrap_err().code,
        RefusalCode::NetworkDomain
    );
    assert_eq!(
        fh.tangent_plane_distance(&zero_feed, &comp4)
            .unwrap_err()
            .code,
        RefusalCode::NetworkDomain
    );
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LeafRecord(u32);
struct LeafKind;
impl IdKind for LeafKind {
    const KIND: &'static str = "audit-leaf";
}
impl Canonical for LeafRecord {
    type Kind = LeafKind;
    const VERSION: u32 = 1;
    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.0);
    }
    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Ok(Self(decoder.field()?))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct NestRecord {
    single: LeafRecord,
    seq: Vec<LeafRecord>,
    map: BTreeMap<u32, LeafRecord>,
    flag: bool,
}
struct NestKind;
impl IdKind for NestKind {
    const KIND: &'static str = "audit-nest";
}
impl Canonical for NestRecord {
    type Kind = NestKind;
    const VERSION: u32 = 1;
    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.canonical(&self.single);
        encoder.canonical_seq(&self.seq);
        encoder.canonical_map(&self.map);
        encoder.field(&self.flag);
    }
    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Ok(Self {
            single: decoder.canonical()?,
            seq: decoder.canonical_seq()?,
            map: decoder.canonical_map()?,
            flag: decoder.field()?,
        })
    }
}

/// Kills all 17 survivors in `codec/mod.rs`: `SourceF64::get` (138), `Encoder`/`Decoder` nested
/// `canonical`/`canonical_seq`/`canonical_map` and map key-order check (180, 185, 195, 248, 261, 267),
/// `Decoder::count` bounds math (301, 302), `Field for bool` (339, 342, 343, 344), and `Field for Rational`
/// zero-denominator and unreduced-zero checks (386, 389).
#[test]
fn codec_nested_canonical_bool_count_and_rational_boundaries_are_pinned() {
    // SourceF64::get (138)
    assert_eq!(SourceF64::new(2.5).unwrap().get(), 2.5);
    assert_eq!(SourceF64::new(-3.25).unwrap().get(), -3.25);

    // Nested canonical / canonical_seq / canonical_map + bool true & false (180,185,195,248,261,339,342,343,344)
    let mut map = BTreeMap::new();
    map.insert(1, LeafRecord(10));
    map.insert(2, LeafRecord(20));
    for flag in [false, true] {
        let rec = NestRecord {
            single: LeafRecord(7),
            seq: vec![LeafRecord(1), LeafRecord(2)],
            map: map.clone(),
            flag,
        };
        let bytes = encode(&rec);
        assert_eq!(decode::<NestRecord>(&bytes).unwrap(), rec);
    }
    // Pin bool raw payload bytes (0 / 1) and reject invalid byte 2.
    let mut enc_t = Encoder::new();
    enc_t.field(&true);
    let mut enc_f = Encoder::new();
    enc_f.field(&false);
    assert_eq!(enc_t.finish(), [1u64.to_le_bytes().as_slice(), &[1u8]].concat());
    assert_eq!(enc_f.finish(), [1u64.to_le_bytes().as_slice(), &[0u8]].concat());
    let bad_bool_bytes = [1u64.to_le_bytes().as_slice(), &[2u8]].concat();
    let mut bad_bool = Decoder::new(&bad_bool_bytes);
    assert!(bad_bool.field::<bool>().is_err());

    // Planted descending keys in canonical_map kills >= -> < at codec/mod.rs:267.
    let mut inner = Encoder::new();
    inner.raw(&2u64.to_le_bytes());
    inner.field(&2u32);
    inner.canonical(&LeafRecord(20));
    inner.field(&1u32);
    inner.canonical(&LeafRecord(10));
    let mut framed = Encoder::new();
    let payload = inner.finish();
    framed.raw(&(payload.len() as u64).to_le_bytes());
    framed.raw(&payload);
    let framed_bytes = framed.finish();
    let mut dec = Decoder::new(&framed_bytes);
    assert!(dec.canonical_map::<u32, LeafRecord>().is_err());

    // Decoder::count bounds: after reading 8-byte count, 8 bytes remain; min_bytes=8 allows 1, refuses 2.
    // Kills remaining = len - pos -> len + pos (301) and remaining / min_bytes -> remaining * min_bytes (302).
    let mut buf_ok = Vec::new();
    buf_ok.extend_from_slice(&1u64.to_le_bytes());
    buf_ok.extend_from_slice(&[0u8; 8]);
    let mut dec_ok = Decoder::new(&buf_ok);
    assert_eq!(dec_ok.count(8).unwrap(), 1);

    let mut buf_over = Vec::new();
    buf_over.extend_from_slice(&2u64.to_le_bytes());
    buf_over.extend_from_slice(&[0u8; 8]);
    let mut dec_over = Decoder::new(&buf_over);
    assert!(dec_over.count(8).is_err());

    // Field for Rational zero denominator (386): must fail with malformed's specific reason/code, not Rational::new.
    let mut zero_den_payload = Vec::new();
    zero_den_payload.extend_from_slice(&1i128.to_le_bytes());
    zero_den_payload.extend_from_slice(&0u128.to_le_bytes());
    let mut zero_den_dec = Decoder::new(&zero_den_payload);
    let err = Rational::decode_payload(&mut zero_den_dec).unwrap_err();
    assert_eq!(err.code, RefusalCode::CompositionUnclosed);
    assert!(
        err.reason.contains("denominator is zero or out of range"),
        "{}",
        err.reason
    );

    // Field for Rational unreduced 0/2 (389): value.numerator()==0==numerator while denominator 1!=2.
    // Kills || -> && in lowest-terms check.
    let mut unreduced_zero = Vec::new();
    unreduced_zero.extend_from_slice(&0i128.to_le_bytes());
    unreduced_zero.extend_from_slice(&2u128.to_le_bytes());
    let mut unred_dec = Decoder::new(&unreduced_zero);
    let err = Rational::decode_payload(&mut unred_dec).unwrap_err();
    assert!(err.reason.contains("lowest terms"), "{}", err.reason);
}

/// Kills all 7 survivors in `isotope.rs`: `AtomKey::fmt` (59), `IsotopicDeclaration::label` (92),
/// zero-count labelled atom guards in `check_predicate` (173) and `molar_mass_claim` (277), and `names` (325).
#[test]
fn isotope_display_labels_zero_counts_and_refusal_names_are_pinned() {
    let h = Element::parse("H").unwrap();
    let c = Element::parse("C").unwrap();
    let o = Element::parse("O").unwrap();
    assert_eq!(AtomKey::unlabelled(h).to_string(), "H");
    assert_eq!(AtomKey::labelled(h, 2).to_string(), "[2]H");

    assert_eq!(IsotopicDeclaration::Undeclared.label(), "Undeclared");
    assert_eq!(
        IsotopicDeclaration::NormalTerrestrial.label(),
        "NormalTerrestrial"
    );
    assert_eq!(
        IsotopicDeclaration::modified([c, h]).label(),
        "Modified{H,C}"
    );

    // Zero-count labelled atom under NormalTerrestrial must be ignored (Standard, not refused; kills 173 > -> >=).
    let mut zero_labelled = LabelledCounts::new();
    zero_labelled.insert(AtomKey::unlabelled(h), 2);
    zero_labelled.insert(AtomKey::labelled(h, 2), 0);
    zero_labelled.insert(AtomKey::unlabelled(o), 1);
    assert_eq!(
        check_predicate(&zero_labelled, &IsotopicDeclaration::NormalTerrestrial).unwrap(),
        BasisKind::Standard
    );

    // Refusal under NormalTerrestrial with positive [2]H must name "[2]H" (kills 325 names -> ""/"xyzzy").
    let mut pos_labelled = LabelledCounts::new();
    pos_labelled.insert(AtomKey::labelled(h, 2), 2);
    pos_labelled.insert(AtomKey::unlabelled(o), 1);
    let err = check_predicate(&pos_labelled, &IsotopicDeclaration::NormalTerrestrial).unwrap_err();
    assert_eq!(err.code, RefusalCode::IsotopeConvention);
    assert!(err.reason.contains("[2]H"), "{}", err.reason);

    // Zero-count secondary label must not enter MassBasis::IsotopeSpecific::labels (kills 277 > -> >=).
    let table = AtomicWeightTable::pinned().unwrap();
    let nuclides = NuclideMassTable::pinned().unwrap();
    let mut mixed = LabelledCounts::new();
    mixed.insert(AtomKey::labelled(h, 2), 2);
    mixed.insert(AtomKey::labelled(c, 13), 0);
    mixed.insert(AtomKey::unlabelled(o), 1);
    let claim = molar_mass_claim(
        table,
        nuclides,
        &mixed,
        &IsotopicDeclaration::Undeclared,
        MolarMassUnit::GramPerMole,
    )
    .unwrap();
    match claim.basis {
        MassBasis::IsotopeSpecific { labels, .. } => {
            assert_eq!(labels.len(), 1);
            assert_eq!(
                labels.get(&IsotopeLabel {
                    element: h,
                    mass_number: 2
                }),
                Some(&2)
            );
            assert!(!labels.contains_key(&IsotopeLabel {
                element: c,
                mass_number: 13
            }));
        }
        other => panic!("expected IsotopeSpecific, got {other:?}"),
    }
}

/// Kills all 10 survivors in `nuclide.rs`: line numbering (104), field count & emptiness check (110),
/// non-positive `coverage_k` (236), `edition` (349), `display` (373), and `decimal` sign/zero guards (413, 414, 419).
#[test]
fn nuclide_pack_display_edition_line_numbers_and_planted_defects_are_pinned() {
    let table = NuclideMassTable::pinned().unwrap();
    assert_eq!(table.edition(), "AME2020 atomic mass evaluation (mass_1.mas20)");
    assert_eq!(
        nuclide::display(IsotopeLabel {
            element: Element::parse("H").unwrap(),
            mass_number: 2
        }),
        "[2]H"
    );

    let scope_line = NUCLIDE_PACK_TEXT
        .lines()
        .find(|l| l.starts_with("meta\tscope\t"))
        .unwrap();
    let h1_line_num = NUCLIDE_PACK_TEXT
        .lines()
        .position(|l| l.starts_with("nuclide\t1\tH\t1\t"))
        .unwrap()
        + 1;
    let bad_mass_num = NUCLIDE_PACK_TEXT.replace("nuclide\t1\tH\t1\t", "nuclide\t1\tH\t0\t");
    let err = NuclideMassTable::parse(&bad_mass_num).unwrap_err();
    assert!(
        err.reason.contains(&format!("line {h1_line_num}:")),
        "{}",
        err.reason
    );

    let plants = [
        ("empty meta field", NUCLIDE_PACK_TEXT.replace(scope_line, "meta\tscope\t")),
        (
            "extra non-empty meta field",
            NUCLIDE_PACK_TEXT.replace(scope_line, "meta\tscope\tok\textra"),
        ),
        (
            "zero coverage_k",
            NUCLIDE_PACK_TEXT.replace("meta\tcoverage_k\t6\n", "meta\tcoverage_k\t0\n"),
        ),
        (
            "negative coverage_k",
            NUCLIDE_PACK_TEXT.replace("meta\tcoverage_k\t6\n", "meta\tcoverage_k\t-1\n"),
        ),
        (
            "signed nuclide decimal",
            NUCLIDE_PACK_TEXT.replace(
                "nuclide\t1\tH\t1\t1007825.031898\t",
                "nuclide\t1\tH\t1\t+1007825.031898\t",
            ),
        ),
        (
            "zero nuclide mass with matching check",
            NUCLIDE_PACK_TEXT
                .replace(
                    "nuclide\t6\tC\t12\t12000000.0\t0.0",
                    "nuclide\t6\tC\t12\t0.0\t0.0",
                )
                .replace(
                    "check\tC\t12\t12.0000000\t0.0000000",
                    "check\tC\t12\t0.0\t0.0",
                ),
        ),
    ];
    for (name, text) in &plants {
        assert_ne!(text, NUCLIDE_PACK_TEXT, "{name}: plant must change text");
        assert!(
            NuclideMassTable::parse(text).is_err(),
            "{name}: planted nuclide table unexpectedly parsed"
        );
    }
    assert!(NuclideMassTable::parse(NUCLIDE_PACK_TEXT).is_ok());
}

/// Kills all 18 survivors in `codec/properties.rs`: `EstimandDeclaration` accessors (253, 257, 261),
/// `portability_from_cell` `aarch64`/`arm64` (716), `mentions` identifier-boundary guards (784, 789),
/// `json_string` control-character/space escaping (794, 799), and `StochasticEstimand` whitespace decode guards (871, 872).
#[test]
fn properties_estimand_portability_mentions_json_and_decode_whitespace_are_pinned() {
    let decl = EstimandDeclaration::new("mean\tenergy val", "ess>=400", "se<=0.01").unwrap();
    assert_eq!(decl.estimand(), "mean\tenergy val");
    assert_eq!(decl.convergence(), "ess>=400");
    assert_eq!(decl.uncertainty(), "se<=0.01");

    // to_json exercises json_string on control char '\t' (< 0x20), literal space ' ' (== 0x20), and letters (> 0x20).
    let props = OperationProperties::new(
        NumericalSemantics::EmpiricalEstimate,
        None,
        ReplayScope::None,
        StochasticEstimand::Declared(decl),
        Portability::new(&["aarch64"], &["rch"]).unwrap(),
    )
    .unwrap();
    let json = props.to_json();
    assert!(
        json.contains("\"estimand\":\"mean\\u0009energy val\""),
        "unexpected JSON escaping: {json}"
    );
    assert!(json.contains("\"convergence\":\"ess>=400\""), "{json}");
    assert!(json.contains("\"uncertainty\":\"se<=0.01\""), "{json}");

    // portability_from_cell aarch64/arm64 (716) and mentions word boundaries (784, 789).
    let p_aarch = portability_from_cell("aarch64").unwrap();
    assert_eq!(p_aarch.isas().collect::<Vec<_>>(), vec!["aarch64"]);
    let p_arm = portability_from_cell("arm64").unwrap();
    assert_eq!(p_arm.isas().collect::<Vec<_>>(), vec!["aarch64"]);
    assert!(portability_from_cell("foo_rch").unwrap().host_classes().next().is_none());
    assert!(portability_from_cell("rch_bar").unwrap().host_classes().next().is_none());
    assert!(portability_from_cell("arch").unwrap().host_classes().next().is_none());
    assert!(portability_from_cell("rcha").unwrap().host_classes().next().is_none());

    // StochasticEstimand decode rejects surrounding whitespace in each of the three fields independently (871, 872).
    for (est, conv, unc) in [
        (" mean", "ess>=400", "se<=0.01"),
        ("mean", " ess>=400", "se<=0.01"),
        ("mean", "ess>=400", " se<=0.01"),
    ] {
        let mut enc = Encoder::new();
        enc.raw(&[1]);
        enc.str_field(est);
        enc.str_field(conv);
        enc.str_field(unc);
        let bytes = enc.finish();
        let mut dec = Decoder::new(&bytes);
        assert!(
            StochasticEstimand::decode_payload(&mut dec).is_err(),
            "accepted untrimmed estimand ({est:?}, {conv:?}, {unc:?})"
        );
    }
}
