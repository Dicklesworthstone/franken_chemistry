//! §30.9 / INV-DATA-91. These synthetic transcriptions never enter the measured corpus.
mod support;
use fchem_claim::refs::measurement::codec;
use fchem_packs::identity::*;
use std::time::Instant;
use support::{Line, Rng, b3, case_seed, emit, master_seed};

const CASES: u64 = 1000;
fn work(key: &str) -> SourceWork {
    SourceWork::new(WorkType::Publication, key, vec![]).unwrap()
}
fn reading(value: f64, unit: &str) -> Reading {
    Reading {
        value: SourceF64::new(value).unwrap(),
        unit: unit.to_owned(),
    }
}
fn scan(key: &str, rate: f64) -> EventFields {
    EventFields {
        specimen: Specimen::Label("film A".into()),
        property: "Tg".into(),
        method: "DSC".into(),
        conditions: [
            ("heating rate".into(), reading(rate, "K/min")),
            ("pressure".into(), reading(101325.0, "Pa")),
        ]
        .into(),
        history: None,
        replicate: 0,
        first_report: work(key).id(),
    }
}
fn check_property(bead: &'static str, name: &str, seed: u64, start: Instant) {
    let line = Line::check(bead, name, start)
        .seed(seed)
        .input("generator", b3(include_bytes!("measurement_events.rs")))
        .input(&format!("cases-{CASES}"), b3(&CASES.to_le_bytes()))
        .extra("cases", CASES.to_string())
        .render();
    emit(&format!("{bead}-{name}.jsonl"), &[line]);
}

#[test]
fn source_and_physical_event_bind_only_their_own_fields() {
    let start = Instant::now();
    let paper = work("primary-1");
    let other = work("primary-2");
    let dataset = |ids| SourceWork::new(WorkType::DatasetRelease, "archive-v1", ids).unwrap();
    let copy = dataset(vec![paper.id(), other.id()]);
    assert_eq!(copy.id(), dataset(vec![other.id(), paper.id()]).id());
    assert_ne!(copy.id(), dataset(vec![paper.id()]).id());
    assert_ne!(paper.id(), other.id());
    assert_ne!(dataset(vec![]).id(), work("archive-v1").id());
    assert!(copy.derived_from().contains(&paper.id()));
    assert!(SourceWork::new(WorkType::Thesis, "x", vec![paper.id(); 2]).is_err());
    let bytes = codec::encode(&copy);
    assert_eq!(codec::decode::<SourceWork>(&bytes).unwrap(), copy);
    assert_eq!(
        SourceWorkId::from_pack_safe(&copy.id().pack_safe()).unwrap(),
        copy.id()
    );
    assert_eq!(
        SourceWorkId::from_display(&copy.id().display()).unwrap(),
        copy.id()
    );
    assert_eq!(copy.id().as_bytes().len(), 32);

    let fields = scan("primary-1", 10.0);
    let event = PhysicalMeasurementEvent::new(fields.clone()).unwrap();
    let id = event.id();
    assert_eq!(event.lineage(), paper.id());
    assert_eq!(id.as_bytes().len(), 32);
    assert_eq!(
        PhysicalMeasurementEventId::from_pack_safe(&id.pack_safe()).unwrap(),
        id
    );
    assert_eq!(
        PhysicalMeasurementEventId::from_display(&id.display()).unwrap(),
        id
    );
    assert!(PhysicalMeasurementEventId::from_display(&id.short()).is_err());
    let mut altered = fields.clone();
    altered.conditions.get_mut("pressure").unwrap().unit = "kPa".into();
    let mut changed_axis = fields.clone();
    changed_axis
        .conditions
        .insert("storage".into(), reading(1., "s"));
    for f in [
        EventFields {
            specimen: Specimen::Label("film B".into()),
            ..fields.clone()
        },
        EventFields {
            specimen: Specimen::Identified(SpecimenId::from_full_bytes([4; 32])),
            ..fields.clone()
        },
        EventFields {
            property: "Tm".into(),
            ..fields.clone()
        },
        EventFields {
            method: "DMA".into(),
            ..fields.clone()
        },
        EventFields {
            history: Some(ExposureHistoryId::from_full_bytes([4; 32])),
            ..fields.clone()
        },
        EventFields {
            replicate: 1,
            ..fields.clone()
        },
        EventFields {
            first_report: other.id(),
            ..fields.clone()
        },
        scan("primary-1", 20.),
        altered,
        changed_axis,
    ] {
        assert_ne!(id, PhysicalMeasurementEvent::new(f).unwrap().id());
    }
    assert!(
        PhysicalMeasurementEvent::new(EventFields {
            method: " ".into(),
            ..fields
        })
        .is_err()
    );
    let mut raw = codec::encode(&event);
    raw.push(0);
    assert!(codec::decode::<PhysicalMeasurementEvent>(&raw).is_err());
    emit(
        "event-fields.jsonl",
        &[Line::check("BD-555.01", "source-and-event", start)
            .input("work", b3(&bytes))
            .input("event", b3(&codec::encode(&event)))
            .render()],
    );
}

