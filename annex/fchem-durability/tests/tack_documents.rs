//! FW-82.01: one reader for the sampled withdrawal and one for the panel, on text that the caller holds.
//!
//! The two examples are these commands with a file or standard input in front of them. Every number expected here was
//! worked out by hand from the synthetic traces in `examples/inputs`, which measure nothing.

use std::time::{Instant, SystemTime, UNIX_EPOCH};

use fchem_durability::cli::{probe_tack, tack_panel};
use fchem_durability::tack_documents::panel::{MAX_PANEL_BYTES, PanelAnswer, PanelDocuments};
use fchem_durability::tack_documents::{MAX_DOCUMENT_BYTES, Withdrawal};
use fchem_durability::{MAX_TACK_SAMPLES, Rational, Refusal, RefusalCode};
use fchem_elements::RationalInterval;
use fchem_elements::codec::document_hash;

const SINGLE: &str = include_str!("../examples/inputs/withdrawal.tack");
const PANEL: &str = include_str!("../examples/inputs/tack-panel/panel.exposure");
const A_WET: &str = include_str!("../examples/inputs/tack-panel/a-wet.tack");
const A_DRY: &str = include_str!("../examples/inputs/tack-panel/a-dry.tack");
const B_WET: &str = include_str!("../examples/inputs/tack-panel/b-wet.tack");

const METHOD: [&str; 11] = [
    "probe_material",
    "probe_geometry",
    "probe_surface_finish",
    "contact_time_s",
    "contact_pressure_pa",
    "debond_rate_m_s",
    "temperature_k",
    "relative_humidity",
    "film_thickness_m",
    "substrate",
    "contamination",
];

const ORIGINAL_AREA: &str = "1/10000";

fn q(value: &str) -> Rational {
    value.parse().unwrap()
}

/// One plan §56.0 log line per case, printed before its assertion.
struct Log {
    began: Instant,
    case: String,
    inputs: String,
}

impl Log {
    fn new(case: impl Into<String>, documents: &[&str], seed: u64) -> Self {
        let mut inputs = String::new();
        for (index, document) in documents.iter().enumerate() {
            inputs += &format!(
                "\"document_{index}\":\"b3:{}\",",
                document_hash(document).to_hex()
            );
        }
        Self {
            began: Instant::now(),
            case: case.into(),
            inputs: format!("{{{inputs}\"seed\":{seed}}}"),
        }
    }

