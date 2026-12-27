//! fc-bd-001-1wdbh: a tack test as a machine records it, with noise and a probe that hangs free at the end.
//!
//! The curves are made here. What the answers say is compared with sums over the same samples that use no code of the
//! library.

mod common;
mod run;

use std::path::{Path, PathBuf};

use fchem_cli::json;
use fchem_elements::codec::document_hash;
use run::{Ran, assert_valid, fchem};

const SINGLE: &str = include_str!("../../fchem-durability/examples/inputs/withdrawal.tack");
const PANEL: &str =
    include_str!("../../fchem-durability/examples/inputs/tack-panel/panel.exposure");
const A_WET: &str = include_str!("../../fchem-durability/examples/inputs/tack-panel/a-wet.tack");
const A_DRY: &str = include_str!("../../fchem-durability/examples/inputs/tack-panel/a-dry.tack");
const B_WET: &str = include_str!("../../fchem-durability/examples/inputs/tack-panel/b-wet.tack");
const UNDEFINED: &str = "FCHEM-PROT-EXTRACT-UNDEFINED";
/// What a limitation about noise has in it: about the work of one trace, that of a panel, and the highest force.
const TAIL: &str = "added behind sample";
const TAILS: &str = "was added after the force";
const PEAK: &str = "Noise alone can reach that";
/// The highest force of a coating that sticks, in µN.
const STRONG: i64 = 3_000_000;

/// Force in µN at every 10 µm of separation.
type Curve = Vec<i64>;

/// Pressed on at first, then a pull that rises to `peak` and falls to `plateau` within 1 mm. It holds there for `holds`
/// samples, and then the probe hangs free for `free` samples.
fn pull(peak: i64, plateau: i64, holds: usize, free: usize) -> Curve {
    let pressed = (0..5).map(|i| -1_000_000 + i * 200_000);
    let rises = (0..20).map(|i| i * peak / 20);
    let falls = (0..=80).map(|i| peak - i * (peak - plateau) / 80);
    let holds = std::iter::repeat_n(plateau, holds);
    let hangs = std::iter::repeat_n(0, free);
    let pull = pressed.chain(rises).chain(falls);
    pull.chain(holds).chain(hangs).collect()
}

/// The same with noise of up to 20 mN, always the same for one `seed`.
fn noisy(curve: &[i64], mut seed: u64) -> Curve {
    let mut noise = || {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        i64::try_from((seed >> 33) % 40_001).unwrap() - 20_000
    };
    curve.iter().map(|force| force + noise()).collect()
}

/// The first seed for which the last sample is above zero or not, as asked.
fn ends(above: bool, curve: &[i64]) -> Curve {
    let mut curves = (1..100).map(|seed| noisy(curve, seed));
    curves
        .find(|curve| (curve[curve.len() - 1] > 0) == above && curve[0] < 0)
        .unwrap()
}

fn lines(curve: &[i64]) -> String {
    let line = |(i, force): (usize, &i64)| {
        let sign = if *force < 0 { "-" } else { "" };
        let force = force.unsigned_abs();
        format!(
            "sample=0.{:05},{sign}{}.{:06}\n",
            i,
            force / 1_000_000,
            force % 1_000_000
        )
    };
    curve.iter().enumerate().map(line).collect()
}

/// `text` with the samples of `curve` in place of its own.
fn trace(text: &str, curve: &[i64]) -> String {
    let head = text.lines().filter(|line| !line.starts_with("sample="));
    head.map(|line| format!("{line}\n")).collect::<String>() + &lines(curve)
}

/// Bounds for the zero of the force in mN, and no other error.
fn bounds(mn: i64) -> String {
    format!(
        "calibration_source=made up\nbaseline_offset_n=-0.{mn:03},0.{mn:03}\nforce_gain=1,1\nseparation_gain=1,1\narea_support_m2=1/10000,1/10000\n"
    )
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("tack-noise-{name}"));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn save(dir: &Path, name: &str, text: &str) -> String {
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap();
    path.to_str().unwrap().to_owned()
}

fn log(ran: &Ran, case: &str, text: &str) {
    common::Line {
        bead: "fc-bd-001-1wdbh",
        stage: "tack",
        detail: format!("\"case\":{},\"exit\":{}", json::string(case), ran.exit),
        inputs: format!(
            "{{\"documents\":\"b3:{}\",\"seed\":0}}",
            document_hash(text).to_hex()
        ),
        outcome: "PASS",
        refusal: ran.text("refusal.code"),
        git_rev: ran.text("git_rev"),
        elapsed_ms: ran.elapsed_ms,
    }
    .print();
}

/// `fchem tack trace` for this document.
fn ask(case: &str, text: &str) -> Ran {
    let name = format!("{}.tack", case.replace(' ', "-"));
    let file = save(&scratch("trace"), &name, text);
    let ran = fchem(&["tack", "trace", &file]);
    log(&ran, case, text);
    ran
}

/// The same for this curve on 1 cm².
fn measured(case: &str, curve: &[i64]) -> Ran {
    ask(case, &trace(SINGLE, curve))
}

fn answered(ran: Ran) -> Ran {
    assert_eq!(ran.exit, 0, "{}", ran.line);
    ran
}

fn refused(ran: &Ran, says: &str, advises: &str) {
    assert_eq!((ran.exit, ran.code()), (2, UNDEFINED), "{}", ran.line);
    for (path, text) in [("refusal.what", says), ("refusal.fix", advises)] {
        let whole = ran.text(path).unwrap();
        assert!(whole.contains(text), "{text}: {whole}");
    }
}