#[test]
fn seeded_event_condition_order_is_irrelevant() {
    let start = Instant::now();
    let seed = master_seed(55501);
    for n in 0..CASES {
        let s = case_seed(seed, n);
        let mut rng = Rng::new(s);
        let mut data = scan(
            &format!("work-{}", rng.next_u64()),
            rng.below(90) as f64 + 1.,
        );
        data.replicate = rng.next_u64();
        data.specimen = if rng.chance(50) {
            Specimen::Label(format!("sample-{}", rng.next_u64()))
        } else {
            Specimen::Identified(SpecimenId::from_full_bytes([rng.below(256) as u8; 32]))
        };
        data.property = format!("property-{}", rng.next_u64());
        data.method = format!("method-{}", rng.next_u64());
        if rng.chance(50) {
            data.history = Some(ExposureHistoryId::from_full_bytes(
                [rng.below(256) as u8; 32],
            ));
        }
        data.conditions
            .insert("time".into(), reading(rng.below(500) as f64, "s"));
        let original = PhysicalMeasurementEvent::new(data.clone()).unwrap();
        let mut conditions: Vec<_> = data.conditions.into_iter().collect();
        rng.shuffle(&mut conditions);
        data.conditions = conditions.into_iter().collect();
        let again = PhysicalMeasurementEvent::new(data).unwrap();
        assert_eq!(original.id(), again.id(), "seed={s}, fields={original:?}");
        assert_eq!(
            codec::decode::<PhysicalMeasurementEvent>(&codec::encode(&original)).unwrap(),
            again,
            "seed={s}"
        );
    }
    check_property("BD-555.01", "condition-order", seed, start);
}

fn record(key: &str, rate: f64) -> Transcription {
    let event = PhysicalMeasurementEvent::new(scan(key, rate)).unwrap();
    let extraction = Extraction {
        publication: event.lineage(),
        locator: "Table 1, A".into(),
        extractor: "reader-a".into(),
        two_key_record: [13; 32],
        unit: "mK".into(),
        digitization_radius: 1,
    };
    Transcription {
        event,
        extraction,
        value: 312000,
        groups: Groupings {
            family: Some(format!("family-{key}")),
            ..Groupings::default()
        },
    }
}

#[test]
fn occurrence_fields_and_dependence_edges() {
    let start = Instant::now();
    let works = [work("A"), work("B"), work("C")];
    let a = record("A", 10.);
    let id = a.occurrence().unwrap();
    assert_eq!(id.as_bytes().len(), 32);
    assert_eq!(
        ExtractionOccurrenceId::from_pack_safe(&id.pack_safe()).unwrap(),
        id
    );
    for x in [
        Extraction {
            publication: works[2].id(),
            ..a.extraction.clone()
        },
        Extraction {
            locator: "Fig 2".into(),
            ..a.extraction.clone()
        },
        Extraction {
            extractor: "B".into(),
            ..a.extraction.clone()
        },
        Extraction {
            two_key_record: [9; 32],
            ..a.extraction.clone()
        },
        Extraction {
            digitization_radius: 2,
            ..a.extraction.clone()
        },
        Extraction {
            unit: "uK".into(),
            ..a.extraction.clone()
        },
    ] {
        assert_ne!(
            id,
            Transcription {
                extraction: x,
                ..a.clone()
            }
            .occurrence()
            .unwrap()
        );
    }
    let mut b = record("B", 10.);
    let mut c = record("C", 10.);
    let mut x = a.clone();
    let ids = [x.event.id(), b.event.id(), c.event.id()];
    x.groups.batch = Some("1".into());
    b.groups.laboratory = Some("1".into());
    c.groups.repeatability = Some("1".into());
    assert_eq!(x.occurrence().unwrap(), id);
    let partition = |a: &Transcription, b: &Transcription, c: &Transcription| {
        dependence_groups(&works, &[a.clone(), b.clone(), c.clone()]).unwrap()
    };
    let before = partition(&x, &b, &c);
    assert_ne!(before[&ids[0]], before[&ids[1]]);
    assert_ne!(before[&ids[1]], before[&ids[2]]);
    x.groups.calibration = Some("ref".into());
    b.groups.calibration = Some("ref".into());
    let ab = partition(&x, &b, &c);
    assert_eq!(ab[&ids[0]], ab[&ids[1]]);
    assert_ne!(before[&ids[0]], ab[&ids[0]]);
    assert_ne!(ab[&ids[1]], ab[&ids[2]]);
    b.groups.repeatability = c.groups.repeatability.clone();
    let abc = partition(&x, &b, &c);
    assert_eq!(abc[&ids[0]], abc[&ids[2]]);
    assert_ne!(abc[&ids[0]], ab[&ids[0]]);
    assert_eq!(abc[&ids[0]].as_bytes().len(), 32);
    let faster = record("A", 20.);
    assert_ne!(faster.occurrence().unwrap(), id);
    let same = partition(&x, &faster, &c);
    assert_eq!(same[&ids[0]], same[&faster.event.id()]);
    let collection = SourceWork::new(
        WorkType::Report,
        "digest",
        vec![works[0].id(), works[2].id()],
    )
    .unwrap();
    assert!(dependence_groups(std::slice::from_ref(&collection), &[a.clone(), c.clone()]).is_err());
    let derived =
        dependence_groups(&[works[0].clone(), works[2].clone(), collection], &[a, c]).unwrap();
    assert_eq!(derived[&ids[0]], derived[&ids[2]]);
    emit(
        "group-fields.jsonl",
        &[Line::check("BD-555.02", "component-edges", start)
            .input("fixture", b3(include_bytes!("measurement_events.rs")))
            .render()],
    );
}

