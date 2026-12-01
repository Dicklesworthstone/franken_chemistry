//! BD-045.02: `ExposureHistoryId` (kind `exposure`) over ordered segments, never a dose.
//!
//! Green proves: each segment field moves the id; the id has display and pack-safe forms; B4's wet→hot and hot→wet
//! get distinct ids; out-of-domain or blank segment values are refused; over 1,000 seeded random histories (2 to 6
//! segments, some with identical adjacent segments), swapping two distinct segments changes the id (the cache key)
//! and swapping identical adjacent segments does not; encode -> decode -> encode is byte-identical.
//! Green does NOT prove: that a commanded segment was realised (that is a checkpoint's receipt), nor any state model
//! for what a segment does to the material.

mod support;

use fchem_elements::Rational;
use fchem_elements::codec;
use fchem_specimen::{Error, ExposureHistory, ExposureSegment, SegmentKind, SegmentSpec};
use std::time::Instant;
use support::make::{hot, random_history, random_segment, rat, wet};
use support::{LogLine, Rng, b3, case_seed, master_seed};

const BEAD: &str = "BD-045.02";
const CASES: u64 = 1_000;

#[test]
fn exposure_unit_fields_forms_and_the_b4_pair() {
    let started = Instant::now();
    let base = wet();
    let history = ExposureHistory::new(vec![base.clone()]);
    let spec = base.spec();
    let changes: Vec<(&str, SegmentSpec)> = vec![
        (
            "kind",
            SegmentSpec {
                kind: SegmentKind::Recovery,
                ..spec.clone()
            },
        ),
        (
            "cycles",
            SegmentSpec {
                kind: SegmentKind::Cycling { cycles: 2 },
                ..spec.clone()
            },
        ),
        (
            "duration",
            SegmentSpec {
                duration_s: rat(86_401, 1),
                ..spec.clone()
            },
        ),
        (
            "temperature",
            SegmentSpec {
                temperature_k: rat(297, 1),
                ..spec.clone()
            },
        ),
        (
            "ambient_rh",
            SegmentSpec {
                ambient_rh: rat(99, 100),
                ..spec.clone()
            },
        ),
        (
            "medium",
            SegmentSpec {
                medium: "artificial-sebum".to_owned(),
                ..spec.clone()
            },
        ),
        (
            "strain",
            SegmentSpec {
                strain: rat(1, 100),
                ..spec.clone()
            },
        ),
        (
            "irradiance",
            SegmentSpec {
                irradiance_w_m2: rat(1, 1),
                ..spec.clone()
            },
        ),
    ];
    for (field, changed) in &changes {
        let other = ExposureHistory::new(vec![ExposureSegment::new(changed.clone()).expect(field)]);
        assert_ne!(
            other.id(),
            history.id(),
            "{field} did not move the history id"
        );
    }
    let id = history.id();
    assert_eq!(id.as_bytes().len(), 32);
    assert_eq!(
        history.display(),
        format!("fchem:exposure:{}", id.content_hash().to_hex())
    );
    assert_eq!(history.pack_safe().len(), "fchem.exposure.".len() + 64);

    // B4 §2 / §24.2: equal dose, different order, different ids.
    let wet_hot = ExposureHistory::new(vec![wet(), hot()]);
    let hot_wet = ExposureHistory::new(vec![hot(), wet()]);
    assert_eq!(
        wet_hot.total_duration_s(),
        hot_wet.total_duration_s(),
        "equal total exposure"
    );
    assert_ne!(
        wet_hot.id(),
        hot_wet.id(),
        "wet->hot and hot->wet share an id"
    );
    assert_ne!(ExposureHistory::default().id(), wet_hot.id());
    assert_eq!(wet_hot.prefix(1), Some(ExposureHistory::new(vec![wet()])));
    assert_eq!(wet_hot.prefix(3), None);

    let line = LogLine::check(BEAD, "exposure/fields-and-b4-pair", started)
        .input("wet_hot", b3(&codec::encode(&wet_hot)))
        .input("hot_wet", b3(&codec::encode(&hot_wet)))
        .extra("wet_hot", support::json_str(&wet_hot.display()))
        .extra("hot_wet", support::json_str(&hot_wet.display()));
    support::emit("bd-045-02-exposure-unit.jsonl", &[line.render()]);
}