/// The numbers of the first and the last sample behind the peak that are not above `line`, counted from 1.
fn back(curve: &[i64], line: i64) -> (usize, usize) {
    let mut peak = 0;
    for (i, force) in curve.iter().enumerate() {
        if *force > curve[peak] {
            peak = i;
        }
    }
    let low = (peak..curve.len()).filter(|i| curve[*i] <= line);
    let low: Vec<usize> = low.map(|i| i + 1).collect();
    (low[0], low[low.len() - 1])
}

/// The work in J/m² for 1 cm². Straight lines between the samples, and only what lies above `line`.
fn work(curve: &[i64], line: i64) -> f64 {
    let piece = |pair: &[i64]| {
        let (a, b) = ((pair[0] - line) as f64, (pair[1] - line) as f64);
        match (a > 0.0, b > 0.0) {
            (true, true) => (a + b) / 2.0,
            (true, false) => a * a / (a - b) / 2.0,
            (false, true) => b * b / (b - a) / 2.0,
            (false, false) => 0.0,
        }
    };
    // 1 µN over 10 µm on 1e-4 m² is 1e-7 J/m².
    curve.windows(2).map(piece).sum::<f64>() * 1e-7
}

/// The highest value that the work reaches with the force below zero subtracted, and the first sample from there on that is
/// not above zero, counted from 1.
fn pulled(curve: &[i64]) -> (f64, usize) {
    let (mut sum, mut most, mut end) = (0, 0, 0);
    for (i, pair) in curve.windows(2).enumerate() {
        sum += pair[0] + pair[1];
        if sum > most {
            (most, end) = (sum, i + 1);
        }
    }
    let end = (end..curve.len()).find(|i| curve[*i] <= 0).unwrap();
    (most as f64 / 2.0 * 1e-7, end + 1)
}

fn percent(part: f64, whole: f64) -> String {
    format!("{:.1} %", 100.0 * (part / whole).max(0.0))
}

/// The one limitation with these words, if there is one.
fn limitation(ran: &Ran, words: &str) -> Option<String> {
    let all = ran.payload().get("limitations");
    let all = all.and_then(|all| all.as_array()).unwrap();
    let said = all.iter().filter_map(|one| one.as_str());
    let mut said = said.filter(|one| one.contains(words));
    let one = said.next().map(str::to_owned);
    assert!(said.next().is_none(), "{}", ran.line);
    one
}

#[test]
fn a_noisy_end_names_the_samples_at_which_the_curve_can_be_cut() {
    let mut said = Vec::new();
    for free in [3, 60, 900] {
        let curve = ends(true, &pull(STRONG, 0, 0, free));
        let (first, last) = back(&curve, 0);
        let ran = measured(&format!("noisy end {free}"), &curve);
        let when = if first == last {
            format!("at sample {first}")
        } else {
            format!("at sample {first} for the first time and at sample {last} for the last time")
        };
        let whole = format!(
            "omits a return to baseline: the last of {} samples is above the baseline. The force had come back to it {when}",
            curve.len()
        );
        let advice = format!(
            "If the probe hung free at the end, take out the samples behind sample {last}."
        );
        refused(&ran, &whole, &advice);
        said.push(ran.line);
        // Both cuts are answered, with the work of what is left.
        for at in [first, last] {
            let ran = answered(measured(&format!("cut at {at} of {free}"), &curve[..at]));
            let (payload, expected) = (ran.payload(), work(&curve[..at], 0));
            let got = payload.at("work.value").or(payload.at("work.lo")).unwrap();
            let got: f64 = got.to_json().parse().unwrap();
            assert!((got - expected).abs() < 2e-6, "{got} {expected}");
            said.push(ran.line);
        }
    }
    assert_valid(&said);
}

#[test]
fn each_unfinished_curve_gets_an_advice_of_its_own() {
    let mut said = Vec::new();
    let curve = ends(false, &pull(STRONG, 0, 0, 40));
    // It stops while the film pulls.
    let ran = measured("stops early", &curve[..60]);
    let none = "No sample behind the peak is at or below it";
    refused(&ran, none, "Record until the probe hangs free");
    said.push(ran.line);
    // It begins inside the pull. Its free end is right, so it does not lie too high.
    let ran = measured("begins late", &curve[12..]);
    let late = "omits a tensile onset: the first sample is above the baseline, and no sample ahead";
    refused(&ran, late, "still pressed on, with a force below zero.");
    assert!(!ran.line.contains("lies too high"), "{}", ran.line);
    said.push(ran.line);
    // Noise lifts the first sample.
    let mut up = curve.clone();
    up[0] = 5_000;
    let ran = measured("first sample up", &up);
    let says = "the first sample is above the baseline, and sample 2 ahead of the peak is not";
    refused(
        &ran,
        says,
        "before sample 2, take out the samples ahead of it",
    );
    said.push(ran.line);
    said.push(answered(measured("first sample cut", &up[1..])).line);
    // The whole curve lies too high. Subtracting that gives a curve that is answered.
    for (case, by, says) in [("end", 50_000, none), ("start", 1_100_000, late)] {
        let high: Curve = curve.iter().map(|force| force + by).collect();
        let ran = measured(&format!("too high at the {case}"), &high);
        let advice = "subtract the force of the free probe from every sample";
        refused(&ran, says, advice);
        said.push(ran.line);
        let level: Curve = high.iter().map(|force| force - by).collect();
        said.push(answered(measured("level again", &level)).line);
    }
    assert_valid(&said);
}