    /// Print what was expected and what came, and fail the test when they differ.
    fn check(self, expected: &str, actual: &str, refusal: Option<&str>) {
        let same = expected == actual;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
        let z = now / 86_400 + 719_468;
        let (era, doe) = (z / 146_097, z % 146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = yoe + era * 400 + u64::from(month <= 2);
        let (h, m, s) = (now % 86_400 / 3600, now % 3600 / 60, now % 60);
        let revision = option_env!("FCHEM_GIT_REV").unwrap_or("unrecorded");
        let base = revision.strip_suffix("-dirty").unwrap_or(revision);
        println!(
            "{{\"bead\":\"BD-107\",\"budget\":{{\"cores\":1,\"rss_mib\":16384,\"wall_s\":3600}},\"colour\":null,\"crate\":\"fchem-durability\",\"detail\":{{\"fw_bead\":\"FW-82.01\",\"binary_rev\":{revision:?},\"case\":{:?},\"expected\":{expected:?},\"actual\":{actual:?}}},\"elapsed_ms\":{},\"git_rev\":{base:?},\"grants\":[],\"inputs\":{},\"journey\":null,\"outcome\":\"{}\",\"policy\":null,\"refusal\":{},\"run\":\"fw82-01-{now}\",\"stage\":\"tack-documents\",\"ts\":\"{year:04}-{month:02}-{day:02}T{h:02}:{m:02}:{s:02}+00:00\"}}",
            self.case,
            self.began.elapsed().as_millis(),
            self.inputs,
            if same { "PASS" } else { "FAIL" },
            refusal.map_or(String::from("null"), |code| format!("{code:?}")),
        );
        assert_eq!(expected, actual, "{}", self.case);
    }
}

/// `text` with the one line that starts with `name=` replaced, or left out for an empty `line`.
fn with(text: &str, name: &str, line: &str) -> String {
    let start = format!("{name}=");
    assert_eq!(
        text.lines().filter(|l| l.starts_with(&start)).count(),
        1,
        "{name}"
    );
    text.lines()
        .map(|l| if l.starts_with(&start) { line } else { l })
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn swap(text: &str, old: &str, new: &str) -> String {
    assert_eq!(text.matches(old).count(), 1, "{old}");
    text.replace(old, new)
}

/// The single trace with a calibration box: baseline offset, force gain, separation gain and area.
fn calibrated(offset: &str, force: &str, separation: &str, area: &str) -> String {
    format!(
        "{SINGLE}calibration_source=synthetic bounds\nbaseline_offset_n={offset}\nforce_gain={force}\nseparation_gain={separation}\narea_support_m2={area}\n"
    )
}

/// The one value of an exact result.
fn only(work: RationalInterval) -> Rational {
    assert_eq!(work.lo(), work.hi());
    work.lo()
}

/// Peak stress in Pa and work in J/m², or the refusal.
fn single(document: &str) -> Result<String, Refusal> {
    let read = Withdrawal::parse(document)?;
    let nominal = read.trace.reduce()?;
    let answer = format!(
        "{} Pa, {} J/m2",
        nominal.max_stress_pa,
        only(nominal.work_j_m2)
    );
    let Some(box_) = &read.calibration else {
        return Ok(answer);
    };
    let bounds = read.trace.reduce_with_calibration(box_)?;
    let (stress, work) = (bounds.max_stress_pa, bounds.work_j_m2);
    Ok(format!(
        "{answer}; [{}, {}] Pa, [{}, {}] J/m2",
        stress.lo(),
        stress.hi(),
        work.lo(),
        work.hi()
    ))
}

fn panel(schedule: &str, documents: &[String]) -> Result<PanelAnswer, Refusal> {
    let mut panel = PanelDocuments::new(schedule)?;
    for document in documents {
        panel.add(document)?;
    }
    panel.evaluate()
}

fn traces() -> Vec<String> {
    [A_WET, A_DRY, B_WET].map(str::to_owned).to_vec()
}

fn counts(answer: &PanelAnswer) -> String {
    let result = &answer.result;
    format!(
        "{} of {} to {} of {}, {} missing",
        result.certain_count,
        result.specimens.len(),
        result.possible_count,
        result.specimens.len(),
        answer.missing.len()
    )
}

/// A panel has one kind of refusal of its own, and passes on those of a single withdrawal.
fn refused<T>(result: Result<T, Refusal>) -> (RefusalCode, String) {
    let error = result.err().expect("a refusal");
    assert!(!error.next_actions.is_empty(), "{}", error.reason);
    (error.code, error.reason)
}

fn expect_refusal<T>(
    case: &str,
    documents: &[&str],
    result: Result<T, Refusal>,
    code: RefusalCode,
    says: &str,
) {
    let log = Log::new(case, documents, 0);
    let (found, reason) = refused(result);
    let expected = format!("{}: {says}", code.as_str());
    let actual = if reason.contains(says) {
        format!("{}: {says}", found.as_str())
    } else {
        format!("{}: {reason}", found.as_str())
    };
    log.check(&expected, &actual, Some(found.as_str()));
}

#[test]
fn a_withdrawal_keeps_every_declared_field() {
    let read = Withdrawal::parse(SINGLE).unwrap();
    let (trace, method) = (&read.trace, &read.trace.method);
    for (name, value) in [
        ("specimen", &trace.specimen),
        ("checkpoint", &trace.checkpoint),
        ("trace_source", &trace.trace_source),
        ("baseline_source", &trace.baseline_source),
        ("area_source", &trace.area_source),
        ("failure_mode", &trace.failure_mode),
        ("residue", &trace.residue),
        ("probe_material", &method.probe_material),
        ("probe_geometry", &method.probe_geometry),
        ("probe_surface_finish", &method.probe_surface_finish),
        ("substrate", &method.substrate),
        ("contamination", &method.contamination),
    ] {
        assert!(SINGLE.contains(&format!("\n{name}={value}\n")), "{name}");
    }
    for (name, value) in [
        ("original_area_m2", trace.original_area_m2),
        ("contact_time_s", method.contact_time_s),
        ("contact_pressure_pa", method.contact_pressure_pa),
        ("debond_rate_m_s", method.debond_rate_m_s),
        ("temperature_k", method.temperature_k),
        ("relative_humidity", method.relative_humidity),
        ("film_thickness_m", method.film_thickness_m),
    ] {
        assert!(SINGLE.contains(&format!("\n{name}={value}\n")), "{name}");
    }
    assert_eq!((&read.calibration, &read.location), (&None, &None));
    let log = Log::new("worked withdrawal", &[SINGLE], 0);
    log.check("20000 Pa, 30 J/m2", &single(SINGLE).unwrap(), None);
}

#[test]
fn every_mandatory_field_is_required_and_named() {
    let others = [
        "origin",
        "specimen",
        "checkpoint",
        "trace_source",
        "baseline_source",
        "original_area_m2",
        "area_source",
        "failure_mode",
        "residue",
    ];
    for name in METHOD.into_iter().chain(others) {
        let text = with(SINGLE, name, "");
        expect_refusal(
            &format!("without {name}"),
            &[&text],
            Withdrawal::parse(&text),
            RefusalCode::MissingAxis,
            &format!("missing {name}"),
        );
    }
}

#[test]
fn malformed_contacts_and_methods_are_refused() {
    let axis = RefusalCode::MissingAxis;
    for (name, value) in [
        ("contact_time_s", "-1"),
        ("contact_pressure_pa", "-1"),
        ("debond_rate_m_s", "0"),
        ("temperature_k", "0"),
        ("film_thickness_m", "0"),
        ("relative_humidity", "1.01"),
        ("probe_material", ""),
    ] {
        let text = with(SINGLE, name, &format!("{name}={value}"));
        let log = Log::new(format!("{name}={value}"), &[&text], 0);
        let (code, _) = refused(single(&text));
        log.check(axis.as_str(), code.as_str(), Some(code.as_str()));
    }
    let undefined = RefusalCode::ExtractUndefined;
    for (case, text, says) in [
        (
            "a unit after a number",
            with(SINGLE, "contact_time_s", "contact_time_s=2 s"),
            "contact_time_s requires",
        ),
        (
            "an unknown origin",
            with(SINGLE, "origin", "origin=measured"),
            "origin",
        ),
        (
            "a field twice",
            format!("{SINGLE}specimen=another\n"),
            "duplicate field specimen",
        ),
        (
            "an unknown field",
            format!("{SINGLE}probe_area_m2=1\n"),
            "unknown field probe_area_m2",
        ),
        (
            "a line without =",
            format!("{SINGLE}sample 0.006\n"),
            "expected key=value at line 25",
        ),
        (
            "a sample with one column",
            format!("{SINGLE}sample=0.006\n"),
            "line 25: sample needs two columns",
        ),
        (
            "a sample with a unit",
            format!("{SINGLE}sample=0.006,-1 N\n"),
            "line 25: tensile_force_n requires",
        ),
        (
            "a site without its exposure",
            format!("{SINGLE}probe_site=left\n"),
            "must be supplied together",
        ),
        (
            "an exposure without its site",
            format!("{SINGLE}exposure_protocol=dry\n"),
            "must be supplied together",
        ),
    ] {
        expect_refusal(case, &[&text], single(&text), undefined, says);
    }
}

#[test]
fn machines_write_powers_of_ten() {
    let plain = resampled(SINGLE, "sample=0,-2\nsample=0.002,2\nsample=0.005,-1\n");
    let export = resampled(
        SINGLE,
        "sample=0.00E+00,-2.0e0\nsample=2.0E-03,0.2E1\nsample=5e-3,-1000E-3\n",
    );
    let log = Log::new("powers of ten", &[&export], 0);
    log.check(&single(&plain).unwrap(), &single(&export).unwrap(), None);
    for wrong in ["2e", "e-3", "2e0.5", "1/5e2", "2e31", "2e-3e1", "2 e-3"] {
        let text = resampled(
            SINGLE,
            &format!("sample=0,-2\nsample={wrong},2\nsample=5000,-1\n"),
        );
        expect_refusal(
            &format!("no number: {wrong}"),
            &[&text],
            single(&text),
            RefusalCode::ExtractUndefined,
            "requires a finite decimal",
        );
    }
}

#[test]
fn only_complete_tension_counts() {
    for (case, samples, expected) in [
        (
            "compression only",
            "sample=0,-2\nsample=0.002,-1\nsample=0.005,-3\n",
            "0 Pa, 0 J/m2",
        ),
        (
            "touches zero and goes back",
            "sample=0,-2\nsample=0.002,0\nsample=0.005,-1\n",
            "0 Pa, 0 J/m2",
        ),
        (
            // Triangles of 2 N over 2 mm and 1 N over 2 mm: 0.003 J on 1 cm².
            "two pulls with compression between them",
            "sample=0,0\nsample=0.001,2\nsample=0.002,0\nsample=0.003,-1\nsample=0.004,0\nsample=0.005,1\nsample=0.006,0\n",
            "20000 Pa, 30 J/m2",
        ),
    ] {
        let text = resampled(SINGLE, samples);
        let log = Log::new(case, &[&text], 0);
        log.check(expected, &single(&text).unwrap(), None);
    }
    for (case, samples, says) in [
        (
            "starts under tension",
            "sample=0,1\nsample=0.002,2\nsample=0.005,-1\n",
            "omits a tensile onset",
        ),
        (
            "ends under tension",
            "sample=0,-2\nsample=0.002,2\n",
            "omits a return to baseline",
        ),
        ("one sample", "sample=0,-2\n", "between 2 and 16384 samples"),
        (
            "separation goes back",
            "sample=0,-2\nsample=0.002,2\nsample=0.001,-1\n",
            "increase strictly",
        ),
        (
            "separation stands still",
            "sample=0,-2\nsample=0.002,2\nsample=0.002,-1\n",
            "increase strictly",
        ),
    ] {
        let text = resampled(SINGLE, samples);
        expect_refusal(
            case,
            &[&text],
            single(&text),
            RefusalCode::ExtractUndefined,
            says,
        );
    }
}

fn resampled(text: &str, samples: &str) -> String {
    let kept: Vec<_> = text.lines().filter(|l| !l.starts_with("sample=")).collect();
    format!("{}\n{samples}", kept.join("\n"))
}

/// Correct the recorded trace by hand at one corner of the box and reduce it with exact calibration.
fn corner(offset: &str, force: &str, separation: &str, area: &str) -> (Rational, Rational) {
    let mut trace = Withdrawal::parse(SINGLE).unwrap().trace;
    for sample in &mut trace.samples {
        let corrected = sample.tensile_force_n.checked_sub(q(offset)).unwrap();
        sample.tensile_force_n = corrected.checked_mul(q(force)).unwrap();
        sample.separation_m = sample.separation_m.checked_mul(q(separation)).unwrap();
    }
    trace.original_area_m2 = q(area);
    let answer = trace.reduce().unwrap();
    (answer.max_stress_pa, only(answer.work_j_m2))
}

#[test]
fn calibration_bounds_are_reached_at_the_sixteen_corners() {
    let (offsets, forces) = (["-1/2", "1/2"], ["9/10", "11/10"]);
    let (separations, areas) = (["4/5", "6/5"], ["0.00009", "0.00011"]);
    let text = calibrated("-1/2,1/2", "9/10,11/10", "4/5,6/5", "0.00009,0.00011");
    let expected = "20000 Pa, 30 J/m2; [135000/11, 275000/9] Pa, [243/22, 275/4] J/m2";
    let log = Log::new("calibration box", &[&text], 0);
    log.check(expected, &single(&text).unwrap(), None);

    let read = Withdrawal::parse(&text).unwrap();
    let bounds = read
        .trace
        .reduce_with_calibration(read.calibration.as_ref().unwrap())
        .unwrap();
    let mut corners = Vec::new();
    for offset in offsets {
        for force in forces {
            for separation in separations {
                for area in areas {
                    corners.push(corner(offset, force, separation, area));
                }
            }
        }
    }
    assert_eq!(corners.len(), 16);
    let (stresses, works): (Vec<_>, Vec<_>) = corners.into_iter().unzip();
    for (values, bounds) in [(stresses, bounds.max_stress_pa), (works, bounds.work_j_m2)] {
        assert_eq!(*values.iter().min().unwrap(), bounds.lo());
        assert_eq!(*values.iter().max().unwrap(), bounds.hi());
    }
}

#[test]
fn a_wider_calibration_never_gives_a_narrower_answer() {
    let mut last: Option<[Rational; 4]> = None;
    for step in 0..=8 {
        // From the exact instrument to ±0.8 N, ±40 %, ±40 % and ±40 %.
        let part = Rational::new(step, 20).unwrap();
        let (lo, hi) = (
            Rational::ONE.checked_sub(part).unwrap(),
            Rational::ONE.checked_add(part).unwrap(),
        );
        let offset = part.checked_mul(Rational::integer(2)).unwrap();
        let area = |gain: Rational| gain.checked_mul(q(ORIGINAL_AREA)).unwrap();
        let text = calibrated(
            &format!("-{offset},{offset}"),
            &format!("{lo},{hi}"),
            &format!("{lo},{hi}"),
            &format!("{},{}", area(lo), area(hi)),
        );
        let read = Withdrawal::parse(&text).unwrap();
        let bounds = read
            .trace
            .reduce_with_calibration(read.calibration.as_ref().unwrap())
            .unwrap();
        let (stress, work) = (bounds.max_stress_pa, bounds.work_j_m2);
        assert!(stress.contains(q("20000")) && work.contains(q("30")));
        let now = [stress.lo(), stress.hi(), work.lo(), work.hi()];
        if let Some(before) = last {
            assert!(now[0] < before[0] && now[1] > before[1], "stress at {step}");
            assert!(now[2] < before[2] && now[3] > before[3], "work at {step}");
        } else {
            assert_eq!(now, [q("20000"), q("20000"), q("30"), q("30")]);
        }
        last = Some(now);
    }
}

#[test]
fn an_impossible_calibration_is_refused() {
    let undefined = RefusalCode::ExtractUndefined;
    let one = "1,1";
    let area = "0.0001,0.0001";
    for (case, text, says) in [
        (
            "force gain without one",
            calibrated("0,0", "1.01,1.1", one, area),
            "contain one",
        ),
        (
            "separation gain without one",
            calibrated("0,0", one, "0.8,0.99", area),
            "contain one",
        ),
        (
            "gain down to zero",
            calibrated("0,0", "0,1", one, area),
            "must be positive",
        ),
        (
            "area without the nominal area",
            calibrated("0,0", one, one, "0.00011,0.00012"),
            "contain nominal area",
        ),
        (
            "offset without zero",
            calibrated("0.1,0.2", one, one, area),
            "must contain zero",
        ),
        (
            "bounds in the wrong order",
            calibrated("0,0", "1.1,0.9", one, area),
            "force_gain bounds are reversed",
        ),
        (
            "one bound",
            calibrated("0", one, one, area),
            "baseline_offset_n needs low,high",
        ),
        (
            // With an offset of -1.1 N the last sample still pulls, so the trace ends too early.
            "a trace too short for its offset",
            calibrated("-1.1,0", one, one, area),
            "omits a return to baseline",
        ),
    ] {
        expect_refusal(case, &[&text], single(&text), undefined, says);
    }
    let full = calibrated("0,0", one, one, area);
    for name in [
        "baseline_offset_n",
        "force_gain",
        "separation_gain",
        "area_support_m2",
    ] {
        let text = with(&full, name, "");
        expect_refusal(
            &format!("calibration without {name}"),
            &[&text],
            single(&text),
            RefusalCode::MissingAxis,
            &format!("missing {name}"),
        );
    }
    // Without a source the bounds belong to nothing, and they are not dropped in silence.
    let text = with(&full, "calibration_source", "");
    expect_refusal(
        "calibration without its source",
        &[&text],
        single(&text),
        undefined,
        "unknown field area_support_m2",
    );
}

#[test]
fn moved_and_split_traces_give_the_same_answer() {
    // A linear congruential generator: the same traces on every machine.
    let seed = 8201_u64;
    let mut state = seed;
    let mut next = |below: u64| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) % below
    };
    let write = |points: &[(i128, i128)], shift: i128| {
        points
            .iter()
            .map(|(x, y)| format!("sample={}/100000,{y}/12\n", x + shift))
            .collect::<String>()
    };
    for round in 0..40 {
        let (mut x, mut points) = (0_i128, vec![(0_i128, -12_i128)]);
        for _ in 0..3 + next(9) {
            x += 2 + 2 * i128::from(next(40));
            points.push((x, 12 * (i128::from(next(9)) - 3)));
        }
        points.push((x + 20, -12));
        let mut split = Vec::new();
        for pair in points.windows(2) {
            let ((a, f), (b, g)) = (pair[0], pair[1]);
            split.extend([(a, f), (i128::midpoint(a, b), i128::midpoint(f, g))]);
        }
        split.push(points[points.len() - 1]);
        let answer = |points: &[(i128, i128)], shift: i128| {
            let text = resampled(SINGLE, &write(points, shift));
            single(&text).unwrap()
        };
        let plain = resampled(SINGLE, &write(&points, 0));
        let expected = answer(&points, 0);
        for (name, points, shift) in [
            ("moved", &points, 700),
            ("split", &split, 0),
            ("moved and split", &split, 13),
        ] {
            let log = Log::new(format!("{name}, trace {round}"), &[&plain], seed);
            log.check(&expected, &answer(points, shift), None);
        }
    }
}

