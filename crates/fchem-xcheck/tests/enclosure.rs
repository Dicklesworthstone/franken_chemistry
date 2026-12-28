//! FW-58.02 unit tests: hand-computed enclosures, table lookups, refusals and the planted wrong inference.
//!
//! Every expected value below was computed by hand from the digits printed in `data/` and is asserted with
//! exact rational equality.

use fchem_xcheck::{
    Counts, MAX_COUNT, NO_STANDARD_WEIGHT, Rational, WeightKind, XcheckError, enclosure,
    enclosure_decimal, enclosure_fraction, enclosure_of_counts, enclosure_with_mu,
    molar_mass_constant, parse_formula, table, weighted_sums,
};

fn q(n: i128, d: i128) -> Rational {
    Rational::new(n, d).unwrap()
}

fn dec(s: &str) -> Rational {
    Rational::parse_decimal(s).unwrap()
}

const E15: i128 = 1_000_000_000_000_000;

// M_u (codata-2022-mu.tsv), converted from kg/mol by × 1000 (1e-3 kg/mol = 1 g/mol):
//   value = 1.00000000105e-3 kg/mol = 1.00000000105 g/mol
//   u     = 0.00000000031e-3 kg/mol = 0.00000000031 g/mol;  5u = 0.00000000155
//   μ_lo  = 1.00000000105 − 0.00000000155 = 0.99999999950 = 9999999995/10^10 = 1999999999/2000000000
//   μ_hi  = 1.00000000105 + 0.00000000155 = 1.00000000260 = 10000000026/10^10 = 5000000013/5000000000
#[test]
fn mu_interval_is_value_plus_minus_five_standard_uncertainties() {
    let mu = molar_mass_constant().unwrap();
    assert_eq!(mu.value, dec("1.00000000105"));
    assert_eq!(mu.standard_uncertainty, dec("0.00000000031"));
    assert_eq!(mu.lo, q(1_999_999_999, 2_000_000_000));
    assert_eq!(mu.hi, q(5_000_000_013, 5_000_000_000));
    assert_eq!(mu.lo.to_decimal_string().unwrap(), "0.9999999995");
    assert_eq!(mu.hi.to_decimal_string().unwrap(), "1.0000000026");
}

// H2O. H [1.00784, 1.00811], O [15.99903, 15.99977] (interval rows).
//   Σlow  = 2(1.00784) + 15.99903 = 2.01568 + 15.99903 = 18.01471
//   Σhigh = 2(1.00811) + 15.99977 = 2.01622 + 15.99977 = 18.01599
//   lo = 0.9999999995 × 18.01471 = 18.01471 − 18.01471 × 5e-10 = 18.01471 − 0.000000009007355
//      = 18.014709990992645
//   hi = 1.0000000026 × 18.01599 = 18.01599 + 18.01599 × 2.6e-9 = 18.01599 + 0.000000046841574
//      = 18.015990046841574
#[test]
fn h2o_enclosure_is_hand_computed() {
    let (lo, hi) = enclosure("H2O").unwrap();
    assert_eq!(lo, q(18_014_709_990_992_645, E15));
    assert_eq!(hi, q(18_015_990_046_841_574, E15));
    assert_eq!(lo.to_pair(), (3_602_941_998_198_529, 200_000_000_000_000));
    assert_eq!(hi.to_pair(), (9_007_995_023_420_787, 500_000_000_000_000));
    let (lo_s, hi_s) = enclosure_decimal("H2O").unwrap();
    assert_eq!(
        (lo_s.as_str(), hi_s.as_str()),
        ("18.014709990992645", "18.015990046841574")
    );
    assert_eq!(
        enclosure_fraction("H2O").unwrap(),
        (
            (3_602_941_998_198_529, 200_000_000_000_000),
            (9_007_995_023_420_787, 500_000_000_000_000)
        )
    );
    assert_eq!(
        weighted_sums(&parse_formula("H2O").unwrap()).unwrap(),
        (dec("18.01471"), dec("18.01599"))
    );
}