#[test]
fn with_bounds_the_samples_fit_the_lowest_baseline() {
    let curve = ends(false, &pull(STRONG, 0, 0, 900));
    let ask = |case: &str, mn: i64, curve: &[i64]| ask(case, &(trace(SINGLE, curve) + &bounds(mn)));
    let lowest = "the lowest baseline that `baseline_offset_n` allows";
    // The noise of 20 mN never reaches -30 mN.
    let ran = ask("wide bounds", 30, &curve);
    let says = format!("above {lowest}. No sample behind the peak");
    refused(&ran, &says, "narrow `baseline_offset_n`");
    let mut said = vec![ran.line];
    // With closer bounds it does, but not at the last sample. Whether that one is above zero makes no difference.
    let mut last = curve.clone();
    for end in [-5_000, 5_000] {
        *last.last_mut().unwrap() = end;
        let (first, end) = back(&last, -10_000);
        assert!(first > back(&last, 0).0 && first < end);
        let ran = ask("close bounds", 10, &last);
        let says =
            format!("at sample {first} for the first time and at sample {end} for the last time");
        let advice = format!("take out the samples behind sample {end}.");
        refused(&ran, &says, &advice);
        said.push(ran.line);
        for at in [first, end] {
            said.push(answered(ask("close bounds cut", 10, &last[..at])).line);
        }
    }
    // A start at zero is too high for them.
    let mut zero = pull(STRONG, 0, 0, 0)[5..].to_vec();
    *zero.last_mut().unwrap() = -20_000;
    let ran = ask("bounds at the start", 10, &zero);
    let says = format!("the first sample is above {lowest}, and no sample ahead");
    refused(&ran, &says, "Or measure the force of the free probe");
    said.push(ran.line);
    // If the whole curve lies too high, narrower bounds never help.
    let high: Curve = curve.iter().map(|force| force + 50_000).collect();
    let ran = ask("too high with bounds", 10, &high);
    let says = format!("above {lowest}. No sample behind the peak");
    refused(
        &ran,
        &says,
        "subtract the force of the free probe from every sample",
    );
    said.push(ran.line);
    assert_valid(&said);
}

#[test]
fn the_answer_says_how_much_of_the_work_a_free_probe_added() {
    let mut said = Vec::new();
    for free in [60, 900] {
        let curve = ends(false, &pull(STRONG, 0, 0, free));
        let ran = answered(measured(&format!("free {free}"), &curve));
        let (at, whole) = (back(&curve, 0).0, work(&curve, 0));
        let tail = &curve[at - 1..];
        let expected = format!(
            "{} of the work was added behind sample {at}, the first one behind the peak with the force back at zero. If the probe hung free from there on, that is noise: take out the samples behind it.",
            percent(work(tail, 0), whole)
        );
        let sentence = limitation(&ran, TAIL).unwrap();
        assert!(sentence.starts_with(&expected), "{expected}: {sentence}");
        // The noise cancels, so a cut there loses nearly nothing.
        let lost = pulled(tail).0;
        let left = format!(": {} of the work are left then", percent(lost, whole));
        assert!(sentence.contains(&left), "{left}: {sentence}");
        assert!(lost / whole < 0.005, "{lost} {whole}");
        assert_eq!(limitation(&ran, PEAK), None);
        said.push(ran.line);
    }
    // Nothing is said if nothing was added: no noise, or a curve that was cut where the sentence says.
    let clean = pull(STRONG, 0, 0, 60);
    let curve = ends(false, &clean);
    let sticks = &curve[..back(&curve, 0).0];
    for (case, curve) in [("clean", &clean[..]), ("cut", sticks)] {
        let ran = answered(measured(case, curve));
        assert_eq!(limitation(&ran, TAIL), None, "{case}");
        assert_eq!(limitation(&ran, PEAK), None, "{case}");
        said.push(ran.line);
    }
    assert_valid(&said);
}

#[test]
fn a_film_that_still_pulls_is_told_from_noise() {
    let mut said = Vec::new();
    // For 5 mm the film pulls with 15 mN, less than the noise. So the force is back at zero long before the end. In the
    // second case the zero of the force sinks by 30 mN over the whole trace.
    let base = pull(STRONG, 15_000, 500, 900);
    let count = i64::try_from(base.len()).unwrap();
    for sinks in [0, 30_000] {
        let zero = (0..count).map(|i| sinks * i / count);
        let drifted: Curve = base.iter().zip(zero).map(|(f, zero)| f - zero).collect();
        let curve = ends(false, &drifted);
        let (at, whole) = (back(&curve, 0).0, work(&curve, 0));
        assert!(at < 200, "{at}");
        let ran = answered(measured(&format!("plateau {sinks}"), &curve));
        let sentence = limitation(&ran, TAIL).unwrap();
        let (left, ends) = pulled(&curve[at - 1..]);
        let ends = at - 1 + ends;
        for expected in [
            format!(": {} of the work are left then", percent(left, whole)),
            format!("If the film still pulled, take out only those behind sample {ends}."),
        ] {
            assert!(sentence.contains(&expected), "{expected}: {sentence}");
        }
        // About that much is what a cut at the first sample would lose. It is known, because the curve without noise is.
        // A zero that sinks by twice the pull hides about half of it, but not all.
        let lost = work(&base[at - 1..], 0);
        assert!(lost / whole > 0.03, "{lost} {whole}");
        let seen = left / lost;
        let fits = if sinks == 0 { 0.9..1.1 } else { 0.4..0.7 };
        assert!(fits.contains(&seen), "{sinks}: {seen}");
        said.push(ran.line);
        // Cut at the second one, the trace is answered and need not be cut again.
        let ran = answered(measured(&format!("plateau cut {sinks}"), &curve[..ends]));
        let sentence = limitation(&ran, TAIL).unwrap();
        let expected = "If the film still pulled, leave the trace as it is.";
        assert!(sentence.contains(expected), "{sentence}");
        said.push(ran.line);
    }
    assert_valid(&said);
}