#[test]
fn size_limits_hold_at_the_last_byte_and_the_last_sample() {
    let padded = |text: &str, bytes: usize| {
        let mut text = text.to_owned();
        text.push('#');
        text.extend(std::iter::repeat_n('x', bytes - text.len()));
        assert_eq!(text.len(), bytes);
        text
    };
    let full = padded(SINGLE, MAX_DOCUMENT_BYTES);
    assert_eq!(single(&full).unwrap(), "20000 Pa, 30 J/m2");
    let over = padded(SINGLE, MAX_DOCUMENT_BYTES + 1);
    expect_refusal(
        "one byte over 1 MiB",
        &[&over],
        single(&over),
        RefusalCode::ExtractUndefined,
        "exceeds 1 MiB",
    );

    let samples = |count: usize| {
        let rows: String = (0..count)
            .map(|index| format!("sample={index},-1\n"))
            .collect();
        resampled(SINGLE, &rows)
    };
    assert_eq!(single(&samples(MAX_TACK_SAMPLES)).unwrap(), "0 Pa, 0 J/m2");
    let over = samples(MAX_TACK_SAMPLES + 1);
    expect_refusal(
        "one sample too many",
        &[&over],
        single(&over),
        RefusalCode::ExtractUndefined,
        "too many withdrawal samples",
    );

    // The schedule, fifteen full documents and what is left of the sixteenth fill the panel to the last byte.
    let mut documents = PanelDocuments::new(PANEL).unwrap();
    for _ in 0..15 {
        assert_eq!(documents.next_limit(), MAX_DOCUMENT_BYTES);
        documents.add(&padded(A_WET, MAX_DOCUMENT_BYTES)).unwrap();
    }
    let left = MAX_PANEL_BYTES - 15 * MAX_DOCUMENT_BYTES - PANEL.len();
    assert_eq!(documents.next_limit(), left);
    // Refused withdrawals (malformed or uncalibrated) must not consume remaining panel byte budget.
    let bad_trace = padded("not a valid trace\n", left);
    assert!(documents.add(&bad_trace).is_err());
    assert_eq!(documents.next_limit(), left);
    let uncalibrated = padded(SINGLE, left);
    assert!(documents.add(&uncalibrated).is_err());
    assert_eq!(documents.next_limit(), left);
    let over = padded(A_WET, left + 1);
    expect_refusal(
        "one byte over 16 MiB",
        &[&over],
        documents.add(&over),
        RefusalCode::DurabilityPathLawUndeclared,
        "total input byte limit",
    );
    documents.add(&padded(A_WET, left)).unwrap();
    assert_eq!(documents.next_limit(), 0);
    expect_refusal(
        "a full panel",
        &[A_WET],
        documents.add(A_WET),
        RefusalCode::DurabilityPathLawUndeclared,
        "total input byte limit",
    );
    let schedule = padded(PANEL, MAX_DOCUMENT_BYTES + 1);
    expect_refusal(
        "a schedule over 1 MiB",
        &[&schedule],
        PanelDocuments::new(schedule.as_str()).map(|_| ()),
        RefusalCode::DurabilityPathLawUndeclared,
        "per-document",
    );
}