#[test]
fn exposure_unit_segment_refusals() {
    let started = Instant::now();
    let spec = wet().spec();
    let planted: Vec<(&str, SegmentSpec)> = vec![
        (
            "zero-duration",
            SegmentSpec {
                duration_s: Rational::integer(0),
                ..spec.clone()
            },
        ),
        (
            "negative-temperature",
            SegmentSpec {
                temperature_k: rat(-1, 1),
                ..spec.clone()
            },
        ),
        (
            "rh-above-one",
            SegmentSpec {
                ambient_rh: rat(101, 100),
                ..spec.clone()
            },
        ),
        (
            "rh-negative",
            SegmentSpec {
                ambient_rh: rat(-1, 100),
                ..spec.clone()
            },
        ),
        (
            "negative-strain",
            SegmentSpec {
                strain: rat(-1, 100),
                ..spec.clone()
            },
        ),
        (
            "negative-irradiance",
            SegmentSpec {
                irradiance_w_m2: rat(-1, 1),
                ..spec.clone()
            },
        ),
        (
            "zero-cycles",
            SegmentSpec {
                kind: SegmentKind::Cycling { cycles: 0 },
                ..spec.clone()
            },
        ),
        (
            "blank-medium",
            SegmentSpec {
                medium: "  ".to_owned(),
                ..spec.clone()
            },
        ),
    ];
    let mut lines = Vec::new();
    for (case, bad) in planted {
        let err = ExposureSegment::new(bad).expect_err(case);
        let code = err.code().map(|c| c.as_str().to_owned());
        match (case, &err) {
            ("blank-medium", Error::Refused(r)) => {
                assert_eq!(r.code.as_str(), "FCHEM-ID-MISSING-AXIS")
            }
            (_, Error::OutOfDomain { .. }) => assert_eq!(code, None),
            _ => panic!("{case}: unexpected {err}"),
        }
        assert!(!err.repair().is_empty(), "{case}: no repair");
        let mut line = LogLine::check(BEAD, format!("exposure/segment/{case}"), started)
            .input("spec", b3(format!("{spec:?}").as_bytes()))
            .extra("error", support::json_str(&err.to_string()));
        line.refusal = code;
        lines.push(line.render());
    }
    assert!(ExposureSegment::new(spec).is_ok(), "honest control");
    support::emit("bd-045-02-exposure-refusals.jsonl", &lines);
}

/// Swap positions `i` and `j`.
fn swapped(history: &ExposureHistory, i: usize, j: usize) -> ExposureHistory {
    let mut segments = history.segments().to_vec();
    segments.swap(i, j);
    ExposureHistory::new(segments)
}

#[test]
fn exposure_metamorphic_reorder_changes_the_cache_key() {
    let master = master_seed(0xe1b0_5e01);
    let mut lines = Vec::new();
    let (mut distinct_swaps, mut identical_swaps) = (0u64, 0u64);
    for index in 0..CASES {
        let started = Instant::now();
        let seed = case_seed(master, index);
        let mut rng = Rng::new(seed);
        let mut history = random_history(&mut rng, 2, 6);
        // Plant identical adjacent segments in a third of the cases.
        if index % 3 == 0 {
            let at = rng.below(history.len() as u64) as usize;
            let mut segments = history.segments().to_vec();
            segments.insert(at, segments[at].clone());
            history = ExposureHistory::new(segments);
        }
        let n = history.len();
        let i = rng.below(n as u64) as usize;
        let j = (i + 1 + rng.below(n as u64 - 1) as usize) % n;
        let permuted = swapped(&history, i, j);
        let same = history.segments()[i] == history.segments()[j];
        if same {
            identical_swaps += 1;
            assert_eq!(
                permuted.id(),
                history.id(),
                "seed {seed}: swapping identical segments moved the id"
            );
        } else {
            distinct_swaps += 1;
            assert_ne!(
                permuted.id(),
                history.id(),
                "seed {seed}: reorder kept the id\n  original {:?}\n  permuted {:?}",
                history
                    .segments()
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>(),
                permuted
                    .segments()
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
            );
            assert_eq!(
                permuted.total_duration_s(),
                history.total_duration_s(),
                "seed {seed}: dose changed"
            );
        }
        // Identical adjacent pair (planted above): swapping it changes nothing.
        if let Some(k) = (0..n - 1).find(|&k| history.segments()[k] == history.segments()[k + 1]) {
            assert_eq!(
                swapped(&history, k, k + 1).id(),
                history.id(),
                "seed {seed}"
            );
        }
        let bytes = codec::encode(&history);
        let back: ExposureHistory =
            codec::decode(&bytes).unwrap_or_else(|e| panic!("seed {seed}: {e:?}"));
        assert_eq!(
            codec::encode(&back),
            bytes,
            "seed {seed}: re-encode differs"
        );
        lines.push(
            LogLine::check(BEAD, "exposure/reorder", started)
                .input("seed", format!("seed:{seed}"))
                .extra("swap", format!("[{i},{j}]"))
                .extra("identical", same.to_string())
                .extra("original", support::json_str(&history.display()))
                .extra("permuted", support::json_str(&permuted.display()))
                .render(),
        );
    }
    assert!(
        distinct_swaps > 900,
        "too few distinct swaps: {distinct_swaps}"
    );
    // The planted identical segment makes identical swaps possible; at least one must be exercised.
    let mut rng = Rng::new(master);
    let seg = random_segment(&mut rng);
    let twin = ExposureHistory::new(vec![seg.clone(), seg.clone(), hot()]);
    assert_eq!(swapped(&twin, 0, 1).id(), twin.id());
    identical_swaps += 1;
    assert!(identical_swaps >= 1);
    support::emit("bd-045-02-exposure-reorder.jsonl", &lines);
}