fn random_rows(rng: &mut Rng) -> (Vec<SourceWork>, Vec<Transcription>) {
    let mut works = Vec::new();
    let mut rows = Vec::new();
    for i in 0..6 {
        let key = format!("source-{i}");
        works.push(work(&key));
        let mut row = record(&key, 10.);
        if rng.chance(60) {
            row.groups.laboratory = Some(format!("lab-{}", rng.below(4)));
        }
        if rng.chance(40) {
            row.groups.batch = Some(format!("batch-{}", rng.below(4)));
        }
        rows.push(row);
    }
    (works, rows)
}

#[test]
fn group_partition_is_permutation_invariant_and_edges_only_merge() {
    let start = Instant::now();
    let seed = master_seed(55502);
    for i in 0..CASES {
        let s = case_seed(seed, i);
        let mut rng = Rng::new(s);
        let (mut works, mut rows) = random_rows(&mut rng);
        let a = dependence_groups(&works, &rows).unwrap();
        rng.shuffle(&mut works);
        rng.shuffle(&mut rows);
        assert_eq!(
            a,
            dependence_groups(&works, &rows).unwrap(),
            "seed={s} rows={rows:?}"
        );
        for row in &mut rows[..2] {
            row.groups.calibration = Some("shared".into());
        }
        let b = dependence_groups(&works, &rows).unwrap();
        assert_eq!(b[&rows[0].event.id()], b[&rows[1].event.id()], "seed={s}");
        for (x, g) in &a {
            for (y, h) in &a {
                assert!(
                    g != h || b[x] == b[y],
                    "seed={s}, rows={rows:?} groups={a:?} -> {b:?}"
                );
            }
        }
    }
    check_property("BD-555.02", "group-partition", seed, start);
}

fn compilations() -> (Vec<SourceWork>, Vec<Transcription>) {
    let mut works = vec![work("primary")];
    let mut rows = Vec::new();
    for name in ["handbook", "database"] {
        let source = SourceWork::new(WorkType::Report, name, vec![works[0].id()]).unwrap();
        let mut row = record("primary", 10.);
        row.extraction.publication = source.id();
        works.push(source);
        rows.push(row);
    }
    (works, rows)
}