#[test]
fn a_panel_counts_all_planned_specimens() {
    let documents = traces();
    let all = [PANEL, A_WET, A_DRY, B_WET];
    // Limit 20 J/m². A gives 30 to 60 wet and 10 to 20 dry, B 20 to 40 wet, and the dry visit of B is missing.
    for (event, expected) in [
        ("event=first", "1 of 2 to 2 of 2, 1 missing"),
        ("event=terminal", "0 of 2 to 1 of 2, 1 missing"),
        (
            "event=persistent\ndwell_s=10",
            "0 of 2 to 1 of 2, 1 missing",
        ),
    ] {
        let schedule = with(PANEL, "event", event);
        let log = Log::new(event.replace('\n', ", "), &all, 0);
        let answer = panel(&schedule, &documents).unwrap();
        log.check(expected, &counts(&answer), None);
        let missing = &answer.missing[0];
        assert_eq!(
            [&missing.specimen, &missing.checkpoint, &missing.reason],
            ["B", "dry", "post-drying acquisition unavailable"]
        );
        assert_eq!(answer.result.specimens[1].supports[1], None);
    }
    // One specimen of the plan has no trace at all. It still counts, and it may have failed.
    let schedule = swap(
        PANEL,
        "visit=B|wet|left|B/wet",
        "missing=B|wet|film destroyed",
    );
    let log = Log::new("a specimen without any trace", &all[..3], 0);
    let answer = panel(&schedule, &documents[..2]).unwrap();
    log.check("1 of 2 to 2 of 2, 2 missing", &counts(&answer), None);
}

