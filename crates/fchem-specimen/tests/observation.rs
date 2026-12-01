//! BD-045.04: `ObservationRef` (kind `observation`) wrapping `fs_matdb::ObservationId`, with the NL-05 root refusal.
//!
//! Green proves: the reference carries the fs-matdb id it wraps; every §30.2 field moves its id; an observation of a
//! synthetic specimen, or one rooted in a simulated trace, is refused (`Error::SimulatedRoot`); a missing
//! `RightsRecordId` or `PhysicalMeasurementEventId`, or a blank method, revision or instrument, refuses
//! `FCHEM-ID-MISSING-AXIS`; over 1,000 seeded random observations encode -> decode -> encode is byte-identical; bytes
//! naming a non-`ChainRoot` root kind refuse on decode.
//! Green does NOT prove: that the fs-matdb id names a registered dataset (no `MaterialDb` is opened here), the
//! `ProvenanceStep` roles between root and observation (BD-557), or the contents of the rights and event records
//! (`fchem-packs`, BD-555).

mod support;

use fchem_elements::codec::{self, Id};
use fchem_specimen::{
    Censoring, ChainRoot, Error, ObservationDraft, ObservationRef, OfferedRoot, SpecimenRef,
};
use fs_blake3::ContentHash;
use fs_matdb::ObservationId;
use std::time::Instant;
use support::make::{random_measured, random_virtual};
use support::{LogLine, Rng, b3, case_seed, master_seed};

const BEAD: &str = "BD-045.04";
const CASES: u64 = 1_000;

fn draft(byte: u8) -> ObservationDraft {
    ObservationDraft {
        matdb: ObservationId(fs_blake3::hash_domain("fs-matdb-test", &[byte])),
        raw_artefact: ContentHash([byte; 32]),
        method: "dsc-heat-cool-heat".to_owned(),
        method_revision: "ISO 11357-2:2020".to_owned(),
        instrument: "dsc-unit-1".to_owned(),
        calibration: ContentHash([byte.wrapping_add(1); 32]),
        condition_trace: ContentHash([byte.wrapping_add(2); 32]),
        censoring: Censoring::Uncensored,
        rights: Some(Id::from_full_bytes([byte.wrapping_add(3); 32])),
        event: Some(Id::from_full_bytes([byte.wrapping_add(4); 32])),
        root: OfferedRoot::Chain(ChainRoot::LabAcquisition(ContentHash(
            [byte.wrapping_add(5); 32],
        ))),
    }
}

fn random_draft(rng: &mut Rng) -> ObservationDraft {
    let censoring = [
        Censoring::Uncensored,
        Censoring::Left,
        Censoring::Right,
        Censoring::Interval,
    ][rng.below(4) as usize];
    let root_hash = ContentHash(rng.bytes32());
    let root = match rng.below(3) {
        0 => ChainRoot::LabAcquisition(root_hash),
        1 => ChainRoot::ReportedEvent(root_hash),
        _ => ChainRoot::EvaluatedReference(root_hash),
    };
    ObservationDraft {
        matdb: ObservationId(ContentHash(rng.bytes32())),
        raw_artefact: ContentHash(rng.bytes32()),
        method: rng.ident(16),
        method_revision: rng.ident(8),
        instrument: rng.ident(12),
        calibration: ContentHash(rng.bytes32()),
        condition_trace: ContentHash(rng.bytes32()),
        censoring,
        rights: Some(Id::from_full_bytes(rng.bytes32())),
        event: Some(Id::from_full_bytes(rng.bytes32())),
        root: OfferedRoot::Chain(root),
    }
}

fn measured() -> SpecimenRef {
    random_measured(&mut Rng::new(21))
}

#[test]
fn observation_unit_wraps_the_matdb_id_and_every_field_moves_the_id() {
    let started = Instant::now();
    let s = measured();
    let base = ObservationRef::new(&s, draft(1)).expect("honest observation");
    assert_eq!(base.matdb_id(), draft(1).matdb, "the wrapped fs-matdb id");
    assert_eq!(base.specimen(), s.id());
    assert!(base.display().starts_with("fchem:observation:"));
    assert_eq!(base.pack_safe().len(), "fchem.observation.".len() + 64);
    let d = draft(1);
    let other = draft(9);
    let variants: Vec<(&str, ObservationDraft)> = vec![
        (
            "matdb",
            ObservationDraft {
                matdb: other.matdb,
                ..d.clone()
            },
        ),
        (
            "raw_artefact",
            ObservationDraft {
                raw_artefact: other.raw_artefact,
                ..d.clone()
            },
        ),
        (
            "method",
            ObservationDraft {
                method: "dsc-single-heat".to_owned(),
                ..d.clone()
            },
        ),
        (
            "method_revision",
            ObservationDraft {
                method_revision: "ISO 11357-2:2013".to_owned(),
                ..d.clone()
            },
        ),
        (
            "instrument",
            ObservationDraft {
                instrument: "dsc-unit-2".to_owned(),
                ..d.clone()
            },
        ),
        (
            "calibration",
            ObservationDraft {
                calibration: other.calibration,
                ..d.clone()
            },
        ),
        (
            "condition_trace",
            ObservationDraft {
                condition_trace: other.condition_trace,
                ..d.clone()
            },
        ),
        (
            "censoring",
            ObservationDraft {
                censoring: Censoring::Right,
                ..d.clone()
            },
        ),
        (
            "rights",
            ObservationDraft {
                rights: other.rights,
                ..d.clone()
            },
        ),
        (
            "event",
            ObservationDraft {
                event: other.event,
                ..d.clone()
            },
        ),
        (
            "root hash",
            ObservationDraft {
                root: other.root,
                ..d.clone()
            },
        ),
        (
            "root kind",
            ObservationDraft {
                root: OfferedRoot::Chain(ChainRoot::ReportedEvent(ContentHash([6; 32]))),
                ..d.clone()
            },
        ),
    ];
    for (field, v) in variants {
        assert_ne!(
            ObservationRef::new(&s, v).unwrap().id(),
            base.id(),
            "{field} did not move the id"
        );
    }
    let s2 = random_measured(&mut Rng::new(22));
    assert_ne!(
        ObservationRef::new(&s2, draft(1)).unwrap().id(),
        base.id(),
        "specimen did not move the id"
    );
    let line = LogLine::check(BEAD, "observation/fields", started)
        .input("observation", b3(&codec::encode(&base)))
        .extra("matdb_id", support::json_str(&base.matdb_id().0.to_hex()));
    support::emit("bd-045-04-observation-fields.jsonl", &[line.render()]);
}

