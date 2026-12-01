//! BD-052.06: MVC manifests as data (§34.5 minimal fields); a row without a typed root is incomplete.
//!
//! Green does NOT prove: that any listed claim is a good MVC anchor, that event ids exist (BD-555 brings them at M1),
//! or anything about G-DATA-09/G-DATA-18 beyond which rows they may count.

mod support;

use fchem_packs::licence::LicenseTier;
use fchem_packs::manifest::{MvcManifest, MvcRow, TargetClass, TypedRoot, UncertaintyStatus};
use fchem_packs::pack::PackId;
use std::time::Instant;
use support::{CASES, Line, Rng, b3, case_seed, emit, master_seed};

fn row(
    pack: &str,
    claim: &str,
    root: Option<TypedRoot>,
    event: Option<&str>,
    target: TargetClass,
) -> MvcRow {
    MvcRow {
        pack_id: PackId::parse(pack).expect("id"),
        claim_id: claim.to_owned(),
        tier: LicenseTier::AttributedFactsBounded,
        typed_root: root,
        uncertainty: UncertaintyStatus::Unstated,
        event_id: event.map(str::to_owned),
        target,
        seal_digest: [7; 32],
    }
}

#[test]
fn manifest_round_trips_all_minimal_fields() {
    let started = Instant::now();
    let mut m = MvcManifest::new();
    m.push(row(
        "fchem-mvc0-octadecane",
        "c-melt",
        Some(TypedRoot::EvaluatedReference {
            evaluation: "NIST TRC eval 2021".into(),
            group: "n-alkanes".into(),
        }),
        None,
        TargetClass::IndependentEndpoint,
    ))
    .expect("event_id absent at M0 is allowed");
    m.push(row(
        "fchem-mvc0-octadecane",
        "c-latent",
        Some(TypedRoot::LabAcquisition {
            raw: "b3:raw".into(),
            specimen: "spec-1".into(),
        }),
        Some("event-1"),
        TargetClass::IndirectUnderModel {
            equation: "DSC peak area".into(),
            assumptions: "baseline linear".into(),
        },
    ))
    .expect("row");
    m.push(row(
        "fchem-fsri-foam",
        "c-k",
        Some(TypedRoot::ReportedEvent {
            event: "FSRI 2022 test".into(),
            occurrence: "run 3".into(),
        }),
        None,
        TargetClass::SecondaryCompilation,
    ))
    .expect("row");
    m.push(row(
        "fchem-fsri-foam",
        "c-rho",
        None,
        None,
        TargetClass::FittedParameter,
    ))
    .expect("rootless rows are listed");
    let text = m.encode();
    let back = MvcManifest::decode(&text).expect("decode");
    assert_eq!(back, m);
    assert_eq!(back.encode(), text);
    // Duplicate (pack, claim) refuses; a '-' or blank field refuses (it would collide with "absent").
    assert!(
        m.clone()
            .push(row(
                "fchem-fsri-foam",
                "c-rho",
                None,
                None,
                TargetClass::FittedParameter
            ))
            .is_err()
    );
    assert!(
        m.clone()
            .push(row(
                "fchem-fsri-foam",
                "-",
                None,
                None,
                TargetClass::FittedParameter
            ))
            .is_err()
    );
    assert!(
        m.clone()
            .push(row(
                "fchem-fsri-foam",
                "c-x",
                None,
                Some(" "),
                TargetClass::FittedParameter
            ))
            .is_err()
    );
    // Non-canonical text (rows out of order) refuses.
    let mut lines: Vec<&str> = text.lines().collect();
    lines.swap(2, 3);
    assert!(MvcManifest::decode(&(lines.join("\n") + "\n")).is_err());
    let line = Line::check("BD-052.06", "mvc/round-trip", started)
        .input("manifest", b3(text.as_bytes()))
        .render();
    emit("bd052_06_round_trip.jsonl", &[line]);
}