/// What one visit is known to be: clear, above, open because of its calibration, or missing.
const STATES: [(&str, &[bool]); 4] = [
    ("1", &[false]),
    ("3", &[true]),
    ("2", &[false, true]),
    ("", &[false, true]),
];

/// Every combination of the four states over three inspections, one specimen each, against a plain list of all outcomes.
#[test]
fn an_open_visit_says_what_it_would_settle() {
    type Event = fn(&[bool]) -> bool;
    let mut visits = String::new();
    let mut documents = Vec::new();
    let labels = ["wet", "damp", "dry"];
    let states = |specimen: usize| [specimen / 16, specimen / 4 % 4, specimen % 4];
    for specimen in 0..64 {
        visits += &format!("specimen=S{specimen}\n");
        for (label, state) in labels.iter().zip(states(specimen)) {
            let force = STATES[state].0;
            if force.is_empty() {
                visits += &format!("missing=S{specimen}|{label}|not measured\n");
                continue;
            }
            visits += &format!("visit=S{specimen}|{label}|site-{label}|S{specimen}/{label}\n");
            let mut text = with(A_WET, "probe_site", &format!("probe_site=site-{label}"));
            for (name, value) in [
                ("specimen", format!("S{specimen}")),
                ("checkpoint", (*label).to_owned()),
                ("trace_source", format!("S{specimen}/{label}")),
            ] {
                text = with(&text, name, &format!("{name}={value}"));
            }
            documents.push(swap(&text, "0.001,3", &format!("0.001,{force}")));
        }
    }
    let head = PANEL.split("checkpoint=").next().unwrap();
    let head = format!("{head}checkpoint=10|wet\ncheckpoint=20|damp\ncheckpoint=30|dry\n{visits}");
    let events: [(&str, usize, Event); 5] = [
        ("event=first", 3, |path| path.contains(&true)),
        ("event=first", 2, |path| path.contains(&true)),
        ("event=terminal", 3, |path| path[path.len() - 1]),
        ("event=persistent\ndwell_s=10", 3, |path| {
            path.windows(2).any(|two| two == [true; 2])
        }),
        ("event=persistent\ndwell_s=20", 3, |path| path == [true; 3]),
    ];
    for (event, inspections, happens) in events {
        let schedule = with(&head, "event", event);
        let horizon = format!("horizon_s={inspections}0");
        let schedule = with(&schedule, "horizon_s", &horizon);
        let log = Log::new(format!("{event}, {horizon}"), &[&schedule], 0);
        let answer = panel(&schedule, &documents).unwrap();
        let mut expected = Vec::new();
        let mut relevant = vec![false; labels.len()];
        for specimen in 0..64 {
            let states = &states(specimen)[..inspections];
            // Every path that the states allow, and whether the event happens on it.
            let mut paths = vec![Vec::new()];
            for &state in states {
                paths = paths
                    .iter()
                    .flat_map(|path| {
                        let next = STATES[state].1.iter();
                        next.map(move |above| [path.clone(), vec![*above]].concat())
                    })
                    .collect();
            }
            let settled = |at: Option<(usize, bool)>| {
                let kept = paths
                    .iter()
                    .filter(|p| at.is_none_or(|(i, above)| p[i] == above));
                let found: Vec<bool> = kept.map(|path| happens(path)).collect();
                let all_agree = found.iter().all(|one| *one == found[0]);
                all_agree.then_some(found[0])
            };
            // Whether the event turns on this visit for at least one outcome of the others.
            let matters = |at: usize| {
                paths.iter().any(|path| {
                    let mut turned = path.clone();
                    turned[at] = !turned[at];
                    happens(path) != happens(&turned)
                })
            };
            if settled(None).is_some() {
                continue;
            }
            for (at, &state) in states.iter().enumerate() {
                if STATES[state].1.len() == 2 && matters(at) {
                    relevant[at] = true;
                    let (clear, above) = (settled(Some((at, false))), settled(Some((at, true))));
                    expected.push(format!("S{specimen} {at} {clear:?} {above:?}"));
                }
            }
        }
        // Across all possible readings, the union of decisive visits is
        // exactly the set that can warrant a noise caution for this schedule.
        assert_eq!(
            answer.potentially_decisive(),
            relevant,
            "{event}, {horizon}"
        );
        let found = answer.open_visits().unwrap();
        let found: Vec<String> = found
            .iter()
            .map(|v| {
                let state = answer.state(v.specimen, v.checkpoint);
                assert_eq!(state, [false, true], "an open visit is known");
                let name = &answer.result.specimens[v.specimen].specimen;
                format!("{name} {} {:?} {:?}", v.checkpoint, v.if_clear, v.if_above)
            })
            .collect();
        assert!(expected.len() > 20, "{event}: {}", expected.len());
        log.check(&expected.join("; "), &found.join("; "), None);
    }
}