// CuSO4·5H2O: Cu 1, S 1, O 4 + 5 = 9, H 10.
//   Cu 63.546(3) → [63.543, 63.549]; S [32.059, 32.076]; O [15.99903, 15.99977]; H [1.00784, 1.00811].
//   Σlow  = 63.543 + 32.059 + 9(15.99903) + 10(1.00784) = 95.602 + 143.99127 + 10.0784 = 249.67167
//   Σhigh = 63.549 + 32.076 + 9(15.99977) + 10(1.00811) = 95.625 + 143.99793 + 10.0811 = 249.70403
//   lo = 249.67167 − 249.67167 × 5e-10 = 249.67167 − 0.000000124835835 = 249.671669875164165
//   hi = 249.70403 + 249.70403 × 2.6e-9 = 249.70403 + 0.000000649230478 = 249.704030649230478
#[test]
fn copper_sulfate_pentahydrate_enclosure_is_hand_computed() {
    let (lo, hi) = enclosure("CuSO4·5H2O").unwrap();
    assert_eq!(lo, q(249_671_669_875_164_165, E15));
    assert_eq!(hi, q(249_704_030_649_230_478, E15));
    assert_eq!(lo.to_pair(), (49_934_333_975_032_833, 200_000_000_000_000));
    assert_eq!(hi.to_pair(), (124_852_015_324_615_239, 500_000_000_000_000));
    assert_eq!(
        enclosure_decimal("CuSO4·5H2O").unwrap(),
        (
            "249.671669875164165".to_owned(),
            "249.704030649230478".to_owned()
        )
    );
    // The ASCII dot and an explicit grouping read the same.
    assert_eq!(enclosure("CuSO4.5H2O").unwrap(), (lo, hi));
    assert_eq!(enclosure("Cu(SO4)·5(H2O)").unwrap(), (lo, hi));
    let c = parse_formula("CuSO4·5H2O").unwrap();
    assert_eq!(
        [c.get("Cu"), c.get("S"), c.get("O"), c.get("H")],
        [1, 1, 9, 10]
    );
    assert_eq!(c.len(), 4);
}

// TDI, C9H6N2O2. C [12.0096, 12.0116]; H [1.00784, 1.00811]; N [14.00643, 14.00728]; O [15.99903, 15.99977].
//   Σlow  = 9(12.0096) + 6(1.00784) + 2(14.00643) + 2(15.99903)
//         = 108.0864 + 6.04704 + 28.01286 + 31.99806 = 174.14436
//   Σhigh = 9(12.0116) + 6(1.00811) + 2(14.00728) + 2(15.99977)
//         = 108.1044 + 6.04866 + 28.01456 + 31.99954 = 174.16716
//   lo = 174.14436 − 174.14436 × 5e-10 = 174.14436 − 0.00000008707218 = 174.14435991292782
//   hi = 174.16716 + 174.16716 × 2.6e-9 = 174.16716 + 0.000000452834616 = 174.167160452834616
#[test]
fn tdi_enclosure_is_hand_computed() {
    let (lo, hi) = enclosure("C9H6N2O2").unwrap();
    assert_eq!(lo, q(17_414_435_991_292_782, 100_000_000_000_000));
    assert_eq!(hi, q(174_167_160_452_834_616, E15));
    assert_eq!(lo.to_pair(), (8_707_217_995_646_391, 50_000_000_000_000));
    assert_eq!(hi.to_pair(), (21_770_895_056_604_327, 125_000_000_000_000));
    assert_eq!(
        enclosure_decimal("C9H6N2O2").unwrap(),
        (
            "174.14435991292782".to_owned(),
            "174.167160452834616".to_owned()
        )
    );
}

// Cu alone: 63.543 × 0.9999999995 = 63.543 − 0.0000000317715 = 63.5429999682285;
//           63.549 × 1.0000000026 = 63.549 + 0.0000001652274 = 63.5490001652274.
#[test]
fn single_value_element_enclosure_is_hand_computed() {
    assert_eq!(
        enclosure_decimal("Cu").unwrap(),
        ("63.5429999682285".to_owned(), "63.5490001652274".to_owned())
    );
}