#[test]
fn rootless_row_is_incomplete_and_never_counted() {
    let started = Instant::now();
    let mut m = MvcManifest::new();
    let root = || {
        Some(TypedRoot::EvaluatedReference {
            evaluation: "e".into(),
            group: "g".into(),
        })
    };
    m.push(row(
        "fchem-a-x",
        "c1",
        root(),
        None,
        TargetClass::IndependentEndpoint,
    ))
    .expect("row");
    m.push(row(
        "fchem-a-x",
        "c2",
        None,
        None,
        TargetClass::IndependentEndpoint,
    ))
    .expect("row");
    m.push(row(
        "fchem-b-y",
        "c1",
        None,
        Some("ev"),
        TargetClass::SecondaryCompilation,
    ))
    .expect("row");
    let counted: Vec<_> = m
        .counted()
        .map(|r| (r.pack_id.as_str(), r.claim_id.as_str()))
        .collect();
    let incomplete: Vec<_> = m
        .incomplete()
        .map(|r| (r.pack_id.as_str(), r.claim_id.as_str()))
        .collect();
    assert_eq!(counted, vec![("fchem-a-x", "c1")]);
    assert_eq!(incomplete, vec![("fchem-a-x", "c2"), ("fchem-b-y", "c1")]);
    let line = Line::check("BD-052.06", "mvc/incomplete", started)
        .input("manifest", b3(m.encode().as_bytes()))
        .extra("counted", counted.len().to_string())
        .extra("incomplete", incomplete.len().to_string())
        .render();
    emit("bd052_06_incomplete.jsonl", &[line]);
}

fn word(rng: &mut Rng) -> String {
    const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789 .:/()+";
    let n = 1 + rng.index(12);
    let w: String = (0..n)
        .map(|_| char::from(ALPHABET[rng.index(ALPHABET.len())]))
        .collect();
    let w = w.trim().to_owned();
    if w.is_empty() || w == "-" {
        "w".to_owned()
    } else {
        format!("x{w}")
    }
}

/// Property: encode → decode → encode is byte-identical over seeded manifests.
#[test]
fn encode_decode_encode_is_identity() {
    let started = Instant::now();
    let master = master_seed(0x5eed_0052_0006);
    for case in 0..CASES {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let mut m = MvcManifest::new();
        for _ in 0..rng.index(12) {
            let root = match rng.below(4) {
                0 => None,
                1 => Some(TypedRoot::LabAcquisition {
                    raw: word(&mut rng),
                    specimen: word(&mut rng),
                }),
                2 => Some(TypedRoot::ReportedEvent {
                    event: word(&mut rng),
                    occurrence: word(&mut rng),
                }),
                _ => Some(TypedRoot::EvaluatedReference {
                    evaluation: word(&mut rng),
                    group: word(&mut rng),
                }),
            };
            let target = match rng.below(4) {
                0 => TargetClass::IndependentEndpoint,
                1 => TargetClass::IndirectUnderModel {
                    equation: word(&mut rng),
                    assumptions: word(&mut rng),
                },
                2 => TargetClass::FittedParameter,
                _ => TargetClass::SecondaryCompilation,
            };
            let mut r = row(
                &format!("fchem-p{}-s{}", rng.below(4), rng.below(4)),
                &word(&mut rng),
                root,
                None,
                target,
            );
            r.tier = LicenseTier::ALL[rng.index(4)];
            r.uncertainty = if rng.chance(50) {
                UncertaintyStatus::Stated
            } else {
                UncertaintyStatus::Unstated
            };
            r.event_id = rng.chance(50).then(|| word(&mut rng));
            for b in &mut r.seal_digest {
                *b = rng.below(256) as u8;
            }
            let _ = m.push(r); // duplicates refuse; the property is over what was admitted
        }
        let text = m.encode();
        let back = MvcManifest::decode(&text).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        assert_eq!(back.encode(), text, "seed {seed}");
        assert_eq!(back, m, "seed {seed}");
    }
    let line = Line::check("BD-052.06", "mvc/round-trip-property", started)
        .seed(master)
        .extra("cases", CASES.to_string())
        .render();
    emit("bd052_06_property.jsonl", &[line]);
}