#[test]
fn the_order_of_the_documents_carries_no_meaning() {
    let documents = traces();
    let expected = panel(PANEL, &documents).unwrap();
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let permuted = order.map(|i| documents[i].clone());
        let log = Log::new(
            format!("order {order:?}"),
            &order.map(|i| [A_WET, A_DRY, B_WET][i]),
            0,
        );
        let answer = panel(PANEL, &permuted).unwrap();
        log.check(&counts(&expected), &counts(&answer), None);
        assert_eq!(expected, answer);
        // The record keeps the bytes in the order in which they came.
        let record = tack_panel::execute_documents(PANEL, &permuted);
        assert_eq!(record.exit_code, 0);
        let places = permuted.map(|text| {
            let specimen = text
                .lines()
                .find(|l| l.starts_with("trace_source="))
                .unwrap();
            let evidence = record.output.find("\"withdrawal_documents\":").unwrap();
            evidence + record.output[evidence..].find(specimen).unwrap()
        });
        assert!(places.is_sorted(), "{places:?}");
    }
    let mut lines: Vec<_> = PANEL.lines().filter(|l| !l.starts_with('#')).collect();
    let visits = lines.split_off(lines.len() - 4);
    let reordered: Vec<_> = visits.into_iter().rev().chain(lines).collect();
    assert_eq!(expected, panel(&reordered.join("\n"), &documents).unwrap());
}