#[test]
fn a_second_pull_behind_a_dip_is_no_noise() {
    // The film lets go at one place, and the force falls just below zero. Then the rest pulls with half the force.
    let one = pull(STRONG, -30_000, 0, 0);
    let two = pull(STRONG / 2, 0, 0, 100).split_off(5);
    let base: Curve = one.into_iter().chain(two).collect();
    let mut said = Vec::new();
    for (case, curve) in [("no noise", base.clone()), ("noise", ends(false, &base))] {
        let ran = answered(measured(&format!("second pull, {case}"), &curve));
        assert_eq!(limitation(&ran, PEAK), None, "{case}");
        let (at, whole) = (back(&curve, 0).0, work(&curve, 0));
        assert!(at <= 107, "{at}");
        let sentence = limitation(&ran, TAIL).unwrap();
        let left = pulled(&curve[at - 1..]).0;
        assert!(left / whole > 0.3, "{left} {whole}");
        let expected = format!(": {} of the work are left then", percent(left, whole));
        assert!(sentence.contains(&expected), "{expected}: {sentence}");
        said.push(ran.line);
    }
    assert_valid(&said);
}

#[test]
fn a_peak_that_noise_can_reach_is_called_so() {
    let mut said = Vec::new();
    // The last one is cut at the release, as the guide says.
    for (peak, free, weak) in [(30_000, 900, true), (60_000, 900, false), (20_000, 0, true)] {
        let curve = ends(false, &pull(peak, 0, 0, free));
        let ran = answered(measured(&format!("peak {peak}"), &curve));
        let sentence = limitation(&ran, PEAK);
        assert_eq!(sentence.is_some(), weak, "{}", ran.line);
        if let Some(sentence) = sentence {
            let times = sentence.strip_prefix("The highest force is only ").unwrap();
            let times = times.split_once(" times the scatter").unwrap().0;
            let times: f64 = times.parse().unwrap();
            // The noise is the same from -20 to 20 mN, so its standard deviation is 20 mN over the root of 3.
            let expected = *curve.iter().max().unwrap() as f64 / (20_000.0 / 3_f64.sqrt());
            assert!((times / expected - 1.0).abs() < 0.2, "{times} {expected}");
        }
        said.push(ran.line);
    }
    assert_valid(&said);
}

#[test]
fn with_bounds_the_share_at_the_upper_end_is_given_too() {
    let curve = ends(false, &pull(STRONG, 0, 0, 900));
    let end = back(&curve, -10_000).1;
    let curve = &curve[..end];
    let ran = answered(ask("upper end", &(trace(SINGLE, curve) + &bounds(10))));
    let at = back(curve, -10_000).0;
    assert!(at > back(curve, 0).0);
    let tail = &curve[at - 1..];
    let share = |line: i64| percent(work(tail, line), work(curve, line));
    let expected = format!(
        "{} of the work was added behind sample {at} ({} at the upper end of `with_calibration`), the first one behind the peak with the force back at the lowest baseline of the calibration.",
        share(0),
        share(-10_000)
    );
    let sentence = limitation(&ran, TAIL).unwrap();
    assert!(sentence.starts_with(&expected), "{expected}: {sentence}");
    // The sample is one at which the trace can be cut.
    let cut = trace(SINGLE, &curve[..at]) + &bounds(10);
    let cut = answered(ask("upper end cut", &cut));
    assert_eq!(limitation(&cut, TAIL), None);
    let mut said = vec![ran.line, cut.line];
    // Without any tension the work is zero, and the calibration still allows some.
    let low = [-2_000_000, -200_000, -800_000, -300_000, -900_000];
    let ran = answered(ask("no tension", &(trace(SINGLE, &low) + &bounds(500))));
    let share = work(&low[2..], -500_000) / work(&low, -500_000);
    let expected = format!(
        "0.0 % of the work was added behind sample 3 ({:.1} % at the upper end",
        100.0 * share
    );
    let sentence = limitation(&ran, TAIL).unwrap();
    assert!(sentence.starts_with(&expected), "{expected}: {sentence}");
    said.push(ran.line);
    assert_valid(&said);
}

#[test]
fn a_thin_film_with_a_noisy_end_is_told_about_the_noise() {
    // The free probe reaches a tenth of the peak, 15 mm behind the film of 10 µm.
    let curve = ends(false, &pull(150_000, 0, 0, 1_500));
    let thin = |curve: &[i64]| {
        let head = SINGLE.lines().map(|line| {
            if line.starts_with("film_thickness_m=") {
                "film_thickness_m=0.00001\n".to_owned()
            } else {
                format!("{line}\n")
            }
        });
        trace(&head.collect::<String>(), curve)
    };
    let mut said = Vec::new();
    for (line, more) in [(0, String::new()), (-10_000, bounds(10))] {
        let curve = &curve[..back(&curve, line).1];
        let ran = ask("thin", &(thin(curve) + &more));
        let at = back(curve, line).0;
        let advice = format!("If the probe hung free from sample {at} on, that is noise");
        refused(&ran, "m thick and still pulls at", &advice);
        let cut = answered(ask("thin cut", &(thin(&curve[..at]) + &more)));
        said.extend([ran.line, cut.line]);
    }
    assert_valid(&said);
}