#[test]
fn interval_elements_keep_their_printed_ends() {
    let t = table().unwrap();
    for (sym, lo, hi) in [
        ("H", "1.00784", "1.00811"),
        ("C", "12.0096", "12.0116"),
        ("N", "14.00643", "14.00728"),
        ("O", "15.99903", "15.99977"),
        ("Pb", "206.14", "207.94"),
    ] {
        let w = t.get(sym).unwrap();
        assert_eq!(w.kind, WeightKind::Interval, "{sym}");
        assert_eq!((w.low, w.high), (dec(lo), dec(hi)), "{sym}");
        assert_eq!(w.printed, format!("[{lo}, {hi}]"));
    }
    // The abridged value of H (1.0080) is not an end and is never used.
    assert_ne!(t.get("H").unwrap().low, dec("1.0080"));
}

// v(u): u is the parenthesised digits at the last printed digit of v.
//   Cu 63.546(3)       u = 3 × 10^-3  = 0.003       → [63.543, 63.549]
//   Fe 55.845(2)       u = 2 × 10^-3  = 0.002       → [55.843, 55.847]
//   Yb 173.045(10)     u = 10 × 10^-3 = 0.010       → [173.035, 173.055]
//   He 4.002602(2)     u = 2 × 10^-6  = 0.000002    → [4.002600, 4.002604]
//   Cs 132.90545196(6) u = 6 × 10^-8  = 0.00000006  → [132.90545190, 132.90545202]
#[test]
fn value_elements_use_v_plus_minus_u_at_the_last_digit() {
    let t = table().unwrap();
    for (sym, printed, lo, hi) in [
        ("Cu", "63.546(3)", "63.543", "63.549"),
        ("Fe", "55.845(2)", "55.843", "55.847"),
        ("Yb", "173.045(10)", "173.035", "173.055"),
        ("He", "4.002602(2)", "4.002600", "4.002604"),
        ("Cs", "132.90545196(6)", "132.90545190", "132.90545202"),
    ] {
        let w = t.get(sym).unwrap();
        assert_eq!(w.kind, WeightKind::Value, "{sym}");
        assert_eq!(w.printed, printed);
        assert_eq!((w.low, w.high), (dec(lo), dec(hi)), "{sym}");
    }
}

#[test]
fn table_has_84_weights_and_34_weightless_elements() {
    let t = table().unwrap();
    let el = t.elements();
    assert_eq!(el.len(), 84);
    assert_eq!(
        el.iter().filter(|e| e.kind == WeightKind::Interval).count(),
        14
    );
    assert_eq!(
        el.iter().filter(|e| e.kind == WeightKind::Value).count(),
        70
    );
    assert!(el.iter().all(|e| e.low.is_positive() && e.low < e.high));
    assert!(NO_STANDARD_WEIGHT.iter().all(|s| t.get(s).is_none()));
    let mut zs: Vec<u32> = el.iter().map(|e| e.z).collect();
    zs.extend([43, 61, 84, 85, 86, 87, 88, 89]);
    zs.extend(93..=118);
    zs.sort_unstable();
    assert_eq!(
        zs,
        (1..=118).collect::<Vec<u32>>(),
        "84 weights + 34 weightless = all 118 elements"
    );
}

fn refuses(formula: &str) -> XcheckError {
    match enclosure(formula) {
        Ok(v) => panic!("{formula:?} should refuse, got {v:?}"),
        Err(e) => e,
    }
}

#[test]
fn unknown_and_weightless_elements_refuse() {
    assert_eq!(
        refuses("Xx2O"),
        XcheckError::UnknownElement {
            pos: 0,
            symbol: "Xx".into()
        }
    );
    assert_eq!(
        refuses("H2Q"),
        XcheckError::UnknownElement {
            pos: 2,
            symbol: "Q".into()
        }
    );
    assert_eq!(
        refuses("Tc"),
        XcheckError::NoStandardWeight {
            pos: 0,
            symbol: "Tc".into()
        }
    );
    assert_eq!(
        refuses("PuO2"),
        XcheckError::NoStandardWeight {
            pos: 0,
            symbol: "Pu".into()
        }
    );
}

