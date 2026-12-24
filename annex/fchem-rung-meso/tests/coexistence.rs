//! The two phases of a binary Flory-Huggins blend, against common tangents solved in 60 digits outside this repository's
//! code (Newton's method on equal slopes and one tangent line, with both residuals below 1e-45).

use fchem_elements::enclosure::Interval;
use fchem_elements::enclosure::phase_tpd::{Composition, FloryHuggins};
use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_rung_meso::cli::phase_stability as cli;
use fchem_rung_meso::migration::coexistence::{BinaryPhase, coexisting_phases};

fn exact(text: &str) -> Rational {
    text.parse().expect("a rational literal")
}

/// `a` or `a..b`.
fn ranges(values: &[&str]) -> Vec<RationalInterval> {
    values
        .iter()
        .map(|v| match v.split_once("..") {
            Some((lo, hi)) => RationalInterval::new(exact(lo), exact(hi)).expect("ordered"),
            None => RationalInterval::point(exact(v)),
        })
        .collect()
}

fn mixture(segments: &[&str], chi: &[&str]) -> FloryHuggins {
    FloryHuggins::new(&ranges(segments), &ranges(chi)).expect("a valid mixture")
}

/// A feed with this much of component 1.
fn feed(first: Rational) -> Composition {
    let rest = Rational::ONE.checked_sub(first).expect("in range");
    Composition::new(vec![first, rest]).expect("a valid feed")
}

fn phases(segments: [&str; 2], chi: &str, first: Rational) -> [BinaryPhase; 2] {
    coexisting_phases(&mixture(&segments, &[chi]), &feed(first)).expect("two phases")
}

/// The interval holds `value` and is no wider than `slack` times it.
fn encloses(found: Interval, value: f64, slack: f64, what: &str) {
    assert!(found.contains(value), "{what}: {found:?} misses {value}");
    assert!(
        found.width() <= slack * value,
        "{what}: {found:?} is loose around {value}"
    );
}