#[test]
fn a_panel_names_the_traces_with_a_noisy_free_probe() {
    let dir = scratch("panel");
    let ask = |case: &str, plan: &str, b: &str| {
        let files = [
            ("panel.exposure", plan),
            ("a-wet.tack", A_WET),
            ("a-dry.tack", A_DRY),
            ("b-wet.tack", b),
        ];
        let paths = files.map(|(name, text)| save(&dir, &format!("{case}-{name}"), text));
        let words: Vec<&str> = ["tack", "panel"]
            .into_iter()
            .chain(paths.iter().map(String::as_str))
            .collect();
        let ran = fchem(&words);
        log(&ran, case, &files.map(|(_, text)| text).join("\n--\n"));
        (ran, paths)
    };
    // The visit of B when wet, with a long free tail. The other two traces have none.
    let curve = ends(false, &pull(STRONG, 0, 0, 900));
    let b = trace(B_WET, &curve);
    let stress = PANEL
        .replace("endpoint=probe_tack_work", "endpoint=probe_tack_max_stress")
        .replace("unit=J/m2", "unit=Pa");
    let (ran, paths) = ask("work", PANEL, &b);
    let ran = answered(ran);
    let sentence = limitation(&ran, TAILS).unwrap();
    assert_eq!(limitation(&ran, PEAK), None);
    // The bounds of this document are those of the gains, so both ends have the same share.
    let at = back(&curve, 0).0;
    let expected = format!(
        "back at the baseline: {} in {} behind sample {at}. If",
        percent(work(&curve[at - 1..], 0), work(&curve, 0)),
        paths[3]
    );
    assert!(sentence.contains(&expected), "{expected}: {sentence}");
    let mut said = vec![ran.line];
    // The peak is the same with and without the tail, so a limit for the stress gets no such sentence.
    let ran = answered(ask("stress", &stress, &b).0);
    assert_eq!(limitation(&ran, TAILS), None);
    assert_eq!(limitation(&ran, PEAK), None);
    said.push(ran.line);
    // A peak that noise can reach counts for both.
    let weak = trace(B_WET, &ends(false, &pull(30_000, 0, 0, 900)));
    for (case, plan) in [("weak-work", PANEL), ("weak-stress", &stress)] {
        let (ran, paths) = ask(case, plan, &weak);
        let ran = answered(ran);
        let sentence = limitation(&ran, PEAK).unwrap();
        let expected = format!(" times in {}. Noise alone can reach that", paths[3]);
        assert!(sentence.contains(&expected), "{expected}: {sentence}");
        said.push(ran.line);
    }
    // A trace that cannot be reduced is refused with its name, with its own bounds too.
    let up = trace(B_WET, &ends(true, &pull(STRONG, 0, 0, 60)));
    let wide = b
        .lines()
        .map(|line| {
            if line.starts_with("baseline_offset_n=") {
                "baseline_offset_n=-0.03,0.03\n".to_owned()
            } else {
                format!("{line}\n")
            }
        })
        .collect::<String>();
    for (case, b, advice) in [
        ("up", &up, "take out the samples behind"),
        ("wide", &wide, "narrow `baseline_offset_n`"),
    ] {
        let (ran, paths) = ask(case, PANEL, b);
        let says = format!("{}: withdrawal omits a return to baseline", paths[3]);
        refused(&ran, &says, advice);
        said.push(ran.line);
    }
    assert_valid(&said);
}