#[test]
fn zero_and_out_of_range_counts_refuse() {
    assert_eq!(refuses("H0"), XcheckError::ZeroCount { pos: 1 });
    assert_eq!(refuses("(OH)0"), XcheckError::ZeroCount { pos: 4 });
    assert_eq!(refuses("H2O·0H2O"), XcheckError::ZeroCount { pos: 5 });
    assert_eq!(refuses("H02"), XcheckError::LeadingZeroCount { pos: 1 });
    // 2^53 = 9007199254740992 is admitted; one more is not.
    assert_eq!(
        parse_formula("H9007199254740992").unwrap().get("H"),
        MAX_COUNT
    );
    assert!(enclosure("H9007199254740992").is_ok());
    assert_eq!(
        refuses("H9007199254740993"),
        XcheckError::CountTooLarge { pos: 1 }
    );
    assert_eq!(
        refuses("H99999999999999999999999999"),
        XcheckError::CountTooLarge { pos: 1 }
    );
    // (2^52 + 1) × 2 = 2^53 + 2, and 2^53 + 1 by repetition.
    assert_eq!(
        refuses("(H4503599627370497)2"),
        XcheckError::TotalCountTooLarge { symbol: "H".into() }
    );
    assert_eq!(
        refuses("H9007199254740992H"),
        XcheckError::TotalCountTooLarge { symbol: "H".into() }
    );
}

#[test]
fn malformed_parentheses_refuse() {
    let paren = |f: &str| match refuses(f) {
        XcheckError::MalformedParentheses { pos, .. } => pos,
        other => panic!("{f:?}: expected malformed parentheses, got {other:?}"),
    };
    assert_eq!(paren("(OH"), 0);
    assert_eq!(paren("Ca(OH"), 2);
    assert_eq!(paren("((H)"), 0);
    assert_eq!(paren("OH)"), 2);
    assert_eq!(paren("Ca(OH)2)"), 7);
    assert_eq!(paren("()"), 0);
    assert_eq!(paren("H(())"), 2);
    assert_eq!(paren("(CuSO4·5H2O)"), 6);
    assert_eq!(paren("[]"), 0);
    assert_eq!(paren("Fe]"), 2);
    assert_eq!(paren("[Fe(CN)6"), 0);
    assert_eq!(paren("[Fe(CN)6)"), 8);
    assert_eq!(paren("(H]"), 2);
    assert_eq!(paren("[Cu·H2O]"), 3);
}

// Counts worked out by hand. The enclosure must be that of the same composition written without brackets.
#[test]
fn square_brackets_group_like_parentheses() {
    let cases: [(&str, &[(&str, u64)]); 7] = [
        ("K4[Fe(CN)6]", &[("K", 4), ("Fe", 1), ("C", 6), ("N", 6)]),
        ("Fe4[Fe(CN)6]3", &[("Fe", 7), ("C", 18), ("N", 18)]),
        ("[Pt(NH3)2Cl2]", &[("Pt", 1), ("N", 2), ("H", 6), ("Cl", 2)]),
        (
            "[Co(NH3)6]Cl3",
            &[("Co", 1), ("N", 6), ("H", 18), ("Cl", 3)],
        ),
        ("Na[BH4]", &[("Na", 1), ("B", 1), ("H", 4)]),
        ("([Fe]2O)3", &[("Fe", 6), ("O", 3)]),
        (
            "K4[Fe(CN)6]·3H2O",
            &[("K", 4), ("Fe", 1), ("C", 6), ("N", 6), ("H", 6), ("O", 3)],
        ),
    ];
    for (formula, counts) in cases {
        let read = parse_formula(formula).unwrap_or_else(|e| panic!("{formula}: {e}"));
        assert_eq!(
            read,
            Counts::new(counts.iter().copied()).unwrap(),
            "{formula}"
        );
        assert_eq!(
            enclosure(formula).unwrap(),
            enclosure(&read.to_formula()).unwrap(),
            "{formula}"
        );
    }
}