#[test]
fn observation_unit_nl05_and_missing_field_refusals() {
    let started = Instant::now();
    let s = measured();
    let synthetic = random_virtual(&mut Rng::new(23));
    let d = draft(1);
    let mut lines = Vec::new();
    // NL-05: a synthetic specimen's trace, or a solver run's trace, is never an observation root.
    for (case, result) in [
        (
            "synthetic-specimen",
            ObservationRef::new(&synthetic, d.clone()),
        ),
        (
            "simulated-trace-root",
            ObservationRef::new(
                &s,
                ObservationDraft {
                    root: OfferedRoot::SimulatedTrace {
                        run_receipt: ContentHash([7; 32]),
                    },
                    ..d.clone()
                },
            ),
        ),
    ] {
        match result {
            Err(err @ Error::SimulatedRoot { .. }) => {
                assert!(!err.repair().is_empty());
                lines.push(
                    LogLine::check(BEAD, format!("observation/{case}"), started)
                        .input("draft", b3(format!("{d:?}").as_bytes()))
                        .extra("error", support::json_str(&err.to_string()))
                        .render(),
                );
            }
            other => panic!("simulated root accepted ({case}): {other:?}"),
        }
    }
    for (case, bad) in [
        (
            "no-rights",
            ObservationDraft {
                rights: None,
                ..d.clone()
            },
        ),
        (
            "no-event",
            ObservationDraft {
                event: None,
                ..d.clone()
            },
        ),
        (
            "blank-method",
            ObservationDraft {
                method: String::new(),
                ..d.clone()
            },
        ),
        (
            "blank-revision",
            ObservationDraft {
                method_revision: " ".to_owned(),
                ..d.clone()
            },
        ),
        (
            "blank-instrument",
            ObservationDraft {
                instrument: "\t".to_owned(),
                ..d.clone()
            },
        ),
    ] {
        let err = ObservationRef::new(&s, bad).expect_err(case);
        assert_eq!(
            err.code().map(|c| c.as_str()),
            Some("FCHEM-ID-MISSING-AXIS"),
            "{case}: {err}"
        );
        let mut line = LogLine::check(BEAD, format!("observation/{case}"), started)
            .input("draft", b3(format!("{d:?}").as_bytes()));
        line.refusal = Some("FCHEM-ID-MISSING-AXIS".to_owned());
        lines.push(line.render());
    }
    assert!(ObservationRef::new(&s, d).is_ok(), "honest control");
    support::emit("bd-045-04-observation-refusals.jsonl", &lines);
}

#[test]
fn observation_property_round_trip_over_random_observations() {
    let started = Instant::now();
    let master = master_seed(0x0b5e_0004);
    for index in 0..CASES {
        let seed = case_seed(master, index);
        let mut rng = Rng::new(seed);
        let s = random_measured(&mut rng);
        let obs = ObservationRef::new(&s, random_draft(&mut rng))
            .unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        let bytes = codec::encode(&obs);
        let back: ObservationRef =
            codec::decode(&bytes).unwrap_or_else(|e| panic!("seed {seed}: {e:?}"));
        assert_eq!(back, obs, "seed {seed}");
        assert_eq!(
            codec::encode(&back),
            bytes,
            "seed {seed}: re-encode differs"
        );
    }
    // Planted bytes: the root-kind byte set to 4 (no ChainRoot kind; a simulated trace is never one).
    let obs = ObservationRef::new(&measured(), draft(1)).unwrap();
    let mut bytes = codec::encode(&obs);
    let at = bytes.len() - (8 + 32) - 1;
    assert_eq!(bytes[at], 1, "root kind byte (lab acquisition)");
    bytes[at] = 4;
    let err = codec::decode::<ObservationRef>(&bytes).expect_err("root kind 4 decoded");
    assert_eq!(err.code.as_str(), "FCHEM-ID-COMPOSITION-UNCLOSED");
    let line = LogLine::check(BEAD, "observation/round-trip", started)
        .input("seed", format!("seed:{master}"))
        .extra("cases", CASES.to_string());
    support::emit("bd-045-04-observation-property.jsonl", &[line.render()]);
}
