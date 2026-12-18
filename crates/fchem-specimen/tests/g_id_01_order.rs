//! BD-045.05: G-ID-01 (A-4): wet→hot and hot→wet under one protocol hash bind distinct readouts and cache keys
//! (§8.6, §24.2, §30.7). Planted defect: additive dose used as identity.
//!
//! The gate check takes an identity function `(specimen, history) -> (readout binding, cache key)` and fails when any
//! equal-dose, different-order pair collides. The honest arm runs it over the crate's own identity (the final
//! `StateCheckpointRef` of the history's chain, bound with the protocol hash by `ReadoutBinding`); the planted arm runs
//! it over a test-only identity that hashes the additive dose (per-segment sums), which must collide and fail the gate.
//! Both arms run on B4's toy pair and on 1,000 seeded random pairs (a random segment multiset in two distinct orders,
//! so the dose is equal by construction). Neither arm is ignored (CGR-06).
//!
//! Green proves: the gate check separates the two orders through the public API and catches the dose identity, and
//! B4's toy state (a test-only model) ends wet→hot at (1, 1/2) and hot→wet at (1, 0) under equal total exposure.
//! Green does NOT prove: the candidate-bound M0 registry `gate_evidence` for `fchem-claims.json` (BD-059/BD-063/
//! BD-075 are not built), or any state model's prediction for either order.

mod support;

use fchem_elements::Rational;
use fchem_specimen::{ExposureHistory, ReadoutBinding, SpecimenRef, StateCheckpointRef};
use fs_blake3::ContentHash;
use std::time::Instant;
use support::make::{hot, random_segment, random_virtual, wet};
use support::{LogLine, Rng, case_seed, master_seed};

const BEAD: &str = "BD-045.05";
const PAIRS: u64 = 1_000;

type Identity = dyn Fn(&SpecimenRef, &ExposureHistory) -> (ContentHash, ContentHash);

fn protocol() -> ContentHash {
    fs_blake3::hash_domain(
        "org.franken-chemistry.test-protocol.v1",
        b"PROT-DMA-01 at 1 Hz, 305 K",
    )
}

/// The crate's identity: the final checkpoint's readout binding under the protocol, and its cache key.
fn honest(specimen: &SpecimenRef, history: &ExposureHistory) -> (ContentHash, ContentHash) {
    let chain =
        StateCheckpointRef::chain(specimen, history, "end-of-cure", "toy-ms.v1").expect("chain");
    let binding = ReadoutBinding::new(protocol(), chain.last().expect("root"));
    (binding.checkpoint().content_hash(), binding.cache_key())
}

/// PLANTED: the additive dose (exact per-segment sums of duration, duration x T, duration x RH, duration x strain and
/// duration x irradiance) as identity. Equal-dose histories collide whatever their order.
fn dose(specimen: &SpecimenRef, history: &ExposureHistory) -> (ContentHash, ContentHash) {
    let mut sums = [Rational::integer(0); 5];
    for s in history.segments() {
        let d = s.duration_s();
        let terms = [
            d,
            d.checked_mul(s.temperature_k()).unwrap(),
            d.checked_mul(s.ambient_rh()).unwrap(),
            d.checked_mul(s.strain()).unwrap(),
            d.checked_mul(s.irradiance_w_m2()).unwrap(),
        ];
        for (sum, t) in sums.iter_mut().zip(terms) {
            *sum = sum.checked_add(t).unwrap();
        }
    }
    let text = format!(
        "{}|{:?}|{:?}",
        specimen.display(),
        sums,
        protocol().to_hex()
    );
    let id = fs_blake3::hash_domain("org.franken-chemistry.planted-dose.v1", text.as_bytes());
    (id, fs_blake3::hash_domain("planted-cache", &id.0))
}

/// The G-ID-01 gate check: every pair must get distinct readout bindings and distinct cache keys.
fn gate(
    identity: &Identity,
    specimen: &SpecimenRef,
    pairs: &[(ExposureHistory, ExposureHistory)],
) -> Result<(), String> {
    for (k, (a, b)) in pairs.iter().enumerate() {
        let (ra, ka) = identity(specimen, a);
        let (rb, kb) = identity(specimen, b);
        if ra == rb || ka == kb {
            return Err(format!(
                "additive dose not detected: pair {k} collides\n  a = {:?}\n  b = {:?}",
                a.segments()
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>(),
                b.segments()
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
            ));
        }
    }
    Ok(())
}