#[test]
fn charges_refuse() {
    assert_eq!(refuses("H3O+"), XcheckError::Charge { pos: 3, ch: '+' });
    assert_eq!(refuses("SO4-2"), XcheckError::Charge { pos: 3, ch: '-' });
    assert_eq!(refuses("SO4^2-"), XcheckError::Charge { pos: 3, ch: '^' });
    assert_eq!(
        refuses("OH\u{207B}"),
        XcheckError::Charge {
            pos: 2,
            ch: '\u{207B}'
        }
    );
    assert_eq!(
        refuses("NH4\u{2212}"),
        XcheckError::Charge {
            pos: 3,
            ch: '\u{2212}'
        }
    );
}

#[test]
fn isotope_labels_refuse() {
    let iso = |f: &str| match refuses(f) {
        XcheckError::IsotopeLabel { pos, label } => (pos, label),
        other => panic!("{f:?}: expected an isotope label, got {other:?}"),
    };
    assert_eq!(iso("[13C]O2"), (0, "[13C]".to_owned()));
    assert_eq!(iso("C[2H]3"), (1, "[2H]".to_owned()));
    assert_eq!(iso("[2]H2O"), (0, "[2]".to_owned()));
    assert_eq!(iso("K4[Fe([13C]N)6]"), (6, "[13C]".to_owned()));
    assert_eq!(iso("[13"), (0, "[13".to_owned()));
    assert_eq!(iso("13CO2"), (0, "13C".to_owned()));
    assert_eq!(iso("C(13C)H4"), (2, "13C".to_owned()));
    assert_eq!(iso("D2O"), (0, "D".to_owned()));
    assert_eq!(iso("HTO"), (1, "T".to_owned()));
}

#[test]
fn empty_input_parts_and_stray_characters_refuse() {
    assert_eq!(refuses(""), XcheckError::Empty);
    assert_eq!(refuses("·H2O"), XcheckError::EmptyPart { pos: 0 });
    assert_eq!(refuses("CuSO4·"), XcheckError::EmptyPart { pos: 7 });
    assert_eq!(refuses("CuSO4··H2O"), XcheckError::EmptyPart { pos: 7 });
    assert_eq!(refuses("CuSO4·5"), XcheckError::EmptyPart { pos: 8 });
    assert_eq!(
        refuses("h2o"),
        XcheckError::UnexpectedChar { pos: 0, ch: 'h' }
    );
    assert_eq!(
        refuses("Hee"),
        XcheckError::UnexpectedChar { pos: 2, ch: 'e' }
    );
    assert_eq!(
        refuses("H2 O"),
        XcheckError::UnexpectedChar { pos: 2, ch: ' ' }
    );
    assert_eq!(
        refuses("H\u{2082}O"),
        XcheckError::UnexpectedChar {
            pos: 1,
            ch: '\u{2082}'
        }
    );
    assert_eq!(Counts::new([]), Err(XcheckError::Empty));
    // A count vector may hold zeros (0 ≤ nₑ), but not only zeros, and a zero entry's symbol is still checked.
    assert_eq!(Counts::new([("H", 0)]), Err(XcheckError::Empty));
    assert_eq!(
        Counts::new([("H", 2), ("O", 1), ("N", 0)]).unwrap(),
        parse_formula("H2O").unwrap()
    );
    assert_eq!(
        Counts::new([("H", 2), ("Xx", 0)]),
        Err(XcheckError::UnknownElement {
            pos: 0,
            symbol: "Xx".into()
        })
    );
}

#[test]
fn equivalent_spellings_read_the_same() {
    let h2o = parse_formula("H2O").unwrap();
    for f in ["HOH", "(H2O)", "H(OH)", "((H))2O", "H1H1O1", "OH2"] {
        assert_eq!(parse_formula(f).unwrap(), h2o, "{f}");
    }
    assert_eq!(
        parse_formula("Ca(OH)2").unwrap(),
        Counts::new([("Ca", 1), ("O", 2), ("H", 2)]).unwrap()
    );
    assert_eq!(
        parse_formula("((CH3)3C)2O").unwrap(),
        Counts::new([("C", 8), ("H", 18), ("O", 1)]).unwrap()
    );
    assert_eq!(parse_formula("Na2CO3·10H2O").unwrap().get("H"), 20);
}