/// Segments, chi, component 1 in the feed; then component 1 in the first phase, component 2 in the second phase, and the
/// second phase's part of the volume.
type Case = ([&'static str; 2], &'static str, &'static str, [f64; 3]);
const TANGENTS: [Case; 6] = [
    (
        ["100", "100"],
        "0.05",
        "1/2",
        [0.007_188_064_182_671_623, 0.007_188_064_182_671_623, 0.5],
    ),
    // Metastable: the local check calls this feed stable.
    (
        ["1", "1"],
        "2.5",
        "0.2",
        [
            0.144_794_108_256_064_8,
            0.144_794_108_256_064_8,
            0.077_709_707_281_168_4,
        ],
    ),
    // Close to the critical point at chi = 2.
    (
        ["1", "1"],
        "2.05",
        "1/2",
        [0.366_074_619_748_319_45, 0.366_074_619_748_319_45, 0.5],
    ),
    (
        ["100", "1"],
        "0.8",
        "0.15",
        [
            1.653_599_504_944_674_3e-5,
            0.491_588_247_025_124_05,
            0.295_013_522_935_842_27,
        ],
    ),
    (
        ["50", "200"],
        "0.03",
        "0.4",
        [
            0.226_199_290_963_776_56,
            0.036_654_830_260_372_834,
            0.235_775_189_199_792_43,
        ],
    ),
    (
        ["1000", "1"],
        "0.6",
        "0.05",
        [
            1.890_293_422_457_144_3e-7,
            0.764_221_050_246_766_2,
            0.212_062_404_676_093_72,
        ],
    ),
];

#[test]
fn the_bounds_enclose_independent_common_tangents() {
    for ([n1, n2], chi, first, [poor, rich, share]) in TANGENTS {
        let first = exact(first);
        let what = format!("N {n1}, {n2}, chi {chi}");
        let found = phases([n1, n2], chi, first);
        encloses(found[0].fractions[0], poor, 1.3e-4, &what);
        encloses(found[1].fractions[1], rich, 1.3e-4, &what);
        encloses(found[1].share, share, 5e-4, &what);
        for phase in &found {
            let [one, two] = phase.fractions;
            assert!((one + two).contains(1.0), "{what}: {phase:?}");
        }
        assert!(
            (found[0].share + found[1].share).contains(1.0),
            "{what}: {found:?}"
        );
        // The phases together hold what the feed held.
        let held = found[0].share * found[0].fractions[0] + found[1].share * found[1].fractions[0];
        assert!(
            held.contains(first.numerator() as f64 / first.denominator() as f64),
            "{what}: {held:?}"
        );

        // With the components exchanged, the phases change places.
        let turned = Rational::ONE.checked_sub(first).expect("in range");
        let turned = phases([n2, n1], chi, turned);
        encloses(turned[0].fractions[0], rich, 1.3e-4, &what);
        encloses(turned[1].fractions[1], poor, 1.3e-4, &what);
        encloses(turned[0].share, share, 5e-4, &what);
    }
}

#[test]
fn a_range_of_inputs_gives_phases_for_all_of_it() {
    // Every blend in the range has its phases inside the bounds, and the bounds reach no further than its extremes.
    let found = phases(["1", "1"], "2.2..2.6", exact("1/2"));
    let (weak, strong) = (0.248_529_712_527_679_2, 0.123_971_181_672_184_54);
    for x in [found[0].fractions[0], found[1].fractions[1]] {
        assert!(x.contains(weak) && x.contains(strong), "{x:?}");
        assert!(
            x.lo() > strong * 0.999 && x.hi() < weak * 1.001,
            "{x:?} is loose"
        );
    }
    let found = phases(["90..110", "1"], "0.75..0.8", exact("0.15"));
    for (poor, rich, share) in [
        (
            3.634_770_259_847_020_4e-4,
            0.556_448_848_097_330_2,
            0.337_636_923_264_282_9,
        ),
        (
            9.196_388_785_981_446e-5,
            0.550_342_686_942_056_7,
            0.333_451_046_413_778_8,
        ),
        (
            4.210_143_848_682_561_4e-5,
            0.494_056_335_564_617_3,
            0.296_417_148_176_380_1,
        ),
        (
            6.496_785_493_141_293e-6,
            0.489_599_832_868_498_6,
            0.293_878_063_011_288_16,
        ),
    ] {
        assert!(found[0].fractions[0].contains(poor), "{found:?}");
        assert!(found[1].fractions[1].contains(rich), "{found:?}");
        assert!(found[1].share.contains(share), "{found:?}");
    }
    assert!(found[0].fractions[0].lo() > 6.4e-6 && found[0].fractions[0].hi() < 3.64e-4);
    assert!(found[1].fractions[1].lo() > 0.4895 && found[1].fractions[1].hi() < 0.5565);
}

#[test]
fn a_nearly_pure_phase_has_the_lower_bound_zero_and_no_fraction_above_one() {
    // The common tangent puts 1.93e-22 of each component into the other phase, below the last power of two that is tried.
    let found = phases(["1000", "1000"], "0.05", exact("0.3"));
    let [trace, bulk] = found[0].fractions;
    assert_eq!(trace.lo(), 0.0);
    assert!(trace.contains(1.928_749_847_96e-22) && trace.hi() < 1e-18);
    assert!(bulk.hi() == 1.0 && bulk.lo() > 0.999_999, "{bulk:?}");
    assert!(found[1].share.contains(0.3) && found[1].share.width() < 1e-12);
}

/// The example in annex/README.md. The reference solves equal chemical potentials in 60 digits, with the trace of polymer in
/// the liquid as a logarithm: 1.09e-40.
#[test]
fn the_plasticizer_example_of_the_guide_is_right() {
    let guide = include_str!("../../README.md").replace('\n', " ");
    let command = "fchem meso phase-stability --segments 1000 4 --chi 0.3 --feed 0.6 0.4 ";
    assert!(guide.contains(command));
    let [liquid, polymer] = phases(["1000", "4"], "0.3", exact("0.6"));
    let (kept, share) = (0.224_375_657_148_287_42, 0.773_570_357_260_835_5);
    encloses(polymer.fractions[1], kept, 1.3e-4, "kept");
    encloses(polymer.share, share, 5e-4, "share");
    encloses(liquid.share, 1.0 - share, 5e-4, "separated");
    assert!(liquid.fractions[0].contains(1.09e-40));
    for (part, percent) in [
        ("The polymer keeps", 100.0 * kept),
        ("plasticizer, and", 100.0 * (1.0 - share)),
    ] {
        let said = format!("{part} {percent:.1}% ");
        assert!(guide.contains(&said), "{said}");
    }
    let range = phases(["1000", "4"], "0.25..0.35", exact("0.6"));
    assert!(
        range[1].fractions[1].contains(kept)
            && range[1].fractions[1].contains(0.319_680_986_568_307_85)
    );
}

#[test]
fn a_blend_without_two_calculated_phases_is_refused() {
    let half = || feed(exact("1/2"));
    let stable = coexisting_phases(&mixture(&["1", "1"], &["1.5"]), &half()).expect_err("stable");
    assert!(stable.reason.contains("stays one phase"), "{stable}");
    let open = coexisting_phases(&mixture(&["1", "1"], &["1.9..2.1"]), &half()).expect_err("open");
    assert_eq!(open.code, RefusalCode::BoundUnproven);
    let three = Composition::new(vec![exact("0.4"), exact("0.2"), exact("0.4")]).expect("a feed");
    let model = mixture(&["1000", "1", "4"], &["0.3", "0.3", "0.9"]);
    let three = coexisting_phases(&model, &three).expect_err("three components");
    assert!(three.reason.contains("two components"), "{three}");
}

#[test]
fn the_command_prints_the_phases_and_calls_the_trial_a_trial() {
    let run = |line: &str| {
        let (record, code) = cli::execute(&line.split(' ').map(str::to_owned).collect::<Vec<_>>());
        assert_eq!(code, 0, "{record}");
        assert!(!record.contains("lower_phase"), "{record}");
        record
    };
    let two = run("--segments 100 100 --chi 0.05 --feed 1/2 1/2 --source illustrative");
    // 0.0071881 of the other component in each phase; the trial that proves the split is far from it.
    for part in [
        "\"schema\":\"fchem.phase-stability.v2\"",
        "\"phases\":[{\"component_1\":{\"lo\":0.007187",
        ",{\"component_1\":{\"lo\":0.99281",
        "\"trial_composition\":[\"1/4\",\"3/4\"]",
    ] {
        assert!(two.contains(part), "{part}: {two}");
    }
    assert!(!two.contains("\"note\""), "{two}");
    let three =
        run("--segments 1000 1 4 --chi 0.3 0.3 0.9 --feed 0.4 0.2 0.4 --source illustrative");
    assert!(!three.contains("\"phases\""), "{three}");
    assert!(
        three.contains("The phases are calculated for two components only."),
        "{three}"
    );
    let stable = run("--segments 1 1 --chi 1.5 --feed 0.5 0.5 --source illustrative");
    for absent in ["\"phases\"", "\"note\"", "trial_composition"] {
        assert!(!stable.contains(absent), "{stable}");
    }
}