/// B4's pair plus seeded random pairs: one segment multiset in two distinct orders.
fn pairs(master: u64) -> Vec<(ExposureHistory, ExposureHistory)> {
    let mut out = vec![(
        ExposureHistory::new(vec![wet(), hot()]),
        ExposureHistory::new(vec![hot(), wet()]),
    )];
    for index in 0..PAIRS {
        let mut rng = Rng::new(case_seed(master, index));
        let n = 2 + rng.below(4) as usize;
        let segments: Vec<_> = (0..n).map(|_| random_segment(&mut rng)).collect();
        let mut other = segments.clone();
        // A random rotation or swap that changes the sequence (the generated segments are distinct with
        // overwhelming probability; a pair that would not change is redrawn by rotating once more).
        let i = rng.below(n as u64) as usize;
        let j = (i + 1 + rng.below(n as u64 - 1) as usize) % n;
        other.swap(i, j);
        if other == segments {
            other.rotate_left(1);
        }
        assert_ne!(other, segments, "case {index}: no distinct order");
        out.push((ExposureHistory::new(segments), ExposureHistory::new(other)));
    }
    out
}

fn run_arm(arm: &str, identity: &Identity) -> (Result<(), String>, String) {
    let started = Instant::now();
    let master = master_seed(0x61d0_0001);
    let specimen = random_virtual(&mut Rng::new(master));
    let pairs = pairs(master);
    let result = gate(identity, &specimen, &pairs);
    let (wh, hw) = (&pairs[0].0, &pairs[0].1);
    let (rw, kw) = identity(&specimen, wh);
    let (rh, kh) = identity(&specimen, hw);
    let line = LogLine::check(BEAD, format!("g-id-01/{arm}"), started)
        .input("seed", format!("seed:{master}"))
        .extra("pairs", pairs.len().to_string())
        .extra(
            "gate",
            support::json_str(if result.is_ok() { "pass" } else { "fail" }),
        )
        .extra("wet_hot_binding", support::json_str(&rw.to_hex()))
        .extra("hot_wet_binding", support::json_str(&rh.to_hex()))
        .extra("wet_hot_cache_key", support::json_str(&kw.to_hex()))
        .extra("hot_wet_cache_key", support::json_str(&kh.to_hex()))
        .render();
    (result, line)
}

/// B4's toy state (§8.6, §24.2): state `(m, s)`; `wet(m, s) = (1, s)`, `hot(m, s) = (m, s + m/2)`. Test-only: it shows
/// the pair the gate separates really ends in different states; the crate itself runs no state model.
fn b4_toy_state(order: &[&str]) -> (Rational, Rational) {
    let half = Rational::new(1, 2).unwrap();
    order.iter().fold(
        (Rational::integer(0), Rational::integer(0)),
        |(m, s), step| match *step {
            "wet" => (Rational::integer(1), s),
            "hot" => (m, s.checked_add(m.checked_mul(half).unwrap()).unwrap()),
            other => panic!("unknown B4 step {other}"),
        },
    )
}

#[test]
fn g_id_01_honest_arm_order_reversal_gives_distinct_bindings_and_cache_keys() {
    // B4: wet→hot ends at (1, 1/2), hot→wet at (1, 0), with equal total exposure.
    let (wet_hot, hot_wet) = (b4_toy_state(&["wet", "hot"]), b4_toy_state(&["hot", "wet"]));
    assert_eq!(
        wet_hot,
        (Rational::integer(1), Rational::new(1, 2).unwrap())
    );
    assert_eq!(hot_wet, (Rational::integer(1), Rational::integer(0)));
    assert_eq!(
        ExposureHistory::new(vec![wet(), hot()]).total_duration_s(),
        ExposureHistory::new(vec![hot(), wet()]).total_duration_s()
    );
    let (result, line) = run_arm("honest", &honest);
    result.expect("G-ID-01 honest arm");
    support::emit("bd-045-05-g-id-01-honest.jsonl", &[line]);
}

#[test]
fn g_id_01_planted_arm_additive_dose_identity_fails() {
    let (result, line) = run_arm("planted", &dose);
    let err =
        result.expect_err("additive dose not detected: the planted dose identity passed G-ID-01");
    assert!(
        err.contains("pair 0 collides"),
        "B4's wet/hot pair must be the first collision: {err}"
    );
    support::emit("bd-045-05-g-id-01-planted.jsonl", &[line]);
}