// H2O at the midpoints: H 1.007975, O 15.9994, μ 1.00000000105.
//   Σmid = 2(1.007975) + 15.9994 = 18.01535
//   point = 18.01535 × 1.00000000105 = 18.01535 + 0.0000000189161175 = 18.0153500189161175
// The point lies inside [lo, hi], but the attainable value μ_hi·Σhigh = hi (every wₑ at its upper end, which is
// an allowed weight) differs from it, so the midpoint does not suffice for all allowed weights.
#[test]
fn midpoint_lies_inside_but_does_not_suffice() {
    let counts = parse_formula("H2O").unwrap();
    let t = table().unwrap();
    let mu = molar_mass_constant().unwrap();
    let half = q(1, 2);
    let mut sum_mid = Rational::ZERO;
    for (sym, n) in counts.iter() {
        let w = t.get(sym).unwrap();
        let mid = w
            .low
            .checked_add(w.high)
            .unwrap()
            .checked_mul(half)
            .unwrap();
        sum_mid = sum_mid
            .checked_add(
                mid.checked_mul(Rational::from_int(n.into()).unwrap())
                    .unwrap(),
            )
            .unwrap();
    }
    assert_eq!(sum_mid, dec("18.01535"));
    let point = mu.value.checked_mul(sum_mid).unwrap();
    assert_eq!(point, dec("18.0153500189161175"));
    let (lo, hi) = enclosure_of_counts(&counts).unwrap();
    assert!(lo < point && point < hi);
    // hi is attained by allowed weights and an allowed μ, and it is not the midpoint value.
    let (_, sum_high) = weighted_sums(&counts).unwrap();
    assert_eq!(mu.hi.checked_mul(sum_high).unwrap(), hi);
    assert_eq!(hi.checked_sub(point).unwrap(), dec("0.0006400279254565"));
}

// With μ taken as exactly 1 g/mol the interval would be [18.01471, 18.01599]. The allowed value
// μ_hi·Σhigh = 18.015990046841574 lies above it and μ_lo·Σlow = 18.014709990992645 below it, so the μ = 1
// interval does not enclose all allowed values: the planted wrong inference is caught.
#[test]
fn treating_mu_as_one_changes_the_enclosure_and_fails_to_enclose() {
    let counts = parse_formula("H2O").unwrap();
    let wrong = enclosure_with_mu(&counts, Rational::ONE, Rational::ONE).unwrap();
    assert_eq!(wrong, (dec("18.01471"), dec("18.01599")));
    let right = enclosure_of_counts(&counts).unwrap();
    assert_ne!(wrong, right);
    assert!(right.0 < wrong.0 && wrong.1 < right.1);
    for f in ["CuSO4·5H2O", "C9H6N2O2", "Cu"] {
        let c = parse_formula(f).unwrap();
        let w = enclosure_with_mu(&c, Rational::ONE, Rational::ONE).unwrap();
        let r = enclosure_of_counts(&c).unwrap();
        assert!(r.0 < w.0 && w.1 < r.1, "{f}");
    }
    assert_eq!(
        enclosure_with_mu(&counts, Rational::ZERO, Rational::ONE),
        Err(XcheckError::InvalidMuInterval)
    );
    assert_eq!(
        enclosure_with_mu(&counts, Rational::from_int(2).unwrap(), Rational::ONE),
        Err(XcheckError::InvalidMuInterval)
    );
}

#[test]
fn every_element_at_two_pow_53_is_exact_or_a_typed_overflow() {
    let t = table().unwrap();
    for e in t.elements() {
        let c = Counts::new([(e.symbol.as_str(), MAX_COUNT)]).unwrap();
        let (lo, hi) = enclosure_of_counts(&c).unwrap();
        assert!(lo < hi, "{}", e.symbol);
    }
    let all = Counts::new(t.elements().iter().map(|e| (e.symbol.as_str(), MAX_COUNT))).unwrap();
    match enclosure_of_counts(&all) {
        Ok((lo, hi)) => assert!(lo < hi),
        Err(e) => assert!(matches!(e, XcheckError::Overflow { .. }), "{e:?}"),
    }
}