#[test]
fn equivalence_preserves_disagreement_and_review() {
    let start = Instant::now();
    let (works, mut rows) = compilations();
    let (a, b) = (rows[0].occurrence().unwrap(), rows[1].occurrence().unwrap());
    let exact = Census::build(&works, &rows, &[]).unwrap();
    let mut chain = works.clone();
    chain.push(SourceWork::new(WorkType::Report, "digest", vec![works[1].id()]).unwrap());
    let mut copy = rows[0].clone();
    copy.extraction.publication = chain[3].id();
    assert!(Census::build(&chain, std::slice::from_ref(&copy), &[]).is_ok());
    chain.push(work("unrelated"));
    copy.extraction.publication = chain[4].id();
    assert!(Census::build(&chain, &[copy], &[]).is_err());
    assert_eq!((exact.events().len(), exact.occurrences().len()), (1, 2));
    assert_eq!(exact.equivalence_key(a), exact.equivalence_key(b));
    rows[1].value += 2;
    let touching = Census::build(&works, &rows, &[]).unwrap();
    assert_ne!(touching.equivalence_key(a), touching.equivalence_key(b));
    assert!(touching.disagreements().is_empty());
    rows[1].value += 1;
    let conflict = Census::build(&works, &rows, &[]).unwrap();
    assert_ne!(conflict.equivalence_key(a), conflict.equivalence_key(b));
    assert_eq!(conflict.disagreements().len(), 1);
    let review = Adjudication {
        left: a,
        right: b,
        reviewers: ["alice".into(), "bob".into()],
        reason: "source erratum".into(),
    };
    for bad in [
        Adjudication {
            reason: " ".into(),
            ..review.clone()
        },
        Adjudication {
            reviewers: ["alice".into(), "alice".into()],
            ..review.clone()
        },
        Adjudication {
            left: b,
            ..review.clone()
        },
    ] {
        assert!(Census::build(&works, &rows, &[bad]).is_err());
    }
    let reviewed = Census::build(&works, &rows, &[review]).unwrap();
    assert_eq!(reviewed.equivalence_key(a), reviewed.equivalence_key(b));
    assert_eq!(
        reviewed.adjudications().next().unwrap().reason,
        "source erratum"
    );
    assert_eq!(reviewed.disagreements(), conflict.disagreements());
    assert_eq!(reviewed.occurrences(), conflict.occurrences());
    assert_eq!(reviewed.occurrences()[&a].value, 312000);
    assert_eq!(reviewed.occurrences()[&b].value, 312003);
    rows[0].value = i128::MIN;
    rows[1].value = i128::MAX;
    assert_eq!(
        Census::build(&works, &rows, &[])
            .unwrap()
            .disagreements()
            .len(),
        1
    );
    rows[0].extraction.digitization_radius = u128::MAX;
    assert!(
        Census::build(&works, &rows, &[])
            .unwrap()
            .disagreements()
            .is_empty()
    );
    rows[0].extraction.unit = "K".into();
    assert!(Census::build(&works, &rows, &[]).is_err());
    rows[0].extraction = rows[1].extraction.clone();
    assert!(Census::build(&works, &rows, &[]).is_err());
    emit(
        "discordance.jsonl",
        &[Line::check("BD-555.03", "discordance", start)
            .input("fixture", b3(include_bytes!("measurement_events.rs")))
            .extra("events", reviewed.events().len().to_string())
            .extra("groups", reviewed.group_count().to_string())
            .extra("occurrences", reviewed.occurrences().len().to_string())
            .extra("disagreements", reviewed.disagreements().len().to_string())
            .render()],
    );
}

#[test]
fn seeded_reprints_independent_scans_and_order() {
    let start = Instant::now();
    let seed = master_seed(55503);
    for i in 0..CASES {
        let s = case_seed(seed, i);
        let mut rng = Rng::new(s);
        let (mut works, mut rows) = random_rows(&mut rng);
        let before = Census::build(&works, &rows, &[]).unwrap();
        let j = rng.below(6) as usize;
        let mut copy = rows[j].clone();
        let reprint = SourceWork::new(WorkType::Report, "digest", vec![works[j].id()]).unwrap();
        copy.extraction.publication = reprint.id();
        copy.value += rng.below(6) as i128;
        works.push(reprint);
        rows.push(copy);
        let after = Census::build(&works, &rows, &[]).unwrap();
        assert_eq!(before.events(), after.events(), "reprint seed={s}");
        assert_eq!(after.occurrences().len(), 7, "reprint seed={s}");
        let second = record(&format!("source-{j}"), 11. + rng.below(60) as f64);
        let second_id = second.event.id();
        rows.push(second);
        let both = Census::build(&works, &rows, &[]).unwrap();
        assert_eq!(both.events().len(), 7, "independent seed={s}");
        assert_eq!(
            both.events()[&second_id],
            both.events()[&rows[j].event.id()],
            "scan seed={s}"
        );
        rng.shuffle(&mut works);
        rng.shuffle(&mut rows);
        assert_eq!(
            both,
            Census::build(&works, &rows, &[]).unwrap(),
            "order seed={s}"
        );
    }
    check_property("BD-555.03", "reprint-independent-order", seed, start);
}

const CUT: &str = "FCHEM-DATA-SPLIT-CUTS-GROUP";