#[test]
fn panel_noise_limitations_are_order_invariant_and_consistent_with_thresholds() {
    let mut said = Vec::new();
    let dir = scratch("order-and-thresholds");
    let replace_samples = |base: &str, sample_rows: &str| {
        let head: String = base
            .lines()
            .filter(|line| !line.starts_with("sample="))
            .map(|line| format!("{line}\n"))
            .collect();
        head + sample_rows
    };

    // 1. Two noisy traces in a panel must produce the same payload in schedule order regardless of CLI trace order,
    // both for ordinary `tack panel` (free tail + weak peak) and with `--shared-force-gain`.
    let noisy_curve = ends(false, &pull(30_000, 0, 0, 900));
    let two_lobe = "sample=0,0\nsample=0.001,3\nsample=0.002,0\nsample=0.003,1\nsample=0.004,0\n";
    let stress_plan = PANEL
        .replace("endpoint=probe_tack_work", "endpoint=probe_tack_max_stress")
        .replace("threshold=20\n", "threshold=20000\n")
        .replace("unit=J/m2", "unit=Pa");
    let p_work = save(&dir, "order-work.exposure", PANEL);
    let p_stress = save(&dir, "order-stress.exposure", &stress_plan);
    let a_dry = save(&dir, "order-a-dry.tack", A_DRY);
    let a_noisy = save(&dir, "order-a-wet.tack", &trace(A_WET, &noisy_curve));
    let b_noisy = save(&dir, "order-b-wet.tack", &trace(B_WET, &noisy_curve));
    let ab = answered(fchem(&["tack", "panel", &p_work, &a_noisy, &a_dry, &b_noisy]));
    let ba = answered(fchem(&["tack", "panel", &p_work, &b_noisy, &a_dry, &a_noisy]));
    assert_eq!(ab.payload(), ba.payload());
    assert_eq!(
        ab.text("passport.provenance"),
        ba.text("passport.provenance")
    );
    for needle in [TAILS, PEAK] {
        let line = limitation(&ab, needle).unwrap();
        let a_pos = line.find(&a_noisy).unwrap();
        let b_pos = line.find(&b_noisy).unwrap();
        assert!(a_pos < b_pos, "{line}");
    }
    let ab_stress = answered(fchem(&[
        "tack",
        "panel",
        &p_stress,
        &a_noisy,
        &a_dry,
        &b_noisy,
        "--shared-force-gain",
    ]));
    let ba_stress = answered(fchem(&[
        "tack",
        "panel",
        &p_stress,
        &b_noisy,
        &a_dry,
        &a_noisy,
        "--shared-force-gain",
    ]));
    assert_eq!(ab_stress.payload(), ba_stress.payload());
    assert_eq!(
        ab_stress.text("passport.provenance"),
        ba_stress.text("passport.provenance")
    );
    let a_lobe = save(&dir, "lobe-a-wet.tack", &replace_samples(A_WET, two_lobe));
    let b_lobe = save(&dir, "lobe-b-wet.tack", &replace_samples(B_WET, two_lobe));
    let ab_joint = answered(fchem(&[
        "tack",
        "panel",
        &p_work,
        &a_lobe,
        &a_dry,
        &b_lobe,
        "--shared-force-gain",
    ]));
    let ba_joint = answered(fchem(&[
        "tack",
        "panel",
        &p_work,
        &b_lobe,
        &a_dry,
        &a_lobe,
        "--shared-force-gain",
    ]));
    assert_eq!(ab_joint.payload(), ba_joint.payload());
    let joint_tails = limitation(&ab_joint, TAILS).unwrap();
    assert!(joint_tails.find(&a_lobe).unwrap() < joint_tails.find(&b_lobe).unwrap());
    // A terminal headline does not narrow the joint question. Its "ever"
    // and "both" counts still depend on the earlier inspection.
    for (name, plan, a, b, note) in [
        ("work", PANEL, &a_lobe, &b_lobe, TAILS),
        ("stress", stress_plan.as_str(), &a_noisy, &b_noisy, PEAK),
    ] {
        let terminal = save(
            &dir,
            &format!("joint-{name}-terminal.exposure"),
            &plan.replace("event=first", "event=terminal"),
        );
        let ran = answered(fchem(&[
            "tack",
            "panel",
            &terminal,
            a,
            &a_dry,
            b,
            "--shared-force-gain",
        ]));
        assert_eq!(ran.text("payload.event"), Some("terminal"));
        let warning = limitation(&ran, note).unwrap();
        assert!(
            warning.contains(a.as_str()) && warning.contains(b.as_str()),
            "{warning}"
        );
        said.push(ran.line);
    }
    said.extend([
        ab.line,
        ba.line,
        ab_stress.line,
        ba_stress.line,
        ab_joint.line,
        ba_joint.line,
    ]);

    // 2. Nominal tail >= 0.1 % but calibrated upper-end tail < 0.05 % ("0.0 %"):
    // `tack trace` reports both, while `tack panel` must not emit a contradictory "0.0 %" warning.
    let tiny_cal_tail = "sample=0,-1\nsample=0.001,-0.5\nsample=0.040,-0.5\nsample=0.041,0\nsample=0.04101,0.01\nsample=0.04102,0\nsample=0.042,-1\nsample=0.042001,0\nsample=0.042002,0.005\nsample=0.042003,0\nsample=0.042004,-1\n";
    let wide_cal_tail = "sample=0,-1\nsample=0.001,-0.5\nsample=0.040,-0.5\nsample=0.041,0\nsample=0.04101,0.01\nsample=0.04102,0\nsample=0.042,-1\nsample=0.043,0\nsample=0.044,0.005\nsample=0.045,0\nsample=0.046,-1\n";
    let offset_a_wet = |rows: &str| {
        replace_samples(A_WET, rows)
            .replace("baseline_offset_n=0,0", "baseline_offset_n=-1,0")
            .replace("force_gain=1,2", "force_gain=1,1")
    };
    let a_tiny = save(&dir, "tiny-cal-a-wet.tack", &offset_a_wet(tiny_cal_tail));
    let a_wide = save(&dir, "wide-cal-a-wet.tack", &offset_a_wet(wide_cal_tail));
    let b_clean = save(&dir, "clean-b-wet.tack", B_WET);
    let trace_tiny = answered(fchem(&["tack", "trace", &a_tiny]));
    let trace_note = limitation(&trace_tiny, TAIL).unwrap();
    assert!(
        trace_note.starts_with("4.8 % of the work was added behind sample 7 (0.0 % at the upper end"),
        "{trace_note}"
    );
    let panel_tiny = answered(fchem(&["tack", "panel", &p_work, &a_tiny, &a_dry, &b_clean]));
    assert_eq!(limitation(&panel_tiny, TAILS), None, "{}", panel_tiny.line);
    // Honest control: when calibrated upper-end tail reaches 12.5 %, `tack panel` reports it.
    let panel_wide = answered(fchem(&["tack", "panel", &p_work, &a_wide, &a_dry, &b_clean]));
    let wide_note = limitation(&panel_wide, TAILS).unwrap();
    assert!(
        wide_note.contains(&format!("12.5 % in {a_wide} behind sample 7")),
        "{wide_note}"
    );
    said.extend([trace_tiny.line, panel_tiny.line, panel_wide.line]);

    // 3. Peak-to-scatter ratio in [4.95, 5.0) must not print "5.0 times" under "less than 5 times".
    let mut near_five = vec![-10_000, 120_000];
    for i in 0..17 {
        near_five.push(if i % 2 == 0 { 10_000 } else { -10_000 });
    }
    near_five.push(-10_000);
    let b_near_five = save(&dir, "near-five-b-wet.tack", &trace(B_WET, &near_five));
    let a_clean = save(&dir, "clean-a-wet.tack", A_WET);
    let trace_near = answered(fchem(&["tack", "trace", &b_near_five]));
    let trace_peak = limitation(&trace_near, PEAK).unwrap();
    assert!(
        trace_peak.contains("only 4.9 times the scatter") && !trace_peak.contains("5.0 times"),
        "{trace_peak}"
    );
    let panel_near = answered(fchem(&[
        "tack",
        "panel",
        &p_work,
        &a_clean,
        &a_dry,
        &b_near_five,
    ]));
    let panel_peak = limitation(&panel_near, PEAK).unwrap();
    assert!(
        panel_peak.contains(&format!("4.9 times in {b_near_five}"))
            && !panel_peak.contains("5.0 times"),
        "{panel_peak}"
    );
    // Honest control: peak at 0.122 N has ratio > 5.0 and emits no weak-peak warning.
    let mut over_five = near_five;
    over_five[1] = 122_000;
    let b_over_five = save(&dir, "over-five-b-wet.tack", &trace(B_WET, &over_five));
    let trace_over = answered(fchem(&["tack", "trace", &b_over_five]));
    assert_eq!(limitation(&trace_over, PEAK), None);
    let panel_over = answered(fchem(&[
        "tack",
        "panel",
        &p_work,
        &a_clean,
        &a_dry,
        &b_over_five,
    ]));
    assert_eq!(limitation(&panel_over, PEAK), None);
    said.extend([
        trace_near.line,
        panel_near.line,
        trace_over.line,
        panel_over.line,
    ]);

    // 4. Calibrated loaded-pull refusal on a thin film keeps the free-tail cut advice.
    let thin_head = SINGLE.replace("film_thickness_m=1/10000", "film_thickness_m=0.00001");
    let cal_pull_over = replace_samples(
        &thin_head,
        "sample=0,-0.05\nsample=0.001,0.3\nsample=0.002,-0.02\nsample=0.014,0.015\nsample=0.015,-0.02\n",
    ) + &bounds(20);
    let cal_pull_cut = replace_samples(
        &thin_head,
        "sample=0,-0.05\nsample=0.001,0.3\nsample=0.002,-0.02\n",
    ) + &bounds(20);
    let cal_over_file = save(&dir, "cal-pull-over.tack", &cal_pull_over);
    let cal_cut_file = save(&dir, "cal-pull-cut.tack", &cal_pull_cut);
    let ran_over = fchem(&["tack", "trace", &cal_over_file]);
    refused(
        &ran_over,
        "with calibration, still pulls at 0.014 m",
        "If the probe hung free from sample 3 on, that is noise: take out the samples behind it.",
    );
    let ran_cut = answered(fchem(&["tack", "trace", &cal_cut_file]));
    said.extend([ran_over.line, ran_cut.line]);

    assert_valid(&said);
}

