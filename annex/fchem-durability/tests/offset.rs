//! Synthetic challenges to moving both endpoints with a single thermometer.
#![forbid(unsafe_code)]

use fchem_durability::retention::{CorrectedBand, analyze_between, analyze_corrected};
use fchem_elements::{Rational as R, RationalInterval as I};

const SPLIT: &str = include_str!("../../../docs/examples/split-remelt.toml");
const LOSS: &str = include_str!("../../../docs/examples/pcm-retention.toml");

fn q(n: &str) -> R {
    n.parse().unwrap()
}

fn bounds(lo: &str, hi: &str) -> I {
    I::new(q(lo), q(hi)).unwrap()
}

fn read(text: &str) -> CorrectedBand {
    analyze_corrected(text, q("300.75"), q("301.75"), bounds("-0.75", "1.25"))
        .unwrap()
        .1
}

#[test]
fn both_end_corrections_gain_heat_but_an_interior_correction_loses_it() {
    let band = read(SPLIT);
    assert_eq!(band.duration_s, R::integer(10));
    let [first, later] = band.cycles.as_slice() else {
        panic!("expected two visits")
    };
    assert_eq!(first.indicated_mj, bounds("12.5", "75"));
    assert_eq!(first.change_j_per_g_original, I::point(R::ZERO));
    assert_eq!(later.indicated_mj, bounds("10", "30"));
    assert_eq!(later.change_j_per_g_original, bounds("-6.565", "1.7675"));
    assert_eq!(later.min_change_offset_k, q("1/4"));
    assert_eq!(later.max_change_offset_k, q("5/4"));
    assert_eq!(later.min_heat_offset_k, q("1/4"));
    for z in [band.offset_k.lo(), band.offset_k.hi()] {
        let (_, single) = analyze_corrected(SPLIT, band.start_k, band.end_k, I::point(z)).unwrap();
        assert_eq!(
            single.cycles[1].change_j_per_g_original,
            bounds("1.7325", "1.7675")
        );
    }
}