#[test]
fn split_checks_family_and_inventory() {
    use Side::{Calibration, Confirmation};
    let start = Instant::now();
    let works = [work("a"), work("b")];
    let mut rows = [record("a", 10.), record("b", 10.)];
    let (a, b) = (rows[0].event.id(), rows[1].event.id());
    let request = [(a, Calibration), (b, Confirmation)].into();
    let build = |rows: &[Transcription]| Census::build(&works, rows, &[]).unwrap();
    let ok = build(&rows);
    assert_eq!(
        ok.split(&request).unwrap(),
        Split {
            calibration: vec![a],
            confirmation: vec![b]
        }
    );
    assert!(ok.split(&[(a, Calibration)].into()).is_err());
    rows[0].groups.family = None;
    assert!(build(&rows).split(&request).is_err());
    rows[0].groups.family = rows[1].groups.family.clone();
    let family = build(&rows);
    assert_eq!(family.group_count(), 2);
    let refusal = family.split(&request).unwrap_err();
    assert_eq!(refusal.code(), Some(CUT));
    emit(
        "family.jsonl",
        &[Line::check("BD-555.04", "family", start)
            .input("fixture", b3(include_bytes!("measurement_events.rs")))
            .refused(&refusal)
            .render()],
    );
}

#[test]
fn seeded_splits_respect_all_shared_sources() {
    use Side::{Calibration, Confirmation};
    let start = Instant::now();
    let seed = master_seed(55504);
    for i in 0..CASES {
        let s = case_seed(seed, i);
        let mut rng = Rng::new(s);
        let (works, rows) = random_rows(&mut rng);
        let census = Census::build(&works, &rows, &[]).unwrap();
        let request: std::collections::BTreeMap<_, _> = rows
            .iter()
            .map(|r| {
                (
                    r.event.id(),
                    if rng.chance(50) {
                        Calibration
                    } else {
                        Confirmation
                    },
                )
            })
            .collect();
        // A path crosses the partition iff one original edge crosses it.
        let crosses = rows.iter().any(|a| {
            rows.iter().any(|b| {
                let same_lab =
                    a.groups.laboratory.is_some() && a.groups.laboratory == b.groups.laboratory;
                let same_batch = a.groups.batch.is_some() && a.groups.batch == b.groups.batch;
                (same_lab || same_batch) && request[&a.event.id()] != request[&b.event.id()]
            })
        });
        match census.split(&request) {
            Err(e) => assert!(crosses && e.code() == Some(CUT), "seed={s} error={e:?}"),
            Ok(split) => {
                assert!(!crosses, "seed={s} rows={rows:?}");
                assert_eq!(
                    split.calibration.len() + split.confirmation.len(),
                    6,
                    "seed={s}"
                );
                for (event, side) in request {
                    assert_eq!(
                        split.calibration.contains(&event),
                        side == Calibration,
                        "seed={s}"
                    );
                    assert_eq!(
                        split.confirmation.contains(&event),
                        side == Confirmation,
                        "seed={s}"
                    );
                }
            }
        }
    }
    check_property("BD-555.04", "split", seed, start);
}

fn linked_pair(shared_calibration: bool) -> (Vec<SourceWork>, Vec<Transcription>) {
    if shared_calibration {
        let mut rows = vec![record("A", 10.), record("B", 20.)];
        for row in &mut rows {
            row.groups.calibration = Some("standard".into());
        }
        (vec![work("A"), work("B")], rows)
    } else {
        (vec![work("A")], vec![record("A", 10.), record("A", 20.)])
    }
}

#[test]
fn scans_and_calibration_share_one_block() {
    use Side::{Calibration, Confirmation};
    let start = Instant::now();
    for (stage, shared) in [("separate-rates", false), ("same-standard", true)] {
        let (works, rows) = linked_pair(shared);
        let census = Census::build(&works, &rows, &[]).unwrap();
        let a = rows[0].event.id();
        let b = rows[1].event.id();
        assert_eq!(
            (census.events().len(), census.group_count()),
            (2, 1),
            "{rows:?}"
        );
        assert_eq!(
            census
                .split(&[(a, Calibration), (b, Calibration)].into())
                .unwrap()
                .calibration
                .len(),
            2
        );
        let refusal = census
            .split(&[(a, Calibration), (b, Confirmation)].into())
            .unwrap_err();
        assert_eq!(refusal.code(), Some(CUT), "{rows:?}");
        assert!(
            refusal.reason.contains(&census.events()[&a].display()),
            "{refusal:?}"
        );
        emit(
            &format!("{stage}.jsonl"),
            &[Line::check("BD-555.04", stage, start)
                .input("fixture", b3(include_bytes!("measurement_events.rs")))
                .refused(&refusal)
                .render()],
        );
    }
}