/// Spell `r` another way that `Rational::from_str` reads back as `r`. The two spellings are an unreduced ratio, and,
/// when the denominator has no prime factor other than 2 and 5, a decimal with trailing zeros.
fn respell(r: Rational, rng: &mut Rng) -> String {
    let (n, d) = (r.numerator(), r.denominator());
    let mut rest = d;
    while rest % 2 == 0 {
        rest /= 2;
    }
    while rest % 5 == 0 {
        rest /= 5;
    }
    if rest == 1 && rng.below(2) == 0 {
        let mut k = 0u32;
        while 10i128.pow(k) % d != 0 {
            k += 1;
        }
        let digits = k + 1 + rng.below(3) as u32;
        let scaled = n * (10i128.pow(k) / d) * 10i128.pow(digits - k);
        let unit = 10i128.pow(digits);
        let sign = if scaled < 0 { "-" } else { "" };
        format!(
            "{sign}{}.{:0width$}",
            scaled.abs() / unit,
            scaled.abs() % unit,
            width = digits as usize
        )
    } else {
        let k = 2 + i128::from(rng.below(8) as u8);
        format!("{}/{}", n * k, d * k)
    }
}

/// The history rebuilt from respelled text: every rational field of every segment is written another way and
/// parsed back. Half the time it is built segment by segment through `then`. Returns the history, the spellings
/// used and the canonical spellings.
fn respelled(
    history: &ExposureHistory,
    rng: &mut Rng,
) -> (ExposureHistory, Vec<String>, Vec<String>) {
    let (mut texts, mut canonical, mut segments) = (Vec::new(), Vec::new(), Vec::new());
    for segment in history.segments() {
        let mut spec = segment.spec();
        for value in [
            &mut spec.duration_s,
            &mut spec.temperature_k,
            &mut spec.ambient_rh,
            &mut spec.strain,
            &mut spec.irradiance_w_m2,
        ] {
            let text = respell(*value, rng);
            canonical.push(value.to_string());
            *value = text.parse().expect("a respelling parses");
            texts.push(text);
        }
        segments.push(fchem_specimen::ExposureSegment::new(spec).expect("a respelled segment"));
    }
    let rebuilt = if rng.below(2) == 0 {
        ExposureHistory::new(segments)
    } else {
        segments
            .into_iter()
            .fold(ExposureHistory::new(Vec::new()), ExposureHistory::then)
    };
    (rebuilt, texts, canonical)
}

/// FW-60.02e: G-ID-01's null run. It takes 1,001 equal-dose pairs: B4's pair and 1,000 fresh seeded pairs. Each
/// history in a pair is rebuilt from respelled values (unreduced ratios and decimals with trailing zeros), so each pair
/// gives two presentation variants. A respelled history must keep its history id and its readout binding and cache
/// key. The gate run on the respelled pairs must still separate every pair. A false alarm is a changed identity, or a
/// gate failure on the respelled pairs. The equal-dose reversal is not a variant: it changes the history id by design.
/// The planted identity hashes the value spellings, so it must change on the same variants.
#[test]
fn fw60_02e_g_id_01_null_variants_over_respelled_histories() {
    let master = master_seed(600_231);
    let specimen = random_virtual(&mut Rng::new(master));
    let pairs = pairs(master);
    let mut rng = Rng::new(master ^ 0x5245_5350);
    let (mut variants, mut false_alarms, mut planted, mut first) =
        (0usize, 0usize, 0usize, Vec::new());
    let mut respelled_pairs = Vec::with_capacity(pairs.len());
    for (k, (a, b)) in pairs.iter().enumerate() {
        let (a2, ta, ca) = respelled(a, &mut rng);
        let (b2, tb, cb) = respelled(b, &mut rng);
        for (original, variant, texts, canonical) in [(a, &a2, &ta, &ca), (b, &b2, &tb, &cb)] {
            variants += 1;
            if variant.id() != original.id()
                || honest(&specimen, variant) != honest(&specimen, original)
            {
                false_alarms += 1;
                if first.len() < 5 {
                    first.push(format!("pair {k}: {texts:?}"));
                }
            }
            planted += usize::from(texts != canonical);
        }
        respelled_pairs.push((a2, b2));
    }
    if let Err(e) = gate(&honest, &specimen, &respelled_pairs) {
        false_alarms += 1;
        first.push(e);
    }
    println!(
        "FW60NULL {{\"seed\":{master},\"gates\":[\"G-ID-01\"],\"pairs\":{},\"variants\":{variants},\
         \"false_alarms\":{false_alarms},\"planted_text_alarms\":{planted}}}",
        pairs.len()
    );
    assert_eq!(false_alarms, 0, "seed {master}: {first:#?}");
    assert_eq!(planted, variants, "a respelling matched the canonical text");
}