#[test]
fn a_panel_refuses_what_its_plan_does_not_cover() {
    let documents = traces();
    let (undeclared, all) = (
        RefusalCode::DurabilityPathLawUndeclared,
        [PANEL, A_WET, A_DRY, B_WET],
    );
    for (case, schedule, says) in [
        (
            "the missing visit is not declared",
            swap(
                PANEL,
                "missing=B|dry|post-drying acquisition unavailable\n",
                "",
            ),
            "missing planned visit of specimen \"B\" at \"dry\"",
        ),
        (
            "a missing visit without a reason",
            swap(PANEL, "post-drying acquisition unavailable", ""),
            "missing inspection reason",
        ),
        (
            "the visit names another specimen",
            swap(PANEL, "visit=B|wet|left|B/wet", "visit=B|wet|left|A/wet"),
            "missing or reused withdrawal \"A/wet\", planned for specimen \"B\" at \"wet\"",
        ),
        (
            "a visit twice",
            format!("{PANEL}visit=A|wet|top|A/wet-2\n"),
            "duplicate specimen/checkpoint visit",
        ),
        (
            "a visit outside the roster",
            format!("{PANEL}missing=C|wet|not planned\n"),
            "off-roster",
        ),
        (
            "the same site twice",
            swap(PANEL, "visit=A|dry|right|", "visit=A|dry|left|"),
            "specimen \"A\" at \"dry\": recorded probe site or exposure protocol disagrees with the planned visit",
        ),
        (
            "a checkpoint twice",
            swap(
                PANEL,
                "checkpoint=20|dry",
                "checkpoint=20|dry\ncheckpoint=30|dry",
            ),
            "missing planned visit",
        ),
        (
            "two checkpoints at one time",
            swap(PANEL, "checkpoint=20|dry", "checkpoint=10|dry"),
            "strictly increasing",
        ),
        (
            "a specimen twice",
            swap(PANEL, "specimen=B\n", "specimen=B\nspecimen=B\n"),
            "missing planned visit",
        ),
        (
            "work called stress",
            with(PANEL, "endpoint", "endpoint=probe_tack_max_stress"),
            "probe_tack_max_stress requires Pa",
        ),
        (
            "work in Pa",
            with(PANEL, "unit", "unit=Pa"),
            "probe_tack_work requires J/m2",
        ),
        (
            "another endpoint",
            with(PANEL, "endpoint", "endpoint=finger_tack"),
            "probe_tack_work or probe_tack_max_stress",
        ),
        (
            "a horizon between inspections",
            with(PANEL, "horizon_s", "horizon_s=15"),
            "must be a scheduled inspection",
        ),
        (
            "persistent without its dwell",
            with(PANEL, "event", "event=persistent"),
            "missing dwell_s",
        ),
        (
            "a dwell that the event does not use",
            format!("{PANEL}dwell_s=10\n"),
            "unknown panel field dwell_s",
        ),
        (
            "no source of the threshold",
            with(PANEL, "threshold_source", ""),
            "missing threshold_source",
        ),
        (
            "no premise about the sites",
            with(PANEL, "site_sampling_premise", ""),
            "missing site_sampling_premise",
        ),
        (
            "called a measurement",
            with(PANEL, "origin", "origin=declared-measurement"),
            "origin differs",
        ),
    ] {
        expect_refusal(case, &all, panel(&schedule, &documents), undeclared, says);
    }

    let uncalibrated = A_WET.split("calibration_source=").next().unwrap();
    let pressure = swap(
        A_DRY,
        "contact_pressure_pa=10000",
        "contact_pressure_pa=10001",
    );
    let other = swap(B_WET, "specimen=B", "specimen=A");
    let extra = swap(B_WET, "trace_source=B/wet", "trace_source=C/wet");
    for (case, documents, says) in [
        (
            "a trace without calibration",
            vec![uncalibrated, A_DRY, B_WET],
            "must declare its calibration support",
        ),
        ("one trace too few", vec![A_WET, A_DRY], "missing or reused"),
        (
            "one trace too many",
            vec![A_WET, A_DRY, B_WET, &extra],
            "unassigned withdrawal file",
        ),
        (
            "one trace twice",
            vec![A_WET, A_DRY, B_WET, B_WET],
            "unique acquisition references",
        ),
        (
            "another contact pressure",
            vec![A_WET, &pressure, B_WET],
            "eleven PROT-TACK-01 method axes",
        ),
        (
            "a trace of another specimen",
            vec![A_WET, A_DRY, &other],
            "specimen, checkpoint or acquisition origin differs",
        ),
    ] {
        let mut all = vec![PANEL];
        all.extend(&documents);
        let owned: Vec<_> = documents.iter().map(|d| (*d).to_owned()).collect();
        expect_refusal(case, &all, panel(PANEL, &owned), undeclared, says);
    }
}