#[test]
fn neither_derivative_alone_finds_the_extreme_difference() {
    // P0 peaks at 10 mW after 20 s, P50 at 9 mW after 30 s.
    // On [10,20] the difference of the edge powers is t-12.
    // On [20,30] it is 32-6t/5. Neither root is a knot or a
    // stationary point of the individual heats.
    let text = LOSS
        .replace(r#"["20", "6", "2"]"#, r#"["30", "11", "2"]"#)
        .replace(r#"["20", "7", "2"]"#, r#"["20", "12", "2"]"#);
    let (_, result) = analyze_corrected(&text, q("301"), q("302"), bounds("-1", "2")).unwrap();
    let later = &result.cycles[1];
    assert_eq!(later.cycle_index, 50);
    assert_eq!(later.indicated_mj, bounds("15", "78.75"));
    assert_eq!(later.min_change_offset_k, q("4/5"));
    assert_eq!(later.max_change_offset_k, q("-2/3"));
    assert_eq!(later.change_j_per_g_original, bounds("-3.232", "202/75"));
    assert_eq!(later.max_heat_offset_k, q("-1/4"));
    assert_eq!(result.cycles[0].max_heat_offset_k, q("1/2"));
}

#[test]
fn identical_curves_retain_one_weighing_and_only_one_shared_gain() {
    let text = LOSS
        .replace(r#"["20", "6", "2"]"#, r#"["20", "7", "2"]"#)
        .replace(
            r#"original_mass_mg = ["10", "10"]"#,
            r#"original_mass_mg = ["8", "12"]"#,
        );
    let rows = read(&text).cycles;
    assert_eq!(rows[0].j_per_g_original, rows[1].j_per_g_original);
    assert_eq!(rows[1].change_j_per_g_original, I::point(R::ZERO));
    assert!(rows[0].indicated_mj.lo() < rows[0].indicated_mj.hi());
    let independent = read(&text.replace("shared", "per_scan"));
    // 43.75 mJ at the same offset in each scan, times 0.02, divided by 8 mg.
    assert_eq!(
        independent.cycles[1].change_j_per_g_original,
        bounds("-7/64", "7/64")
    );
    assert_eq!(
        independent.cycles[0].change_j_per_g_original,
        I::point(R::ZERO)
    );
    assert_eq!(
        read(&SPLIT.replace("shared", "per_scan")).cycles[1].change_j_per_g_original,
        bounds("-6.585", "1.7925")
    );
}

#[test]
fn unrecorded_heat_and_power_sign_do_not_move_the_captured_band() {
    let reversed = SPLIT
        .replace("endotherm-positive", "exotherm-positive")
        .replace(r#""12", "2""#, r#""-8", "2""#)
        .replace(r#""6", "2""#, r#""-2", "2""#)
        .replace(
            r#"indicated_mj = ["0", "0"]"#,
            r#"indicated_mj = ["2", "15"]"#,
        );
    for (a, b) in read(SPLIT).cycles.iter().zip(&read(&reversed).cycles) {
        assert_eq!(a.total_mj, b.total_mj);
        assert_eq!(a.change_j_per_g_original, b.change_j_per_g_original);
        assert_eq!(a.min_change_offset_k, b.min_change_offset_k);
        assert_eq!(a.max_change_offset_k, b.max_change_offset_k);
    }
    let blank = SPLIT.replace(r#""6", "2""#, r#""2", "2""#);
    let report = read(&blank);
    assert_eq!(report.cycles[1].indicated_mj, I::point(R::ZERO));
    assert_eq!(
        report.cycles[1].change_j_per_g_original,
        bounds("-7.575", "-1.2375")
    );
}

#[test]
fn replay_offsets_on_the_uncorrected_reader_at_both_gain_corners() {
    for text in [
        SPLIT.to_owned(),
        LOSS.to_owned(),
        LOSS.replace("shared", "per_scan"),
    ] {
        let band = read(&text);
        for (index, row) in band.cycles.iter().enumerate() {
            for (offset, is_change, high) in [
                (row.min_heat_offset_k, false, false),
                (row.max_heat_offset_k, false, true),
                (row.min_change_offset_k, true, false),
                (row.max_change_offset_k, true, true),
            ] {
                assert!(band.offset_k.contains(offset));
                let (_, exact) = analyze_between(
                    &text,
                    band.start_k.checked_sub(offset).unwrap(),
                    band.end_k.checked_sub(offset).unwrap(),
                )
                .unwrap();
                let observed = &exact.cycles[index];
                let (range, fixed) = if is_change {
                    (
                        row.change_j_per_g_original,
                        observed.change_j_per_g_original,
                    )
                } else {
                    (row.j_per_g_original, observed.response.j_per_g_original)
                };
                if high {
                    assert_eq!(range.hi(), fixed.hi());
                } else {
                    assert_eq!(range.lo(), fixed.lo());
                }
            }
        }
    }
}

#[test]
fn both_edges_must_fit_at_every_correction() {
    let outside = "FCHEM-PROT-EXTRACT-UNDEFINED";
    for (cold, hot, lo, hi) in [
        ("301", "302", "-1.001", "2"),
        ("301", "302", "-1", "2.001"),
        ("301", "301", "0", "0"),
        ("302", "301", "0", "0"),
        ("0", "1", "-299", "-299"),
        ("1", "2", "-299", "-299"),
    ] {
        let refusal = analyze_corrected(SPLIT, q(cold), q(hot), bounds(lo, hi)).unwrap_err();
        assert_eq!(refusal.code, outside);
        assert!(!refusal.next_actions.is_empty());
    }
    // A known correction can put both *corrected* temperatures above the recorded values.
    let (_, entire) = analyze_corrected(SPLIT, q("304"), q("308"), I::point(q("5"))).unwrap();
    assert_eq!(entire.cycles[1].indicated_mj, I::point(q("80")));
    assert_eq!(
        entire.cycles[1].change_j_per_g_original,
        bounds("-2.02", "-1.98")
    );
    for input in [
        SPLIT.replace(
            r#"window_correction_mj = ["0", "0"]"#,
            r#"window_correction_mj = ["0", "1"]"#,
        ),
        SPLIT.replace(r#"["0", "2", "2"]"#, r#"["0", "1", "2"]"#),
    ] {
        let refusal = analyze_corrected(&input, q("301"), q("302"), I::point(R::ZERO)).unwrap_err();
        assert_eq!(refusal.code, outside);
        assert!(refusal.reason.contains("scans.0"));
    }
}