#[test]
fn terminal_noise_belongs_only_to_the_inspection_at_the_horizon() {
    let dir = scratch("terminal-noise");
    let first = save(&dir, "first.exposure", PANEL);
    let terminal = save(
        &dir,
        "terminal.exposure",
        &PANEL.replace("event=first", "event=terminal"),
    );
    let curve = ends(false, &pull(30_000, 0, 0, 900));
    let wet = save(&dir, "a-wet.tack", A_WET);
    let dry = save(&dir, "a-dry.tack", A_DRY);
    let b = save(&dir, "b-wet-noisy.tack", &trace(B_WET, &curve));
    let noisy_dry = save(&dir, "a-dry-noisy.tack", &trace(A_DRY, &curve));
    let ask =
        |event: &str, a_dry: &str| answered(fchem(&["tack", "panel", event, &wet, a_dry, &b]));
    let early = ask(&first, &dry);
    let late = ask(&terminal, &dry);
    let both = ask(&terminal, &noisy_dry);
    for note in [PEAK, TAILS] {
        assert!(limitation(&early, note).unwrap().contains(&b));
        assert_eq!(limitation(&late, note), None, "{}", late.line);
        let warning = limitation(&both, note).unwrap();
        assert!(warning.contains(&noisy_dry), "{warning}");
        assert!(!warning.contains(&b), "{warning}");
    }
    assert_eq!(late.text("payload.event"), Some("terminal"));
    assert!(
        late.line
            .contains(r#""specimen":"B","checkpoint":"wet","time_s":"10","counts":true"#)
    );

    let bad = save(
        &dir,
        "b-wet-up.tack",
        &trace(B_WET, &ends(true, &pull(STRONG, 0, 0, 60))),
    );
    let rejected = fchem(&["tack", "panel", &terminal, &wet, &dry, &bad]);
    refused(
        &rejected,
        &format!("{bad}: withdrawal omits a return to baseline"),
        "take out the samples behind",
    );
    assert_valid(&[early.line, late.line, both.line, rejected.line]);
}

#[test]
fn post_horizon_noisy_visit_does_not_warn_on_earlier_panel_answers() {
    let mut said = Vec::new();
    let dir = scratch("post-horizon");
    let stress = |plan: &str| {
        plan.replace("endpoint=probe_tack_work", "endpoint=probe_tack_max_stress")
            .replace("threshold=20\n", "threshold=20000\n")
            .replace("unit=J/m2", "unit=Pa")
    };
    let short_work_text = PANEL.replace("horizon_s=20", "horizon_s=10");
    let short_work = save(&dir, "short-work.exposure", &short_work_text);
    let short_stress = save(&dir, "short-stress.exposure", &stress(&short_work_text));
    let full_work = save(&dir, "full-work.exposure", PANEL);
    let full_stress = save(&dir, "full-stress.exposure", &stress(PANEL));
    let a_wet = save(&dir, "a-wet.tack", A_WET);
    let b_wet = save(&dir, "b-wet.tack", B_WET);
    let curve = ends(false, &pull(30_000, 0, 0, 900));
    let noisy_dry = save(&dir, "a-dry-noisy.tack", &trace(A_DRY, &curve));

    // At horizon_s=10, A|dry (20 s) has counts=false; noise on that uncounted visit alone must not
    // add panel peak or tail cautions to either work or peak-stress answers.
    for plan in [short_work.as_str(), short_stress.as_str()] {
        let ran = answered(fchem(&["tack", "panel", plan, &a_wet, &noisy_dry, &b_wet]));
        assert_eq!(ran.text("payload.horizon_s"), Some("10"), "{}", ran.line);
        assert!(
            ran.line
                .contains(r#""specimen":"A","checkpoint":"dry","time_s":"20","counts":false"#),
            "{}",
            ran.line
        );
        assert_eq!(limitation(&ran, PEAK), None, "{}", ran.line);
        assert_eq!(limitation(&ran, TAILS), None, "{}", ran.line);
        said.push(ran.line);
    }

    // All-counted controls (horizon_s=20): the same noisy A|dry keeps its panel cautions.
    let at = back(&curve, 0).0;
    let full_work_ran = answered(fchem(&[
        "tack", "panel", &full_work, &a_wet, &noisy_dry, &b_wet,
    ]));
    let peak_note = limitation(&full_work_ran, PEAK).unwrap();
    assert!(
        peak_note.contains(&format!(
            " times in {noisy_dry}. Noise alone can reach that"
        )),
        "{peak_note}"
    );
    let tail_note = limitation(&full_work_ran, TAILS).unwrap();
    assert!(
        tail_note.contains(&format!(" % in {noisy_dry} behind sample {at}. If")),
        "{tail_note}"
    );
    let full_stress_ran = answered(fchem(&[
        "tack",
        "panel",
        &full_stress,
        &a_wet,
        &noisy_dry,
        &b_wet,
    ]));
    let stress_peak = limitation(&full_stress_ran, PEAK).unwrap();
    assert!(
        stress_peak.contains(&format!(
            " times in {noisy_dry}. Noise alone can reach that"
        )),
        "{stress_peak}"
    );
    assert_eq!(
        limitation(&full_stress_ran, TAILS),
        None,
        "{}",
        full_stress_ran.line
    );
    said.extend([full_work_ran.line, full_stress_ran.line]);

    // Post-horizon refusal controls: extraction and calibrated SI checks still refuse at horizon_s=10.
    let up_dry = save(
        &dir,
        "a-dry-up.tack",
        &trace(A_DRY, &ends(true, &pull(STRONG, 0, 0, 60))),
    );
    let ran_up = fchem(&["tack", "panel", &short_work, &a_wet, &up_dry, &b_wet]);
    refused(
        &ran_up,
        &format!("{up_dry}: withdrawal omits a return to baseline"),
        "take out the samples behind",
    );
    let cal_over_dry = save(
        &dir,
        "a-dry-cal-over.tack",
        &A_DRY.replace("separation_gain=1,1", "separation_gain=1,100"),
    );
    let ran_cal = fchem(&["tack", "panel", &short_work, &a_wet, &cal_over_dry, &b_wet]);
    refused(
        &ran_cal,
        &format!("{cal_over_dry}: with calibration, the probe moves up to 0.2 m"),
        "`separation_gain` is a dimensionless factor around 1",
    );
    said.extend([ran_up.line, ran_cal.line]);

    assert_valid(&said);
}

#[test]
fn persistent_noise_belongs_only_to_inspections_in_a_dwell_window() {
    let dir = scratch("persistent-noise");
    let (header, _) = PANEL.split_once("event=first").unwrap();
    let plan = |dwell: u32| {
        save(
            &dir,
            &format!("dwell-{dwell}.exposure"),
            &format!(
                "{header}event=persistent\ndwell_s={dwell}\nhorizon_s=25\n\
                 checkpoint=0|init\ncheckpoint=10|wet\ncheckpoint=25|dry\n\
                 specimen=A\nvisit=A|init|center|A/init\n\
                 visit=A|wet|left|A/wet\nvisit=A|dry|right|A/dry\n"
            ),
        )
    };
    let dwell_10_plan = plan(10);
    let dwell_15_plan = plan(15);
    let dwell_30_plan = plan(30);
    let curve = ends(false, &pull(30_000, 0, 0, 900));
    let init = A_DRY
        .replace("checkpoint=dry", "checkpoint=init")
        .replace("trace_source=A/dry", "trace_source=A/init")
        .replace("probe_site=right", "probe_site=center");
    let noisy_init = save(&dir, "a-init-noisy.tack", &trace(&init, &curve));
    let wet = save(&dir, "a-wet.tack", A_WET);
    let dry = save(&dir, "a-dry.tack", A_DRY);
    let noisy_dry = save(&dir, "a-dry-noisy.tack", &trace(A_DRY, &curve));
    let ask = |schedule: &str, a_dry: &str| {
        answered(fchem(&[
            "tack",
            "panel",
            schedule,
            &noisy_init,
            &wet,
            a_dry,
        ]))
    };
    let dwell_10 = ask(&dwell_10_plan, &dry);
    let dwell_15_init = ask(&dwell_15_plan, &dry);
    let dwell_15_both = ask(&dwell_15_plan, &noisy_dry);
    let dwell_30 = ask(&dwell_30_plan, &noisy_dry);
    for note in [PEAK, TAILS] {
        let included = limitation(&dwell_10, note).unwrap();
        assert!(included.contains(&noisy_init), "{included}");
        assert_eq!(
            limitation(&dwell_15_init, note),
            None,
            "{}",
            dwell_15_init.line
        );
        let retained = limitation(&dwell_15_both, note).unwrap();
        assert!(retained.contains(&noisy_dry), "{retained}");
        assert!(!retained.contains(&noisy_init), "{retained}");
        assert_eq!(limitation(&dwell_30, note), None, "{}", dwell_30.line);
    }
    assert_valid(&[
        dwell_10.line,
        dwell_15_init.line,
        dwell_15_both.line,
        dwell_30.line,
    ]);
}