#[test]
fn a_measurement_needs_the_site_and_exposure_of_its_own_acquisition() {
    let measured = |text: &str| with(text, "origin", "origin=declared-measurement");
    let schedule = measured(PANEL);
    let honest: Vec<_> = traces().iter().map(|t| measured(t)).collect();
    let bare = |text: &str| with(&with(text, "probe_site", ""), "exposure_protocol", "");
    let answer = counts(&panel(&schedule, &honest).unwrap());
    let log = Log::new(
        "bound measurements",
        &[&schedule, &honest[0], &honest[1], &honest[2]],
        0,
    );
    log.check("1 of 2 to 2 of 2, 1 missing", &answer, None);
    // A synthetic control may leave both out: the plan then says where it belongs.
    let legacy: Vec<_> = traces().iter().map(|t| bare(t)).collect();
    let log = Log::new(
        "controls without a site",
        &[PANEL, &legacy[0], &legacy[1], &legacy[2]],
        0,
    );
    log.check(&answer, &counts(&panel(PANEL, &legacy).unwrap()), None);

    let replaced = |text: String| vec![honest[0].clone(), text, honest[2].clone()];
    let undeclared = RefusalCode::DurabilityPathLawUndeclared;
    for (case, documents, code, says) in [
        (
            "only the plan names the site",
            replaced(bare(&honest[1])),
            undeclared,
            "recorded with the acquisition",
        ),
        (
            "the acquisition used the first site again",
            replaced(with(&honest[1], "probe_site", "probe_site=left")),
            undeclared,
            "disagrees with the planned visit",
        ),
        (
            "another exposure",
            replaced(with(
                &honest[1],
                "exposure_protocol",
                "exposure_protocol=another humidity program",
            )),
            undeclared,
            "disagrees with the planned visit",
        ),
        (
            "a site without its exposure",
            replaced(with(&honest[1], "exposure_protocol", "")),
            RefusalCode::ExtractUndefined,
            "must be supplied together",
        ),
    ] {
        let all: Vec<_> = documents.iter().map(String::as_str).collect();
        expect_refusal(case, &all, panel(&schedule, &documents), code, says);
    }
    // The plan and the acquisition agree on a site that the specimen has already used.
    let reused = replaced(with(&honest[1], "probe_site", "probe_site=left"));
    let same = swap(&schedule, "visit=A|dry|right|", "visit=A|dry|left|");
    expect_refusal(
        "a used site in plan and acquisition",
        &[&same, &reused[0], &reused[1], &reused[2]],
        panel(&same, &reused),
        undeclared,
        "distinct fresh site",
    );
}

#[test]
fn the_threshold_itself_is_no_failure() {
    // Exact instrument: A wet reaches 30 J/m², B wet 20, A dry stays below.
    let exact = |text: &str| {
        let mut text = text.to_owned();
        for (name, bounds) in [
            ("baseline_offset_n", "0,0"),
            ("force_gain", "1,1"),
            ("separation_gain", "1,1"),
            ("area_support_m2", "0.0001,0.0001"),
        ] {
            text = with(&text, name, &format!("{name}={bounds}"));
        }
        text
    };
    let documents: Vec<_> = traces().iter().map(|t| exact(t)).collect();
    let schedule = with(PANEL, "horizon_s", "horizon_s=10");
    let work = panel(&schedule, &documents).unwrap().result.specimens[0].supports[0].unwrap();
    assert_eq!(work.lo(), work.hi());
    let at = with(&schedule, "threshold", &format!("threshold={}", work.lo()));
    let below = work.lo().checked_sub(q("1/1000000")).unwrap();
    let under = with(&schedule, "threshold", &format!("threshold={below}"));
    for (case, schedule, expected) in [
        ("at the limit", &at, "0 of 2 to 0 of 2, 1 missing"),
        (
            "just above the limit",
            &under,
            "1 of 2 to 1 of 2, 1 missing",
        ),
    ] {
        let log = Log::new(
            case,
            &[schedule, &documents[0], &documents[1], &documents[2]],
            0,
        );
        log.check(
            expected,
            &counts(&panel(schedule, &documents).unwrap()),
            None,
        );
    }
}

#[test]
fn the_commands_print_the_reader_s_answer_and_admit_nothing() {
    let done = probe_tack::execute_document(SINGLE);
    assert_eq!(done.exit_code, 0);
    let panel = tack_panel::execute_documents(PANEL, &traces());
    assert_eq!(panel.exit_code, 0);
    for (record, says) in [
        (
            &done.output,
            "\"probe_tack_max_stress_pa\":\"20000\",\"probe_tack_work_j_m2\":\"30\"",
        ),
        (
            &panel.output,
            "\"specimen_count\":2,\"certain_count\":1,\"possible_count\":2",
        ),
    ] {
        assert!(record.contains(says), "{record}");
        assert!(record.contains("\"origin\":\"synthetic-control\""));
        assert!(record.contains("\"admitted\":false,\"grants\":[]"));
        assert_eq!(record.lines().count(), 1);
    }
    let text = with(SINGLE, "substrate", "");
    let refused = probe_tack::execute_document(&text);
    assert_eq!(refused.exit_code, 1);
    let code = RefusalCode::MissingAxis.as_str();
    assert!(refused.output.starts_with(&format!(
        "{{\"refusal\":\"{code}\",\"reason\":\"missing substrate\""
    )));
    let refused = tack_panel::execute_documents(PANEL, &traces()[..2]);
    assert_eq!(refused.exit_code, 1);
    let code = RefusalCode::DurabilityPathLawUndeclared.as_str();
    assert!(
        refused
            .output
            .starts_with(&format!("{{\"refusal\":\"{code}\""))
    );
}
