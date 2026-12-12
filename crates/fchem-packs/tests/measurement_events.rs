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

fn counts(c: &Census) -> [usize; 4] {
    [
        c.events().len(),
        c.occurrences().len(),
        c.group_count(),
        c.disagreements().len(),
    ]
}

fn census_line(bead: &'static str, stage: &str, start: Instant, c: &Census) -> Line {
    Line::check(bead, stage, start)
        .input("fixture", b3(include_bytes!("measurement_events.rs")))
        .extra("events", c.events().len().to_string())
        .extra("occurrences", c.occurrences().len().to_string())
        .extra("groups", c.group_count().to_string())
        .extra("disagreements", c.disagreements().len().to_string())
}

const MISSED: &str = "planted defect not detected (CGR-06)";

fn check_counts(
    stage: &str,
    works: &[SourceWork],
    rows: &[Transcription],
    expected: [usize; 4],
    plant: Option<[usize; 4]>,
) {
    let start = Instant::now();
    let c = Census::build(works, rows, &[]).unwrap();
    let actual = counts(&c);
    if let Some(mutant) = plant {
        assert_ne!(mutant, expected, "{MISSED} {stage}: {rows:?}");
        assert_ne!(mutant, actual, "{MISSED} {stage}: {rows:?}");
    }
    assert_eq!(actual, expected, "{stage}: {rows:?} {c:?}");
    emit(
        &format!("{stage}.jsonl"),
        &[census_line("BD-555.05", stage, start, &c).render()],
    );
}

#[test]
fn old_key() {
    let (works, rows) = linked_pair(false);
    // Both scans have the same polymer and lineage. The old key drops the rate.
    let old: std::collections::BTreeSet<_> = rows
        .iter()
        .map(|r| ("polymer-A", r.event.lineage()))
        .collect();
    check_counts(
        "old-key",
        &works,
        &rows,
        [2, 2, 1, 0],
        Some([old.len(), 2, 1, 0]),
    );
}

#[test]
fn honest_scans() {
    let (works, rows) = linked_pair(false);
    check_counts("honest-scans", &works, &rows, [2, 2, 1, 0], None);
}

#[test]
fn reprint_counted() {
    let (works, rows) = compilations();
    let copies: std::collections::BTreeSet<_> =
        rows.iter().map(|r| r.occurrence().unwrap()).collect();
    check_counts(
        "reprint-counted",
        &works,
        &rows,
        [1, 2, 1, 0],
        Some([copies.len(), 2, 1, 0]),
    );
}

#[test]
fn honest_reprint() {
    let (works, rows) = compilations();
    check_counts("honest-reprint", &works, &rows, [1, 2, 1, 0], None);
}

fn namespaces() -> (Vec<SourceWork>, Vec<Transcription>) {
    let works = vec![work("A"), work("B"), work("C"), work("D")];
    let key = works[3].id().display();
    let mut rows = vec![
        record("A", 10.),
        record("B", 10.),
        record("C", 10.),
        record("D", 10.),
    ];
    rows[0].groups.repeatability = Some(key.clone());
    rows[1].groups.batch = Some(key.clone());
    rows[2].groups.laboratory = Some(key);
    (works, rows)
}

#[test]
fn merged_groupings() {
    let (works, rows) = namespaces();
    let flat: std::collections::BTreeSet<_> = rows
        .iter()
        .map(|r| {
            let g = &r.groups;
            g.repeatability
                .as_ref()
                .or(g.batch.as_ref())
                .or(g.laboratory.as_ref())
                .cloned()
                .unwrap_or_else(|| r.extraction.publication.display())
        })
        .collect();
    check_counts(
        "merged-groupings",
        &works,
        &rows,
        [4, 4, 4, 0],
        Some([4, 4, flat.len(), 0]),
    );
}

#[test]
fn honest_groupings() {
    let (works, rows) = namespaces();
    check_counts("honest-groupings", &works, &rows, [4, 4, 4, 0], None);
}

fn split_arm(stage: &str, shared: bool, cut: bool) {
    use Side::{Calibration, Confirmation};
    let start = Instant::now();
    let (mut works, mut rows) = linked_pair(shared);
    works.push(work("independent"));
    rows.push(record("independent", 10.));
    let c = Census::build(&works, &rows, &[]).unwrap();
    let [a, b, d] = [0, 1, 2].map(|i| rows[i].event.id());
    let request = [
        (a, Calibration),
        (b, if cut { Confirmation } else { Calibration }),
        (d, Confirmation),
    ]
    .into();
    let result = c.split(&request);
    let mut line = census_line("BD-555.06", stage, start, &c);
    if cut {
        let e = result.expect_err(MISSED);
        assert_eq!(e.code(), Some(CUT), "{stage} {request:?} {c:?}");
        assert!(e.reason.contains(&c.events()[&a].display()));
        line = line.refused(&e);
    } else {
        let split = result.unwrap();
        assert_eq!(split.confirmation, vec![d]);
        assert_eq!(split.calibration, vec![a.min(b), a.max(b)]);
    }
    emit(&format!("{stage}.jsonl"), &[line.render()]);
}

#[test]
fn split_shared_calibration() {
    split_arm("split-shared-calibration", true, true);
}

#[test]
fn split_two_scans() {
    split_arm("split-two-scans", false, true);
}

#[test]
fn honest_splits() {
    split_arm("honest-shared-calibration", true, false);
    split_arm("honest-two-scans", false, false);
}

// PolyMetriX CuratedGlassTempDataset, Zenodo 10.5281/zenodo.15210035 (CC BY 4.0).
// Zero-based record 3 of the BD-039.05 parse. Only the derived repeat identifier
// and digests are carried forward. All measurements and seal bytes below are synthetic.
const REPEAT: &str = "9b8535f85d32327f4d6fbaf5aac9ab05d5c47cf3c2de7e4c0caf655d266e9884";
const SOURCE: &str = "b3:fe04efa1deaf6a71107c53072d2819506a70ae5b9c2b216aa2df7d4865e10940";
const RECORD: &str = "b3:a6aa7be62d9cdbe2400c6d7361c4d4ec3c1b965e51c28b9da01d259bf99930f0";

#[test]
fn mvc_tg_census() {
    use fchem_packs::licence::LicenseTier;
    use fchem_packs::manifest::{MvcManifest, MvcRow, TargetClass, TypedRoot, UncertaintyStatus};
    use fchem_packs::pack::PackId;
    use fchem_registry::KeyRegistry;
    let start = Instant::now();
    let keys = KeyRegistry::tg();
    let midpoint = keys.get("tg_dsc_midpoint").unwrap();
    let mut alternate = midpoint.estimand().unwrap().clone();
    alternate.operator = keys
        .get("tg_dsc_onset")
        .unwrap()
        .estimand()
        .unwrap()
        .operator
        .clone();
    let changed = midpoint.clone().with_estimand(alternate);
    assert_ne!(
        midpoint.key_id(),
        changed.key_id(),
        "operator must change property key"
    );

    let (mut works, mut rows) = compilations();
    let acquisition = |rate, replicate| {
        let mut fields = scan("primary", rate);
        fields.specimen = Specimen::Label(format!("film-A/{REPEAT}"));
        fields.replicate = replicate;
        fields.property = midpoint.key_id().display();
        fields.method = midpoint.estimand().unwrap().operator.operator_id.clone();
        PhysicalMeasurementEvent::new(fields).unwrap()
    };
    for row in &mut rows {
        row.event = acquisition(10., 0);
        row.groups.calibration = Some("calibrator-1".into());
    }
    let base = Census::build(&works, &rows, &[]).unwrap();
    assert_eq!(counts(&base), [1, 2, 1, 0], "two compilations {base:?}");
    let reprint = SourceWork::new(WorkType::Publication, "reprint", vec![works[1].id()]).unwrap();
    let mut alias = rows[0].clone();
    alias.extraction.publication = reprint.id();
    alias.extraction.extractor = "digitizer-b".into();
    alias.extraction.locator = "Figure 2".into();
    alias.value += 4;
    rows.push(alias);
    works.push(reprint);
    let copies = Census::build(&works, &rows, &[]).unwrap();
    // The reprint disagrees with each of two copies. Both pairwise audit
    // records must survive even though the original copies agree exactly.
    assert_eq!(counts(&copies), [1, 3, 1, 2], "reprint {copies:?}");
    let alias_id = rows[2].occurrence().unwrap();
    for original in &rows[..2] {
        let id = original.occurrence().unwrap();
        assert!(
            copies
                .disagreements()
                .iter()
                .any(|d| (d.left, d.right) == (id.min(alias_id), id.max(alias_id)))
        );
    }
    for (rate, replicate) in [(20., 0), (10., 1)] {
        let mut row = rows[0].clone();
        row.event = acquisition(rate, replicate);
        row.extraction.publication = works[0].id();
        row.extraction.locator = format!("scan-{rate}-{replicate}");
        rows.push(row);
        let partial = Census::build(&works, &rows, &[]).unwrap();
        assert_eq!(
            counts(&partial),
            [rows.len() - 2, rows.len(), 1, 2],
            "rate={rate} replicate={replicate} {partial:?}"
        );
    }
    let mut manifest = MvcManifest::new();
    for (i, row) in rows.iter().enumerate() {
        let event = row.event.id().display();
        manifest
            .push(MvcRow {
                pack_id: PackId::parse("fchem-mvc0-tg-fixture").unwrap(),
                claim_id: format!("claim-{i}"),
                tier: LicenseTier::AttributedFactsBounded,
                typed_root: Some(TypedRoot::ReportedEvent {
                    event: event.clone(),
                    occurrence: row.occurrence().unwrap().display(),
                }),
                uncertainty: UncertaintyStatus::Unstated,
                event_id: Some(event),
                target: if row.extraction.publication == works[0].id() {
                    TargetClass::IndependentEndpoint
                } else {
                    TargetClass::SecondaryCompilation
                },
                seal_digest: *fs_blake3::hash_bytes(b"synthetic TG fixture").as_bytes(),
            })
            .unwrap();
    }
    let text = manifest.encode();
    let decoded = MvcManifest::decode(&text).unwrap();
    assert_eq!(text, decoded.encode());
    let census = Census::for_manifest(&decoded, &works, &rows, &[]).unwrap();
    assert_eq!(counts(&census), [3, 5, 1, 2], "round trip {census:?}");
    assert!(Census::for_manifest(&decoded, &works, &rows[..4], &[]).is_err());
    let mut incomplete = MvcManifest::new();
    for r in &decoded.rows()[1..] {
        incomplete.push(r.clone()).unwrap();
    }
    assert!(Census::for_manifest(&incomplete, &works, &rows, &[]).is_err());
    let mut wrong = decoded.rows()[0].clone();
    wrong.event_id = Some(rows[4].event.id().display());
    incomplete.push(wrong).unwrap();
    assert!(Census::for_manifest(&incomplete, &works, &rows, &[]).is_err());
    let mut request: std::collections::BTreeMap<_, _> = census
        .events()
        .keys()
        .map(|&k| (k, Side::Calibration))
        .collect();
    request.insert(rows[4].event.id(), Side::Confirmation);
    assert_eq!(census.split(&request).unwrap_err().code(), Some(CUT));
    emit(
        "mvc-tg-census.jsonl",
        &[census_line("BD-555.07", "mvc-0-tg-fixture", start, &census)
            .input("manifest", b3(text.as_bytes()))
            .input("parse-file", SOURCE.to_string())
            .input("parsed-record-3", RECORD.to_string())
            .input("repeat-unit", format!("b3:{REPEAT}"))
            .render()],
    );
}

fn derived(name: &str, parents: &[&SourceWork]) -> SourceWork {
    SourceWork::new(
        WorkType::DatasetRelease,
        name,
        parents.iter().map(|w| w.id()).collect(),
    )
    .unwrap()
}

fn measurement(report: &SourceWork) -> Transcription {
    let mut row = record("placeholder", 10.);
    let mut fields = row.event.fields().clone();
    fields.first_report = report.id();
    row.event = PhysicalMeasurementEvent::new(fields).unwrap();
    row.extraction.publication = report.id();
    row
}

#[test]
fn primary_roots_and_handbook_exclusions() {
    let start = Instant::now();
    let (b, v, p) = (work("Bicerano"), work("van Krevelen"), work("other"));
    let one = derived("first", &[&b]);
    let two = derived("second", &[&one]);
    let three = derived("third", &[&two]);
    let another = derived("other compilation", &[&b]);
    let mut works = vec![
        b.clone(),
        v.clone(),
        p.clone(),
        one,
        two,
        three.clone(),
        another.clone(),
    ];
    let mut rows = vec![
        measurement(&three),
        measurement(&another),
        measurement(&p),
        measurement(&v),
    ];
    let (bs, vs) = ([b.id()].into(), [v.id()].into());
    let census = Census::build(&works, &rows, &[]).unwrap();
    let split = census.lineage_split(&bs, &vs).unwrap();
    let [x, y, z, w] = [0, 1, 2, 3].map(|i| rows[i].event.id());
    let groups = census.events();
    assert_eq!(split.roots[&x], [b.id()].into());
    assert_eq!(split.roots[&y], split.roots[&x]);
    assert_eq!(groups[&x], groups[&y]);
    assert_eq!(split.clusters.len(), 3);
    assert_eq!(
        split.clusters[&groups[&x]],
        HandbookLineage {
            bicerano: true,
            van_krevelen: false
        }
    );
    assert_eq!(split.clusters[&groups[&z]], HandbookLineage::default());
    assert_eq!(
        split.clusters[&groups[&w]],
        HandbookLineage {
            bicerano: false,
            van_krevelen: true
        }
    );
    assert!(census.lineage_split(&Default::default(), &vs).is_err());
    assert!(
        census
            .lineage_split(&bs, &[work("typo").id()].into())
            .is_err()
    );
    let summary = census_line("BD-122.02", "handbook-split", start, &census)
        .extra(
            "bicerano",
            split
                .clusters
                .values()
                .filter(|c| c.bicerano)
                .count()
                .to_string(),
        )
        .extra(
            "van_krevelen",
            split
                .clusters
                .values()
                .filter(|c| c.van_krevelen)
                .count()
                .to_string(),
        )
        .extra(
            "outside",
            split
                .clusters
                .values()
                .filter(|c| !c.bicerano && !c.van_krevelen)
                .count()
                .to_string(),
        );
    // A compilation citing an unrelated original and a handbook keeps the
    // original's primary source. Its block still touches the handbook.
    let copy = derived("compilation", &[&b, &p]);
    let mut alias = rows[2].clone();
    alias.extraction.publication = copy.id();
    let copies = Census::build(
        &[p.clone(), b.clone(), v.clone(), copy],
        &[rows[2].clone(), alias],
        &[],
    )
    .unwrap();
    let copied = copies.lineage_split(&bs, &vs).unwrap();
    assert_eq!(copied.roots[&z], [p.id()].into());
    assert!(copied.clusters[&copies.events()[&z]].bicerano);
    assert_eq!(copied.roots.len(), 1);

    // A release drawing on both handbooks must exclude its entire block from both scorecards.
    // A separate original in the block retains its own roots.
    let both = derived("joint", &[&three, &v]);
    let joint = measurement(&both);
    let j = joint.event.id();
    works.push(both);
    rows.push(joint);
    rows[2].groups.calibration = Some("ref".into());
    rows[4].groups.calibration = Some("ref".into());
    let combined = Census::build(&works, &rows, &[]).unwrap();
    let audit = combined.lineage_split(&bs, &vs).unwrap();
    assert_eq!(audit.roots[&j], [b.id(), v.id()].into());
    assert_eq!(audit.roots[&z], [p.id()].into());
    assert_eq!(audit.clusters.len(), 1);
    let overlap = audit.clusters[&combined.events()[&z]];
    assert!(overlap.bicerano && overlap.van_krevelen);
    emit(
        "lineage.jsonl",
        &[summary
            .extra("overlap_after_join", audit.clusters.len().to_string())
            .render()],
    );
}

// Integer vertices give an independent reachability oracle. Every non-root
// points backwards. Adding an edge rekeys its descendants, so compare events
// by vertex, never by a hash that is expected to change.
#[test]
fn seeded_lineage_closure_is_order_independent_and_monotone() {
    use std::collections::BTreeSet;
    let start = Instant::now();
    let seed = master_seed(12202);
    for n in 0..CASES {
        let s = case_seed(seed, n);
        let mut rng = Rng::new(s);
        let mut edges = vec![BTreeSet::<usize>::new(); 8];
        for (i, parents) in edges.iter_mut().enumerate().skip(3) {
            parents.insert(rng.below(i as u64) as usize);
            for j in 0..i {
                if rng.chance(17) {
                    parents.insert(j);
                }
            }
        }
        // Keep one potential shortcut in reserve for the metamorphic case.
        edges[3] = [0].into();
        let mut resolve = |edges: &[BTreeSet<usize>]| {
            let mut works = vec![work("B"), work("V"), work("P")];
            let bs = [works[0].id()].into();
            let vs = [works[1].id()].into();
            let mut oracle: Vec<BTreeSet<SourceWorkId>> =
                works.iter().map(|w| [w.id()].into()).collect();
            for (i, p) in edges.iter().enumerate().skip(3) {
                let w = derived(
                    &format!("dataset-{i}"),
                    &p.iter().map(|&j| &works[j]).collect::<Vec<_>>(),
                );
                let expected = p.iter().flat_map(|&j| oracle[j].iter().copied()).collect();
                oracle.push(expected);
                works.push(w);
            }
            let mut rows: Vec<_> = works.iter().map(measurement).collect();
            let ids: Vec<_> = rows.iter().map(|r| r.event.id()).collect();
            let c = Census::build(&works, &rows, &[]).unwrap();
            let report = c.lineage_split(&bs, &vs).unwrap();
            for (i, id) in ids.iter().enumerate() {
                assert_eq!(
                    report.roots[id], oracle[i],
                    "seed={s} node={i} graph={edges:?}"
                );
            }
            rng.shuffle(&mut works);
            rng.shuffle(&mut rows);
            let again = Census::build(&works, &rows, &[]).unwrap();
            assert_eq!(
                again.lineage_split(&bs, &vs).unwrap(),
                report,
                "seed={s} graph={edges:?}"
            );
            (
                ids.iter().map(|id| c.events()[id]).collect::<Vec<_>>(),
                oracle,
            )
        };
        let (old, before) = resolve(&edges);
        edges[3].insert(1);
        let (new, after) = resolve(&edges);
        for i in 0..old.len() {
            assert!(before[i].is_subset(&after[i]), "seed={s} graph={edges:?}");
            for j in 0..i {
                assert!(
                    old[i] != old[j] || new[i] == new[j],
                    "seed={s} graph={edges:?} roots={after:?}"
                );
            }
        }
    }
    check_property("BD-122.02", "lineage-closure", seed, start);
}

fn audit_partition(value: &str) -> fchem_packs::seal::SealedCorpus {
    use fchem_packs::seal::{Partition, SealedCorpus};
    let root = support::scratch("audit").join("data/chemdb");
    let registry = root.parent().unwrap().join("chemreg");
    std::fs::create_dir_all(&registry).unwrap();
    std::fs::copy(
        support::workspace().join("data/chemreg/licence-map.toml"),
        registry.join("licence-map.toml"),
    )
    .unwrap();
    fchem_registry::ChemregSeal::scan(&registry)
        .unwrap()
        .write_seal_file()
        .unwrap();
    let pack = support::simple_pack(
        "fchem-audit-sample",
        value,
        fchem_packs::licence::LicenseTier::OpenRedistributable,
    );
    fchem_packs::emit::place(&pack, &root).unwrap();
    let corpus = SealedCorpus::scan(&root, Partition::Root).unwrap();
    corpus.write_seal_file().unwrap();
    corpus
}

fn audit_inputs(
    corpus: &fchem_packs::seal::SealedCorpus,
    families: &[usize],
) -> (fchem_packs::manifest::MvcManifest, Vec<AuditMember>) {
    use fchem_packs::manifest::{MvcManifest, MvcRow, TargetClass, UncertaintyStatus};
    use fchem_registry::structure::PolymerSpecId;
    // Synthetic blind projection. No primary source is needed for registration.
    let mut manifest = MvcManifest::new();
    let mut members = Vec::new();
    for (i, &count) in families.iter().enumerate() {
        for j in 0..count {
            let m = AuditMember {
                pack_id: corpus.packs.keys().next().unwrap().clone(),
                claim_id: format!("claim-{i}-{j}"),
                polymer: PolymerSpecId::from_full_bytes(
                    *fs_blake3::hash_bytes(format!("{i}/{}", j / 2).as_bytes()).as_bytes(),
                ),
                regime: format!("family-{i}"),
            };
            manifest
                .push(MvcRow {
                    pack_id: m.pack_id.clone(),
                    claim_id: m.claim_id.clone(),
                    tier: fchem_packs::licence::LicenseTier::OpenRedistributable,
                    typed_root: None,
                    uncertainty: UncertaintyStatus::Unstated,
                    event_id: None,
                    target: TargetClass::IndependentEndpoint,
                    seal_digest: corpus.digest,
                })
                .unwrap();
            members.push(m);
        }
    }
    (manifest, members)
}

#[test]
fn registered_sample_precedes_lineage_and_rejects_late_changes() {
    use fchem_packs::Rule;
    use std::fs;
    let start = Instant::now();
    let corpus = audit_partition("1234");
    let other = audit_partition("1256");
    let sizes = [24, 3];
    let regimes = ["family-0", "family-1"];
    let (mvc, rows) = audit_inputs(&corpus, &sizes);
    let frame = || AuditFrame::new(&corpus.root, &mvc, &regimes, &rows).unwrap();
    let preview = frame().draw(17, 3).unwrap();
    assert_eq!(preview.selected["family-0"].len(), 3);
    assert_eq!(preview.selected["family-1"].len(), 2);
    assert!(
        preview
            .record
            .contains("seed\t17\nper_regime\t3\nseal\tb3:")
    );
    assert!(
        preview
            .record
            .contains("rule\torg.franken-chemistry.audit.polymer-rank.v1")
    );
    assert_ne!(frame().draw(18, 3).unwrap().selected, preview.selected);
    assert!(frame().draw(17, 0).is_err());
    let (mvc2, _) = audit_inputs(&other, &sizes);
    assert!(AuditFrame::new(&corpus.root, &mvc2, &regimes, &rows).is_err());
    let changed = AuditFrame::new(&other.root, &mvc2, &regimes, &rows).unwrap();
    assert_ne!(changed.draw(17, 3).unwrap().selected, preview.selected);
    assert!(AuditFrame::new(&corpus.root, &mvc, &regimes, &rows[1..]).is_err());
    let mut duplicate = rows.clone();
    duplicate.push(rows[0].clone());
    assert!(AuditFrame::new(&corpus.root, &mvc, &regimes, &duplicate).is_err());
    let mut inconsistent = rows.clone();
    inconsistent[0].regime = regimes[1].into();
    assert!(AuditFrame::new(&corpus.root, &mvc, &regimes, &inconsistent).is_err());
    assert!(
        AuditFrame::new(
            &corpus.root,
            &mvc,
            &["family-0", "family-1", "missing"],
            &rows
        )
        .is_err()
    );
    let dir = support::scratch("registered");
    let registration = frame().register(&dir, 17, 3).unwrap();
    let count = registration
        .audit(|s| {
            assert_eq!(*s, preview);
            assert_eq!(
                fs::read_to_string(dir.join("sample.tsv")).unwrap(),
                s.record
            );
            assert!(frame().register(&dir, 18, 3).is_err());
            Ok(s.selected.values().map(Vec::len).sum::<usize>())
        })
        .unwrap();
    assert_eq!(count, 5);

    let before = support::scratch("before");
    let registration = frame().register(&before, 17, 3).unwrap();
    fs::write(
        before.join("sample.tsv"),
        frame().draw(18, 3).unwrap().record,
    )
    .unwrap();
    let denied = registration
        .audit::<()>(|_| panic!("altered draw reached source reader"))
        .unwrap_err();
    assert_eq!(denied.rule, Rule::AuditSample);
    let during = support::scratch("during");
    let registration = frame().register(&during, 17, 3).unwrap();
    let denied = registration
        .audit(|_| {
            fs::write(during.join("sample.tsv"), "edited").unwrap();
            Ok(())
        })
        .unwrap_err();
    assert_eq!(denied.rule, Rule::AuditSample);
    let registration = frame()
        .register(&support::scratch("seal-change"), 17, 3)
        .unwrap();
    fs::write(corpus.root.join("SEAL"), other.seal_text()).unwrap();
    assert!(
        registration
            .audit::<()>(|_| panic!("changed seal reached source reader"))
            .is_err()
    );

    let line = Line::check("BD-122.01", "register-before-read", start)
        .seed(17)
        .input("seal", support::b3_of(&corpus.digest))
        .input("sample", b3(preview.record.as_bytes()))
        .input("fixture", b3(include_bytes!("measurement_events.rs")))
        .extra("selected", count.to_string())
        .render();
    emit("bd122_01_registered.jsonl", &[line]);
}

#[test]
fn seeded_regime_draw_is_independent_of_row_order() {
    let start = Instant::now();
    let seed = master_seed(12201);
    let partitions: Vec<_> = (1230..1238)
        .map(|v| audit_partition(&v.to_string()))
        .collect();
    for i in 0..CASES {
        let case = case_seed(seed, i);
        let mut rng = Rng::new(case);
        let corpus = &partitions[rng.index(partitions.len())];
        let sizes = [1 + rng.index(40), 1 + rng.index(20), 1 + rng.index(15)];
        let (manifest, mut members) = audit_inputs(corpus, &sizes);
        let draw = rng.next_u64();
        let n = 1 + rng.index(15);
        let mut regimes = ["family-0", "family-1", "family-2"];
        let first = AuditFrame::new(&corpus.root, &manifest, &regimes, &members)
            .unwrap()
            .draw(draw, n)
            .unwrap();
        for (regime, size) in regimes.iter().zip(sizes) {
            let ids = &first.selected[*regime];
            let unique: std::collections::BTreeSet<_> = ids.iter().collect();
            assert_eq!(ids.len(), unique.len(), "seed={case}");
            assert_eq!(ids.len(), size.div_ceil(2).min(n), "seed={case}");
        }
        rng.shuffle(&mut members);
        rng.shuffle(&mut regimes);
        let second = AuditFrame::new(&corpus.root, &manifest, &regimes, &members)
            .unwrap()
            .draw(draw, n)
            .unwrap();
        assert_eq!(
            first, second,
            "seed={case} draw={draw} seal={:?}",
            corpus.digest
        );
    }
    check_property("BD-122.01", "sample-order", seed, start);
}

fn audit_counts(
    works: &[SourceWork],
    rows: &[Transcription],
) -> fchem_packs::Result<std::collections::BTreeMap<String, RegimeCount>> {
    let census = Census::build(works, rows, &[])?;
    census.regime_counts(
        &["A", "B"],
        &[works[0].id()].into(),
        &[works[1].id()].into(),
    )
}

#[test]
fn clusters_count_events_inside_frozen_cross_family_blocks() {
    let start = Instant::now();
    let primary = work("primary");
    let other = work("other");
    let first = derived("first", &[&primary]);
    let second = derived("second", &[&primary]);
    let mut rows = vec![
        record("primary", 5.),
        record("primary", 10.),
        measurement(&first),
        measurement(&second),
        measurement(&other),
    ];
    let works = [primary, other, first, second];
    for (i, row) in rows.iter_mut().enumerate() {
        row.groups.family = Some(if i == 3 { "B" } else { "A" }.into());
        row.groups.laboratory = Some(format!("lab-{i}"));
        row.groups.lot = Some(format!("lot-{i}"));
    }
    let mut copy = rows[0].clone();
    copy.extraction.publication = works[2].id();
    rows.push(copy.clone());
    rows.push(copy);
    let counts = audit_counts(&works, &rows).unwrap();
    let a = &counts["A"];
    let b = &counts["B"];
    assert_eq!(
        [a.rows, a.occurrences, a.events, a.blocks.len()],
        [6, 5, 4, 2],
        "{counts:?}"
    );
    assert_eq!(
        [b.rows, b.occurrences, b.events, b.blocks.len()],
        [1; 4],
        "{counts:?}"
    );
    let (block, flags) = b.blocks.first_key_value().unwrap();
    assert!(flags.bicerano && !flags.van_krevelen && a.blocks[block] == *flags);
    let mut bad = rows[..6].to_vec();
    bad[5].groups.family = Some("B".into());
    assert!(audit_counts(&works, &bad).is_err());
    bad[5].groups.family = None;
    assert!(audit_counts(&works, &bad).is_err());
    assert!(audit_counts(&works, &rows[..2]).is_err());
    let lines: Vec<_> = counts
        .iter()
        .map(|(family, c)| {
            Line::check("BD-122.03", format!("regime-{family}"), start)
                .input("fixture", b3(include_bytes!("measurement_events.rs")))
                .extra("rows", c.rows.to_string())
                .extra("occurrences", c.occurrences.to_string())
                .extra("events", c.events.to_string())
                .extra("clusters", c.blocks.len().to_string())
                .render()
        })
        .collect();
    emit("bd122_03_blocks.jsonl", &lines);
}

#[test]
fn seeded_compilations_cannot_inflate_or_reorder_clusters() {
    let start = Instant::now();
    let seed = master_seed(12203);
    for i in 0..CASES {
        let case = case_seed(seed, i);
        let mut rng = Rng::new(case);
        let n = 2 + rng.index(8);
        let mut works: Vec<_> = (0..n).map(|j| work(&format!("paper-{case}-{j}"))).collect();
        let mut rows = Vec::new();
        for (j, w) in works.iter().enumerate() {
            let mut row = measurement(w);
            row.groups.family = Some(if j % 2 == 0 { "A" } else { "B" }.into());
            row.groups.laboratory = Some(format!("lab-{}", rng.index(n)));
            rows.push(row);
        }
        let before = audit_counts(&works, &rows).unwrap();
        let chosen = rng.index(n);
        let other = (chosen + 1 + rng.index(n - 1)) % n;
        let reprint =
            SourceWork::new(WorkType::Publication, "reprint", vec![works[chosen].id()]).unwrap();
        let compilation = derived("compilation", &[&reprint, &works[other]]);
        for publication in [reprint, compilation] {
            let mut alias = rows[chosen].clone();
            alias.extraction.publication = publication.id();
            works.push(publication);
            rows.push(alias);
            let after = audit_counts(&works, &rows).unwrap();
            for k in ["A", "B"] {
                assert_eq!(before[k].events, after[k].events, "seed={case} {after:?}");
                assert!(
                    after[k].blocks.len() <= before[k].blocks.len(),
                    "seed={case} {before:?} {after:?}"
                );
            }
        }
        let expected = audit_counts(&works, &rows).unwrap();
        let b = works[0].id();
        let v = works[1].id();
        rng.shuffle(&mut works);
        rng.shuffle(&mut rows);
        let actual = Census::build(&works, &rows, &[])
            .unwrap()
            .regime_counts(&["B", "A"], &[b].into(), &[v].into())
            .unwrap();
        assert_eq!(expected, actual, "seed={case}");
    }
    check_property("BD-122.03", "compilation-and-row-order", seed, start);
}

// Build synthetic, typed MVC roots and their original canonical source bytes.
// Only the on-disk consumer is used below. The source label and tick values
// make no claim about the contents of an actual measured polymer pack.
fn audit_dataset(
    corpus: &fchem_packs::seal::SealedCorpus,
    n: usize,
    seed: u64,
    bridge: bool,
) -> std::path::PathBuf {
    build_audit(corpus, n, seed, bridge, false)
}

fn build_audit(
    corpus: &fchem_packs::seal::SealedCorpus,
    n: usize,
    seed: u64,
    bridge: bool,
    shared_source: bool,
) -> std::path::PathBuf {
    use fchem_packs::manifest::{MvcManifest, TypedRoot};
    use fchem_registry::structure::PolymerSpecId;
    let dir = support::scratch("lineage-inputs");
    let hex = |bytes: Vec<u8>| bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
    let (blind, mut members) = audit_inputs(corpus, &[n]);
    let mut manifest = MvcManifest::new();
    let size = if bridge { 2 } else { 50 };
    let mut frame = format!("draw\t{seed}\t{size}\nregime\tfamily-0\n");
    for (i, m) in members.iter_mut().enumerate() {
        m.polymer = PolymerSpecId::from_full_bytes([i as u8; 32]);
        frame.push_str(&format!(
            "member\t{}\t{}\t{}\t{}\n",
            m.pack_id,
            m.claim_id,
            m.polymer.display(),
            m.regime
        ));
    }
    let selected = AuditFrame::new(&corpus.root, &blind, &["family-0"], &members)
        .unwrap()
        .draw(seed, size)
        .unwrap();
    let mut lineage = format!(
        "md\tfamily-0\t{}\n",
        record("md-only", 10.).event.id().display()
    );
    let primary = work("shared-original");
    let terms = |w: &SourceWork| {
        format!(
            "terms\t{}\tordinary\tCC-BY-4.0\t{}\n",
            w.id().display(),
            b3(w.id().as_bytes())
        )
    };
    if shared_source {
        lineage.push_str(&terms(&primary));
        lineage.push_str(&format!("work\tother\t{}\n", hex(codec::encode(&primary))));
    }
    for (i, m) in members.iter().enumerate() {
        let key = format!("source-{seed}-{i}");
        let w = if shared_source {
            derived(&key, &[&primary])
        } else {
            work(&key)
        };
        lineage.push_str(&terms(&w));
        let role = match i {
            0 => "B",
            1 => "VK",
            _ => "other",
        };
        let row = measurement(&w);
        let mut item = blind
            .rows()
            .iter()
            .find(|x| x.claim_id == m.claim_id)
            .unwrap()
            .clone();
        let event = row.event.id().display();
        item.event_id = Some(event.clone());
        item.typed_root = Some(TypedRoot::ReportedEvent {
            event,
            occurrence: row.occurrence().unwrap().display(),
        });
        manifest.push(item).unwrap();
        let (lot, lab) = if !bridge {
            ("-", "-")
        } else {
            match selected.selected["family-0"]
                .iter()
                .position(|p| *p == m.polymer)
            {
                Some(0) => ("shared-lot", "-"),
                Some(_) => ("-", "shared-lab"),
                None => ("shared-lot", "shared-lab"),
            }
        };
        lineage.push_str(&format!(
            "work\t{role}\t{}\nrow\t{}\t{}\tTable 1, A\treader-a\t{}\tmK\t1\t312000\tfamily-0\t-\t-\t{lot}\t{lab}\t-\t-\t-\t-\t-\n",
            hex(codec::encode(&w)),hex(codec::encode(&row.event)),w.id().display(),"0d".repeat(32)
        ));
    }
    for (name, data) in [
        ("manifest", manifest.encode()),
        ("frame", frame),
        ("lineage", lineage),
    ] {
        std::fs::write(dir.join(format!("{name}.tsv")), data).unwrap();
    }
    dir
}

#[test]
fn audit_cli_counts_and_requires_timely_pinned_evidence() {
    use audit::Unmeasured;
    use fchem_packs::rights::Date;
    use std::fs;
    let start = Instant::now();
    let corpus = audit_partition("1734");
    let date = Date::parse("2026-12-10").unwrap();
    let early = Date::parse("2026-12-09").unwrap();
    let cmd = |dir: &std::path::Path| {
        std::process::Command::new(env!("CARGO_BIN_EXE_fchem-pack"))
            .args(["audit-lineage", "--root"])
            .arg(corpus.root.parent().unwrap().parent().unwrap())
            .args(["--date", "2026-12-10"])
            .arg(dir)
            .output()
            .unwrap()
    };
    let mut lines = Vec::new();
    for (n, disposition) in [
        (13, "MEASURED-MISS\tCriterionNotMet\tInconclusive\tShelve"),
        (14, "NOT-FIRED\tCriterionMet\tInconclusive\tContinue"),
    ] {
        let dir = audit_dataset(&corpus, n, 42, false);
        let check = |seal, pin, at| audit::admit(&corpus.root, &dir, seal, pin, at);
        let missing = |refusal: fchem_packs::Refusal| {
            assert_eq!(refusal.code(), Some("FCHEM-DATA-LINEAGE-AUDIT-MISSING"));
            assert!(refusal.reason.contains(&support::b3_of(&corpus.digest)));
            assert!(refusal.reason.contains(corpus.root.to_str().unwrap()));
            assert_eq!(
                refusal.repair,
                "run the registered G-DATA-03 audit and cite its record"
            );
        };
        missing(check(corpus.digest, None, date).unwrap_err());
        let result = cmd(&dir);
        assert!(result.status.success(), "{result:?}");
        let text = String::from_utf8(result.stdout).unwrap();
        assert!(
            text.contains(&format!(
                "clusters\t{n}\tbicerano\t1\tnon_bicerano\t{}\tvan_krevelen\t1",
                n - 1
            )),
            "{text}"
        );
        assert!(
            text.contains("md_labels\tfamily-0\t1\n") && text.contains(disposition),
            "{text}"
        );
        assert_eq!(text.contains("acquire MVC-2"), n < 14);
        let digest = |s: &str| Some(*fs_blake3::hash_bytes(s.as_bytes()).as_bytes());
        let pin = digest(&text);
        assert_eq!(check(corpus.digest, pin, date).unwrap(), text);
        missing(check(corpus.digest, Some([0; 32]), date).unwrap_err());
        missing(check(corpus.digest, pin, early).unwrap_err());
        assert!(check([1; 32], pin, date).is_err());
        let duplicate = cmd(&dir);
        assert_eq!(duplicate.status.code(), Some(1));
        let err = String::from_utf8(duplicate.stderr).unwrap();
        assert!(
            err.contains("outcome=refused") && err.contains("cannot register"),
            "{err}"
        );
        assert!(!err.contains("FCHEM-DATA-LINEAGE-AUDIT-MISSING"));
        if n == 13 {
            for action in ["Continue", ""] {
                let forged = text.replace("Shelve", action);
                fs::write(dir.join("audit.tsv"), &forged).unwrap();
                missing(check(corpus.digest, digest(&forged), date).unwrap_err());
            }
        } else {
            let source = dir.join("lineage.tsv");
            let changed = fs::read_to_string(&source)
                .unwrap()
                .replace("312000", "315000");
            fs::write(source, changed).unwrap();
            missing(check(corpus.digest, pin, date).unwrap_err());
        }
        lines.push(
            Line::check("BD-122.04", format!("cli-{n}"), start)
                .input("fixture", b3(include_bytes!("measurement_events.rs")))
                .input("seal", support::b3_of(&corpus.digest))
                .input("audit", b3(text.as_bytes()))
                .seed(42)
                .extra("clusters", n.to_string())
                .extra("md_labels", "1".into())
                .extra("kill_data_01", support::json_str(disposition))
                .render(),
        );
    }
    for reason in [Unmeasured::Unavailable, Unmeasured::OperationallyBlocked] {
        let text = reason.record(date, "family-0").unwrap();
        assert!(text.contains(&format!(
            "UNMEASURED-KILLED\t{reason:?}\tInconclusive\tShelve"
        )));
        assert!(
            text.contains("2026-12-10")
                && text.contains("acquire MVC-2")
                && !text.contains("MEASURED-MISS")
        );
    }
    let dir = audit_dataset(&corpus, 3, 17, true);
    let text = audit::run(&corpus.root, &dir, date).unwrap();
    assert!(text.contains("events\t2\tclusters\t1"), "{text}");
    let dir = audit_dataset(&corpus, 3, 18, false);
    let path = dir.join("lineage.tsv");
    let text = fs::read_to_string(&path).unwrap();
    let md_id = record("md-only", 10.).event.id().display();
    let real_id = measurement(&work("source-18-0")).event.id().display();
    fs::write(&path, text.replace(&md_id, &real_id)).unwrap();
    assert!(
        audit::run(&corpus.root, &dir, date)
            .unwrap_err()
            .reason
            .contains("MD label")
    );
    assert!(dir.join("sample.tsv").is_file() && !dir.join("audit.tsv").exists());
    emit("bd122_04_cli.jsonl", &lines);
}

#[test]
fn seeded_audit_replays_shuffled_sources_and_assignments() {
    use std::fs;
    let start = Instant::now();
    let seed = master_seed(12204);
    let date = fchem_packs::rights::Date::parse("2026-12-10").unwrap();
    let corpus = audit_partition("1459");
    for i in 0..CASES {
        let case = case_seed(seed, i);
        let mut rng = Rng::new(case);
        let n = 2 + rng.index(14);
        let dir = audit_dataset(&corpus, n, case, false);
        let text =
            audit::run(&corpus.root, &dir, date).unwrap_or_else(|e| panic!("seed={case} {e}"));
        for file in ["frame.tsv", "lineage.tsv"] {
            let path = dir.join(file);
            let input = fs::read_to_string(&path).unwrap();
            let mut lines: Vec<_> = input.lines().collect();
            rng.shuffle(&mut lines);
            fs::write(&path, lines.join("\n") + "\n").unwrap();
        }
        let result = audit::admit(
            &corpus.root,
            &dir,
            corpus.digest,
            Some(*fs_blake3::hash_bytes(text.as_bytes()).as_bytes()),
            date,
        );
        assert_eq!(result, Ok(text), "seed={case}");
    }
    check_property("BD-122.04", "replay-order", seed, start);
}

// Each planted report is re-hashed after mutation. A consumer that only
// compared digests, without redoing the audit, would accept every one.
fn lineage_arm(stage: &str, case: &str, planted: bool) {
    use fchem_packs::manifest::MvcManifest;
    use std::fs;
    let start = Instant::now();
    let date = fchem_packs::rights::Date::parse("2026-12-10").unwrap();
    let corpus = audit_partition("1380");
    let (events, clusters) = match case {
        "PD-547" => (2, 1),
        "kill-ignored" => (13, 13),
        "row-inflation" => (3, 3),
        _ => panic!("unregistered fixture {case}"),
    };
    let dir = build_audit(&corpus, events, 12206, false, case == "PD-547");
    let mut rows = events;
    if case == "row-inflation" {
        // Several different claims point to one occurrence. All must survive
        // as rows while contributing just one physical event and one block.
        let path = dir.join("manifest.tsv");
        let mut manifest = MvcManifest::decode(&fs::read_to_string(&path).unwrap()).unwrap();
        let mut frame = fs::read_to_string(dir.join("frame.tsv")).unwrap();
        let first = frame
            .lines()
            .find(|l| l.starts_with("member\t"))
            .unwrap()
            .to_string();
        for i in 0..12 {
            let mut copy = manifest.rows()[0].clone();
            let key = format!("copy-{i}");
            frame.push_str(&first.replace(&copy.claim_id, &key));
            frame.push('\n');
            copy.claim_id = key;
            manifest.push(copy).unwrap();
            rows += 1;
        }
        fs::write(path, manifest.encode()).unwrap();
        fs::write(dir.join("frame.tsv"), frame).unwrap();
    }
    let text = audit::run(&corpus.root, &dir, date).unwrap();
    let expected =
        format!("rows\t{rows}\toccurrences\t{events}\tevents\t{events}\tclusters\t{clusters}\t");
    assert!(
        text.contains(&expected),
        "{case} expected {expected}, got {text}"
    );
    assert!(
        text.contains("MEASURED-MISS\tCriterionNotMet\tInconclusive\tShelve\tno promotion target"),
        "{case} {text}"
    );
    let offered = if planted {
        let forged = if case == "kill-ignored" {
            let kill = text
                .lines()
                .find(|line| line.starts_with("KILL-DATA-01"))
                .unwrap();
            text.replace(
                kill,
                "KILL-DATA-01\tfamily-0\tNOT-FIRED\tCriterionMet\tInconclusive\tContinue\t-",
            )
        } else {
            text.replace(
                &format!("clusters\t{clusters}\t"),
                &format!("clusters\t{rows}\t"),
            )
        };
        assert_ne!(forged, text, "{MISSED} {stage}");
        fs::write(dir.join("audit.tsv"), &forged).unwrap();
        forged
    } else {
        text.clone()
    };
    let pin = *fs_blake3::hash_bytes(offered.as_bytes()).as_bytes();
    let result = audit::admit(&corpus.root, &dir, corpus.digest, Some(pin), date);
    let mut line = Line::check("BD-122.06", stage, start)
        .input("fixture", b3(include_bytes!("measurement_events.rs")))
        .input("report", support::b3_of(&pin))
        .input("seal", support::b3_of(&corpus.digest))
        .extra("rows", rows.to_string())
        .extra("events", events.to_string())
        .extra("clusters", clusters.to_string())
        .extra("planted", planted.to_string());
    if planted {
        let Err(e) = result else {
            panic!("{MISSED} {stage} clusters={clusters}, expected refusal, got {offered}");
        };
        assert_eq!(
            e.code(),
            Some("FCHEM-DATA-LINEAGE-AUDIT-MISSING"),
            "{stage} clusters={clusters} {e}"
        );
        line = line.refused(&e);
    } else {
        assert_eq!(
            result,
            Ok(text),
            "{stage} expected honest replay, clusters={clusters}"
        );
    }
    emit(&format!("{stage}.jsonl"), &[line.render()]);
}

#[test]
fn pd_547() {
    lineage_arm("PD-547", "PD-547", true);
}

#[test]
fn honest_shared_lineage() {
    lineage_arm("honest-shared-lineage", "PD-547", false);
}

#[test]
fn kill_ignored() {
    lineage_arm("kill-ignored", "kill-ignored", true);
}

#[test]
fn honest_kill() {
    lineage_arm("honest-kill", "kill-ignored", false);
}

#[test]
fn row_inflation() {
    lineage_arm("row-inflation", "row-inflation", true);
}

#[test]
fn honest_row_count() {
    lineage_arm("honest-row-count", "row-inflation", false);
}

fn mapped_audit(tier: &str) -> fchem_packs::seal::SealedCorpus {
    let c = audit_partition("1630");
    let dir = c.root.parent().unwrap().join("chemreg");
    let map = format!(
        "schema = \"fchem.licence-map.v1\"\nupstream = \"fixture\"\nupstream_rev = \"r\"\nmanifests = 1\n\
         distinct_strings = 1\ndefault_tier = \"T-QUARANTINE\"\n\n[[row]]\nlicence = \"CC-BY-4.0\"\npacks = 1\n\
         proposed_tier = \"{tier}\"\nconditions = \"fixture\"\nattributions = [\n\
         {{ curator = \"fixture-a\", date = \"2026-11-30\", rationale = \"test\" }},\n\
         {{ curator = \"fixture-b\", date = \"2026-11-30\", rationale = \"test\" }},\n]\n"
    );
    std::fs::write(dir.join("licence-map.toml"), map).unwrap();
    fchem_registry::ChemregSeal::scan(&dir)
        .unwrap()
        .write_seal_file()
        .unwrap();
    c
}

#[test]
fn compilation_exposure_holds_doubtful_datasets_before_use() {
    use std::fs;
    let start = Instant::now();
    let date = fchem_packs::rights::Date::parse("2026-12-10").unwrap();
    let corpus = audit_partition("1620");
    let quarantine = mapped_audit("T-QUARANTINE");
    let mut logs = Vec::new();
    for (kind, flag) in [
        ("unknown", "unresolved"),
        ("missing-upstream", "unresolved"),
        ("TraPPE", "TraPPE"),
        ("PI1070", "PI1070"),
        ("mapped-quarantine", "CC-BY-compilation"),
        ("cleared", "CC-BY-compilation"),
    ] {
        let c = if kind == "mapped-quarantine" {
            &quarantine
        } else {
            &corpus
        };
        let dir = build_audit(c, 2, 12205, false, kind != "missing-upstream");
        let path = dir.join("lineage.tsv");
        let input = fs::read_to_string(&path).unwrap();
        if kind == "missing-upstream" {
            use fchem_packs::manifest::{MvcManifest, TargetClass};
            let path = dir.join("manifest.tsv");
            let original = MvcManifest::decode(&fs::read_to_string(&path).unwrap()).unwrap();
            let mut rewritten = MvcManifest::new();
            for mut row in original.rows().iter().cloned() {
                row.target = TargetClass::SecondaryCompilation;
                rewritten.push(row).unwrap();
            }
            fs::write(path, rewritten.encode()).unwrap();
        } else {
            assert!(input.starts_with(&format!(
                "md\tfamily-0\t{}\nterms\t{}\tordinary",
                record("md-only", 10.).event.id().display(),
                work("shared-original").id().display()
            )));
        }
        if matches!(kind, "unknown" | "TraPPE" | "PI1070") {
            fs::write(
                &path,
                input.replacen("\tordinary\t", &format!("\t{kind}\t"), 1),
            )
            .unwrap();
        }
        let report = audit::run(&c.root, &dir, date).unwrap();
        let dataset = report.lines().find(|l| l.starts_with("dataset\t")).unwrap();
        let tier = if kind == "cleared" {
            "T-OPEN"
        } else {
            "T-QUARANTINE"
        };
        assert!(
            dataset.contains(flag) && dataset.contains("CC-BY-compilation"),
            "{kind} {report}"
        );
        assert_eq!(dataset.split('\t').nth(2), Some(tier), "{kind} {report}");
        let replay = audit::admit(
            &c.root,
            &dir,
            c.digest,
            Some(*fs_blake3::hash_bytes(report.as_bytes()).as_bytes()),
            date,
        );
        if kind == "cleared" {
            assert_eq!(replay.as_deref().unwrap(), report);
        } else {
            assert_eq!(
                replay.unwrap_err().rule,
                fchem_packs::Rule::QuarantinePlacement
            );
        }
        logs.push(
            Line::check("BD-122.05", kind, start)
                .input("fixture", b3(include_bytes!("measurement_events.rs")))
                .input("audit", b3(report.as_bytes()))
                .input("terms", b3(&fs::read(&path).unwrap()))
                .input(
                    "map",
                    b3(
                        &fs::read(c.root.parent().unwrap().join("chemreg/licence-map.toml"))
                            .unwrap(),
                    ),
                )
                .extra("dataset", support::json_str(dataset))
                .render(),
        );
    }
    emit("bd122_05_exposure.jsonl", &logs);
}

#[test]
fn seeded_graph_and_tier_map_never_promote_a_dataset() {
    let start = Instant::now();
    let seed = master_seed(12205);
    let date = fchem_packs::rights::Date::parse("2026-12-10").unwrap();
    let maps = ["T-OPEN", "T-FACTS", "T-QUARANTINE"].map(|tier| (tier, mapped_audit(tier)));
    for i in 0..CASES {
        let case = case_seed(seed, i);
        let mut rng = Rng::new(case);
        let (tier, c) = &maps[rng.index(maps.len())];
        let dir = build_audit(c, 2 + rng.index(6), case, false, rng.chance(65));
        let path = dir.join("lineage.tsv");
        let denied = rng.chance(50);
        if denied {
            let text = std::fs::read_to_string(&path).unwrap();
            let changed = if rng.chance(50) {
                text.replacen("CC-BY-4.0", "unmapped", 1)
            } else {
                let mut missed = false;
                text.lines()
                    .filter(|l| {
                        let omit = !missed && l.starts_with("terms\t");
                        missed |= omit;
                        !omit
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            std::fs::write(&path, changed).unwrap();
        }
        let report = audit::run(&c.root, &dir, date)
            .unwrap_or_else(|e| panic!("seed={case} map={tier} {e}"));
        let line = report.lines().find(|l| l.starts_with("dataset\t")).unwrap();
        let expected = if *tier == "T-OPEN" && !denied {
            "T-OPEN"
        } else {
            "T-QUARANTINE"
        };
        assert!(
            line.contains(&format!("\t{expected}\tmapped\t{tier}\t")),
            "seed={case} {report}"
        );
    }
    check_property("BD-122.05", "tier-monotonicity", seed, start);
}

fn blind_reading(curator: &str) -> curation::TwoKeyExtraction {
    use fchem_packs::{licence::LicenseTier, manifest::TargetClass, rights::CuratorId};
    let original = record("blind-fixture", 5.0);
    curation::TwoKeyExtraction {
        source: *fs_blake3::hash_bytes(b"synthetic publication").as_bytes(),
        tier: LicenseTier::AttributedFactsBounded,
        publication: original.extraction.publication,
        locator: original.extraction.locator,
        curator: CuratorId::new(curator).unwrap(),
        kind: curation::Curator::Human,
        blind: true,
        event: original.event,
        value: original.value,
        unit: original.extraction.unit,
        axes: "x=time,y=T".into(),
        uncertainty: None,
        reading: curation::ReadingKind::Table,
        equation: "Tg = midpoint(step)".into(),
        target: TargetClass::IndependentEndpoint,
    }
}

#[test]
fn two_blind_readers_bind_one_source_and_two_occurrences() {
    use curation::{Curator, Pair, TwoKeyExtraction};
    let start = Instant::now();
    let mut a = blind_reading("reader-a");
    let mut b = blind_reading("reader-b");
    let good = a.encode().unwrap();
    assert_eq!(TwoKeyExtraction::parse(&good).unwrap(), a);
    let fields: Vec<_> = good.split('\t').collect();
    for i in [1, 2, 3, 4, 5, 6, 8, 9, 10, 11, 12, 13, 17, 18] {
        let mut broken = fields.clone();
        broken[i] = "";
        assert!(
            TwoKeyExtraction::parse(&broken.join("\t")).is_err(),
            "empty field {i}"
        );
    }
    for damaged in [
        good.trim_end().to_owned(),
        good.replace("312000", "+312000"),
        good.repeat(2),
    ] {
        assert!(TwoKeyExtraction::parse(&damaged).is_err());
    }
    assert!(Pair::new(&a, &a).is_err());
    b.blind = false;
    assert!(Pair::new(&a, &b).is_err());
    b.blind = true;
    b.source = [0; 32];
    assert!(b.encode().is_err());
    b.source = [1; 32];
    assert!(Pair::new(&a, &b).is_err());
    b.source = a.source;
    a.kind = Curator::Agent {
        model_family: "family-a".into(),
    };
    assert!(!Pair::new(&a, &b).unwrap().same_model_family());
    b.kind = a.kind.clone();
    let pair = Pair::new(&a, &b).unwrap();
    assert!(pair.same_model_family());
    assert!(pair.transcriptions(b"unrelated").is_err());
    let source = b"synthetic publication";
    let rows = pair.transcriptions(source).unwrap();
    assert_eq!(
        rows,
        Pair::new(&b, &a).unwrap().transcriptions(source).unwrap()
    );
    assert_ne!(rows[0].occurrence().unwrap(), rows[1].occurrence().unwrap());
    assert_eq!(
        rows[0].extraction.two_key_record,
        rows[1].extraction.two_key_record
    );
    let census = Census::build(&[work("blind-fixture")], &rows, &[]).unwrap();
    assert_eq!(census.events().len(), 1);
    b.value += 1;
    let changed = Pair::new(&a, &b).unwrap().transcriptions(source).unwrap();
    assert_ne!(
        changed[0].occurrence().unwrap(),
        rows[0].occurrence().unwrap()
    );
    assert_eq!(changed[0].event.id(), rows[0].event.id());
    assert_ne!(changed[0].value, changed[1].value);
    let mut unpinned = rows[0].clone();
    unpinned.extraction.two_key_record = [0; 32];
    assert!(Census::build(&[work("blind-fixture")], &[unpinned], &[]).is_err());
    b.event = PhysicalMeasurementEvent::new(scan("blind-fixture", 10.0)).unwrap();
    assert!(Pair::new(&a, &b).unwrap().transcriptions(source).is_err());
    emit(
        "curator_pair.jsonl",
        &[Line::check("BD-121.01", "blind-pair", start)
            .input("record", b3(good.as_bytes()))
            .render()],
    );
}

#[test]
fn seeded_extraction_records_round_trip() {
    use curation::{Curator, TwoKeyExtraction};
    use fchem_packs::{licence::LicenseTier::*, manifest::TargetClass::*};
    let start = Instant::now();
    let seed = master_seed(12101);
    for case in 0..CASES {
        let s = case_seed(seed, case);
        let mut rng = Rng::new(s);
        let mut r = blind_reading(&format!("curator-{s}"));
        r.source = *fs_blake3::hash_bytes(&s.to_le_bytes()).as_bytes();
        r.locator = format!("Table {case} • row {}", rng.below(300));
        r.tier = [
            OpenRedistributable,
            AttributedFactsBounded,
            ShareAlikeIsolated,
            QuarantinedNoRedistribute,
        ][rng.index(4)];
        if rng.chance(50) {
            r.kind = Curator::Agent {
                model_family: format!("m{}", rng.below(10)),
            };
        }
        r.blind = rng.chance(80);
        let mut fields = scan(
            &format!("root-{s}"),
            f64::from(u32::try_from(rng.below(100)).unwrap()),
        );
        fields.replicate = case;
        fields
            .conditions
            .insert("humidity".into(), reading(0.3, "1"));
        fields
            .conditions
            .insert("temperature".into(), reading(298.0, "K"));
        r.event = PhysicalMeasurementEvent::new(fields).unwrap();
        r.publication = r.event.lineage();
        r.value = i128::from(rng.next_u64()) - i128::from(i64::MAX);
        r.unit = ["K", "mK"][rng.index(2)].into();
        r.axes = ["x=time,y=T", "x=T,y=time"][rng.index(2)].into();
        r.uncertainty = rng.chance(50).then(|| u128::from(rng.below(50)));
        r.equation = format!("T = reading({case})");
        r.target = [
            IndependentEndpoint,
            IndirectUnderModel {
                equation: r.equation.clone(),
                assumptions: "calibrated".into(),
            },
            FittedParameter,
            SecondaryCompilation,
        ][rng.index(4)]
        .clone();
        let encoded = r.encode().unwrap_or_else(|e| panic!("seed={s} {r:?}: {e}"));
        let copy =
            TwoKeyExtraction::parse(&encoded).unwrap_or_else(|e| panic!("seed={s} {r:?}: {e}"));
        assert_eq!(r, copy, "case={case} seed={s}");
        assert_eq!(encoded, copy.encode().unwrap(), "case={case} seed={s}");
    }
    check_property("BD-121.01", "extraction-round-trip", seed, start);
}

#[test]
fn only_figures_require_both_digitization_errors() {
    use curation::{DigitizationBound, ReadingKind::Figure, TwoKeyExtraction};
    let start = Instant::now();
    let mut r = blind_reading("reader");
    let table = r.encode().unwrap();
    r.reading = Figure(DigitizationBound { pixel: 2, axis: 3 });
    let figure = r.encode().unwrap();
    for damaged in [
        table.replace("table\t-\t-", "table\t2\t3"),
        figure.replace("figure\t2\t3", "figure\t-\t3"),
        figure.replace("figure\t2\t3", "figure\t2\t-"),
        figure.replace("figure\t2\t3", "figure\t-1\t3"),
    ] {
        assert!(TwoKeyExtraction::parse(&damaged).is_err(), "{damaged}");
    }
    r.reading = Figure(DigitizationBound {
        pixel: u128::MAX,
        axis: 1,
    });
    assert!(r.encode().is_err());
    emit(
        "figure-errors.jsonl",
        &[Line::check("BD-121.02", "figure-only", start)
            .input("figure", b3(figure.as_bytes()))
            .input("table", b3(table.as_bytes()))
            .render()],
    );
}

#[test]
fn seeded_figure_errors_never_change_measurement_uncertainty() {
    use curation::{DigitizationBound, Pair, ReadingKind::Figure, TwoKeyExtraction};
    let start = Instant::now();
    let seed = master_seed(12102);
    // Vary a signed reading, pixel and axis radii, and the source declaration independently.
    for case in 0..CASES {
        let s = case_seed(seed, case);
        let mut rng = Rng::new(s);
        let mut r = blind_reading("a");
        r.value = i128::from(rng.next_u64()) - i128::from(i64::MAX);
        let pixel = u128::from(rng.next_u64());
        let axis = u128::from(rng.next_u64());
        r.reading = Figure(DigitizationBound { pixel, axis });
        let mut peer = blind_reading("b");
        peer.reading = r.reading;
        for stated in [None, Some(0), Some(u128::from(rng.next_u64()))] {
            r.uncertainty = stated;
            let row = r.encode().unwrap_or_else(|e| panic!("seed={s} {r:?} {e}"));
            let copy =
                TwoKeyExtraction::parse(&row).unwrap_or_else(|e| panic!("seed={s} {r:?} {e}"));
            assert_eq!(copy, r, "seed={s}");
            assert_eq!(
                row.split('\t').nth(13).unwrap(),
                stated.map_or("Unstated".into(), |x| x.to_string()),
                "seed={s} {r:?}"
            );
            let rows = Pair::new(&copy, &peer)
                .and_then(|pair| pair.transcriptions(b"synthetic publication"))
                .unwrap_or_else(|e| panic!("seed={s} {r:?} {e}"));
            assert_eq!(
                rows[0].extraction.digitization_radius,
                pixel + axis,
                "seed={s} {r:?}"
            );
        }
    }
    check_property("BD-121.02", "separate-digitization", seed, start);
}

#[test]
fn compare_declarations_and_preserve_the_actual_disagreement() {
    use curation::{DigitizationBound, Pair, ReadingKind::Figure, TwoKeyExtraction};
    let mut lines = vec![];
    let mut check = |name, a: &TwoKeyExtraction, b: &TwoKeyExtraction, expected: &[&str]| {
        let start = Instant::now();
        let pair = Pair::new(a, b).unwrap();
        let diff = pair.diff().unwrap();
        assert_eq!(diff.flags(), expected, "{name}: {a:?} {b:?}");
        let json = diff.encode();
        assert_eq!(pair.diff().unwrap().encode(), json);
        assert_eq!(Pair::new(b, a).unwrap().diff().unwrap(), diff);
        lines.push(
            Line::check("BD-121.03", name, start)
                .input("first", b3(a.encode().unwrap().as_bytes()))
                .input("second", b3(b.encode().unwrap().as_bytes()))
                .extra("flags", format!("{:?}", diff.flags()))
                .render(),
        );
        diff
    };
    let mut a = blind_reading("a");
    let mut b = blind_reading("b");
    check("both-unstated", &a, &b, &["uncertainty"]);
    a.uncertainty = Some(0);
    check("one-unstated", &a, &b, &["uncertainty"]);
    b.uncertainty = Some(1);
    check("different-uncertainty", &a, &b, &["uncertainty"]);
    b.uncertainty = a.uncertainty;
    assert_eq!(check("exact", &a, &b, &[]).encode(), "{\"flags\":[]}\n");
    for (stage, first, second) in [
        ("prefix", "K", "mK"),
        ("pressure", "kPa", "MPa"),
        ("offset", "°C", "K"),
        ("dimension", "K", "Pa"),
        ("unknown", "fictitious", "fictitious"),
    ] {
        let (mut x, mut y) = (a.clone(), b.clone());
        x.unit = first.into();
        y.unit = second.into();
        check(stage, &x, &y, &["unit"]);
        assert!(
            Pair::new(&x, &y)
                .unwrap()
                .transcriptions(b"synthetic publication")
                .is_err()
        );
    }
    let mut changed = b.clone();
    changed.event = PhysicalMeasurementEvent::new(scan("blind-fixture", 3.0)).unwrap();
    check("heating-rate", &a, &changed, &["conditions"]);
    changed.axes = "x=T,y=time".into();
    changed.uncertainty = None;
    check(
        "multiple",
        &a,
        &changed,
        &["axes", "conditions", "uncertainty"],
    );
    let mut swapped = b.clone();
    swapped.axes = changed.axes;
    check("axes", &a, &swapped, &["axes"]);
    b.value *= 10;
    check("decimal-shift", &a, &b, &["value"]);
    a.reading = Figure(DigitizationBound { pixel: 3, axis: 2 });
    b.reading = Figure(DigitizationBound { pixel: 1, axis: 2 });
    a.uncertainty = Some(1000);
    b.uncertainty = a.uncertainty;
    b.value = a.value + 8;
    assert!(check("touching", &a, &b, &[]).disagreement.is_none());
    b.value += 1;
    let rejected = check("disjoint", &a, &b, &["value"]).disagreement.unwrap();
    let rows = Pair::new(&a, &b)
        .unwrap()
        .transcriptions(b"synthetic publication")
        .unwrap();
    let census = Census::build(&[work("blind-fixture")], &rows, &[]).unwrap();
    assert_eq!(census.disagreements(), &[rejected]);
    assert_eq!(census.occurrences().len(), 2);
    emit("field-comparison.jsonl", &lines);
}

#[test]
fn seeded_curator_swap_and_consistent_unit_rescale_preserve_flags() {
    use curation::{DigitizationBound, Pair, ReadingKind::Figure};
    // Independently plant value, unit, axes, conditions and uncertainty defects.
    // Rescale both readings in exact integer ticks, including every radius.
    for (default, name) in [(12103, "curator-swap"), (12104, "unit-rescale")] {
        let start = Instant::now();
        let seed = master_seed(default);
        for case in 0..CASES {
            let s = case_seed(seed, case);
            let mut rng = Rng::new(s);
            let (mut a, mut b) = (blind_reading("a"), blind_reading("b"));
            a.unit = "K".into();
            b.unit = if default == 12103 && rng.chance(25) {
                "mK"
            } else {
                "K"
            }
            .into();
            a.value = i128::from(rng.below(1000)) - 500;
            b.value = a.value + i128::from(rng.below(10));
            a.uncertainty = rng.chance(80).then(|| u128::from(rng.below(50)));
            b.uncertainty = if rng.chance(25) { None } else { a.uncertainty };
            if rng.chance(30) {
                b.axes = "x=T,y=time".into();
            }
            if rng.chance(25) {
                b.event = PhysicalMeasurementEvent::new(scan("blind-fixture", 4.0)).unwrap();
            }
            if rng.chance(60) {
                for r in [&mut a, &mut b] {
                    r.reading = Figure(DigitizationBound {
                        pixel: rng.below(4).into(),
                        axis: rng.below(3).into(),
                    });
                }
            }
            let diff = |x: &curation::TwoKeyExtraction, y: &curation::TwoKeyExtraction| {
                Pair::new(x, y)
                    .and_then(|p| p.diff())
                    .unwrap_or_else(|e| panic!("seed={s} {x:?} {y:?} {e}"))
            };
            let before = diff(&a, &b);
            if default == 12103 {
                assert_eq!(diff(&b, &a), before, "seed={s} {a:?} {b:?}");
            } else {
                for r in [&mut a, &mut b] {
                    r.unit = "mK".into();
                    r.value *= 1000;
                    r.uncertainty = r.uncertainty.map(|n| n * 1000);
                    if let Figure(d) = &mut r.reading {
                        d.pixel *= 1000;
                        d.axis *= 1000;
                    }
                }
                let after = diff(&a, &b);
                assert_eq!(after.encode(), before.encode(), "seed={s} {a:?} {b:?}");
                assert_eq!(
                    after.disagreement.is_some(),
                    before.disagreement.is_some(),
                    "seed={s} {a:?} {b:?}"
                );
            }
        }
        check_property("BD-121.03", name, seed, start);
    }
}

fn reviewed_values(row: u64, delta: i128, radius: Option<u128>) -> [curation::TwoKeyExtraction; 2] {
    let mut pair = [blind_reading("a"), blind_reading("b")];
    for reading in &mut pair {
        reading.locator = format!("Table 1, row {row}");
        reading.uncertainty = radius;
    }
    pair[1].value += delta;
    pair
}

fn choose_value(chosen: &str) -> std::collections::BTreeMap<String, curation::Resolution> {
    use fchem_packs::rights::CuratorId;
    [(
        "value".into(),
        curation::Resolution {
            resolver: CuratorId::new("third").unwrap(),
            chosen: CuratorId::new(chosen).unwrap(),
            reason: "Checked against original table".into(),
        },
    )]
    .into()
}

#[test]
fn source_review_preserves_fields_and_drops_unbounded_conflicts() {
    use curation::{Agreement, Pair, SourceReview};
    let source = b"synthetic publication";
    let mut lines = vec![];
    for (name, distance, stated, decide, drop) in [
        ("unresolved", 1, Some(3), false, true),
        ("within", 2, Some(3), true, false),
        ("equal", 3, Some(3), true, false),
        ("beyond", 4, Some(3), true, true),
        ("unstated", 1, None, true, true),
    ] {
        let start = Instant::now();
        let [a, b] = reviewed_values(1, distance, stated);
        let first = a.encode().unwrap();
        let second = b.encode().unwrap();
        let mut choices = if decide {
            choose_value("a")
        } else {
            Default::default()
        };
        if stated.is_none() {
            choices.insert("uncertainty".into(), choices["value"].clone());
        }
        let review =
            SourceReview::assess(source, [(Pair::new(&a, &b).unwrap(), choices.clone())]).unwrap();
        assert_eq!(review.drop_candidate, drop, "{name} {review:?}");
        let record = review.records.values().next().unwrap();
        assert_eq!(record.unresolved, !decide);
        assert_eq!(
            record.comparison,
            stated.map(|u| (distance.unsigned_abs(), u))
        );
        assert_eq!(record.resolutions, choices);
        assert_eq!(record.originals[0].encode().unwrap(), first);
        assert_eq!(record.originals[1].encode().unwrap(), second);
        lines.push(
            Line::check("BD-121.04", name, start)
                .input("first", b3(first.as_bytes()))
                .input("second", b3(second.as_bytes()))
                .input("choices", b3(format!("{choices:?}").as_bytes()))
                .extra("drop-candidate", drop.to_string())
                .render(),
        );
    }
    let [a, b] = reviewed_values(1, 0, Some(1));
    let [c, d] = reviewed_values(2, 1, Some(1));
    let [e, f] = reviewed_values(3, 2, Some(1));
    let case = || Pair::new(&c, &d).unwrap();
    let review = SourceReview::assess(
        source,
        [
            (Pair::new(&a, &b).unwrap(), Default::default()),
            (case(), choose_value("a")),
            (Pair::new(&e, &f).unwrap(), Default::default()),
        ],
    )
    .unwrap();
    // Nine fields, three pairs. The second row credits only the chosen reader
    // for value, the third credits neither.
    assert_eq!(
        review.rates[&a.curator],
        Agreement {
            agreed: 26,
            compared: 27
        }
    );
    assert_eq!(
        review.rates[&b.curator],
        Agreement {
            agreed: 25,
            compared: 27
        }
    );
    assert!(review.drop_candidate);
    let mut self_review = choose_value("a");
    self_review.get_mut("value").unwrap().resolver = a.curator.clone();
    let mut blank = choose_value("a");
    blank.get_mut("value").unwrap().reason.clear();
    for bad in [self_review, blank, choose_value("stranger")] {
        assert!(SourceReview::assess(source, [(case(), bad)]).is_err());
    }
    assert!(
        SourceReview::assess(source, [(Pair::new(&a, &b).unwrap(), choose_value("b"))]).is_err()
    );
    assert!(SourceReview::assess(b"changed", [(case(), choose_value("a"))]).is_err());
    assert!(
        SourceReview::assess(
            source,
            [(case(), choose_value("a")), (case(), choose_value("b"))]
        )
        .is_err()
    );
    assert!(SourceReview::assess(source, []).is_err());
    emit("source-review.jsonl", &lines);
}

#[test]
fn seeded_source_review_is_order_independent() {
    use curation::{Pair, SourceReview};
    let seed = master_seed(12105);
    let start = Instant::now();
    for case in 0..CASES {
        let s = case_seed(seed, case);
        let mut rng = Rng::new(s);
        // Generate a source with 2–6 independent third-reader decisions.
        let rows: Vec<_> = (0..2 + rng.below(5))
            .map(|i| {
                (
                    reviewed_values(i, i128::from(1 + rng.below(4)), Some(rng.below(5).into())),
                    choose_value(if rng.chance(50) { "a" } else { "b" }),
                )
            })
            .collect();
        let assess = |order: &[usize]| {
            SourceReview::assess(
                b"synthetic publication",
                order.iter().map(|&i| {
                    let ([a, b], decisions) = &rows[i];
                    (Pair::new(a, b).unwrap(), decisions.clone())
                }),
            )
            .unwrap_or_else(|e| panic!("seed={s} {rows:?} {e}"))
        };
        let mut order: Vec<_> = (0..rows.len()).collect();
        let before = assess(&order);
        rng.shuffle(&mut order);
        assert_eq!(assess(&order), before, "seed={s}");
    }
    check_property("BD-121.04", "source-review-order", seed, start);
}

fn run_diff_pair(
    first: &curation::TwoKeyExtraction,
    second: &curation::TwoKeyExtraction,
    flags: &[&str],
) -> String {
    let dir = support::scratch("two-readers");
    let (a, b) = (first.encode().unwrap(), second.encode().unwrap());
    std::fs::write(dir.join("a"), &a).unwrap();
    std::fs::write(dir.join("b"), &b).unwrap();
    let compare = || {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_fchem-pack"))
            .current_dir(&dir)
            .args(["diff", "a", "b"])
            .output()
            .unwrap();
        let doc = String::from_utf8(out.stdout).unwrap();
        let event = String::from_utf8(out.stderr).unwrap();
        if !flags.is_empty() && out.status.success() {
            panic!(
                "{MISSED}: {flags:?} {} {} {a} {b} {doc} {event}",
                b3(a.as_bytes()),
                b3(b.as_bytes())
            );
        }
        assert_eq!(
            out.status.code(),
            Some(i32::from(!flags.is_empty())),
            "{a} {b} {flags:?} {doc} {event}"
        );
        let expected = format!("{{\"flags\":{flags:?}}}\n");
        assert_eq!(doc, expected, "{a} {b} {event}");
        assert_eq!(event.lines().count(), 1);
        assert!(event.contains(&format!(
            "\"first\":\"{}\",\"second\":\"{}\"",
            b3(a.as_bytes()),
            b3(b.as_bytes())
        )));
        assert!(event.contains(&format!("\"flags\":{flags:?}")));
        assert!(event.contains(if flags.is_empty() {
            "\"outcome\":\"PASS\""
        } else {
            "\"outcome\":\"FAIL\""
        }));
        assert!(!event.contains("reader-") && !event.contains(&first.locator));
        (doc, event)
    };
    let (doc, event) = compare();
    let (replay, second_event) = compare();
    assert_eq!(doc, replay);
    let stable = |line: &str| {
        let (_, rest) = line.split_once("\"bead\":").unwrap();
        let (head, end) = rest.split_once("\"elapsed_ms\":").unwrap();
        format!("{head}{}", end.split_once(',').unwrap().1)
    };
    assert_eq!(stable(&event), stable(&second_event));
    assert_eq!(std::fs::read_to_string(dir.join("a")).unwrap(), a);
    assert_eq!(std::fs::read_to_string(dir.join("b")).unwrap(), b);
    event.trim_end().to_owned()
}

#[test]
fn diff_cli_compares_real_files_and_rejects_input_errors() {
    let [a, b] = reviewed_values(1, 0, Some(0));
    let mut lines = vec![run_diff_pair(&a, &b, &[])];
    for flag in ["unit", "value", "axes", "uncertainty"] {
        let mut bad = b.clone();
        match flag {
            "unit" => bad.unit = "K".into(),
            "value" => bad.value *= 10,
            "axes" => bad.axes = "x=T,y=time".into(),
            _ => bad.uncertainty = None,
        }
        lines.push(run_diff_pair(&a, &bad, &[flag]));
    }
    let dir = support::scratch("diff-errors");
    std::fs::write(dir.join("good"), a.encode().unwrap()).unwrap();
    std::fs::write(dir.join("bad"), "noncanonical").unwrap();
    for args in [
        vec![],
        vec!["good"],
        vec!["good", "missing"],
        vec!["good", "bad"],
        vec!["good", "good"],
        vec!["--unknown"],
    ] {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_fchem-pack"))
            .current_dir(&dir)
            .arg("diff")
            .args(&args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?} {out:?}");
        assert!(out.stdout.is_empty());
        let message = String::from_utf8(out.stderr).unwrap();
        assert!(message.contains("usage:"));
        if args.len() == 2 {
            assert!(message.contains(args[1]));
        }
    }
    emit("diff-cli.jsonl", &lines);
}

// G-DATA-14. These are synthetic, signed source ticks. Each planted pair has
// an otherwise identical clean control. The fifth arm uses independent rows.
fn run_curation_arm(arm: &str, row: u64, defect: Option<&'static str>) {
    let mut lines = vec![];
    for i in 0..3 {
        let [mut a, mut b] = reviewed_values(row + i, 0, Some(i.into()));
        a.value = [-301, 12, 888][i as usize];
        b.value = a.value;
        if i == 1 {
            a.reading =
                curation::ReadingKind::Figure(curation::DigitizationBound { pixel: 2, axis: 1 });
            b.reading = a.reading;
        }
        for flag in [None].into_iter().chain(defect.map(Some)) {
            let start = Instant::now();
            match flag {
                Some("unit") => b.unit = "K".into(),
                Some("value") => b.value *= 10,
                Some("axes") => b.axes = "x=T,y=time".into(),
                Some("uncertainty") => b.uncertainty = None,
                None => {}
                _ => panic!("unknown planted class {arm}"),
            }
            let kind = if flag.is_some() { "planted" } else { "honest" };
            let event = run_diff_pair(&a, &b, flag.as_slice());
            lines.push(
                Line::check("BD-121.06", format!("G-DATA-14/{arm}/{i}/{kind}"), start)
                    .input("first", b3(a.encode().unwrap().as_bytes()))
                    .input("second", b3(b.encode().unwrap().as_bytes()))
                    .extra("flags", format!("{:?}", flag.as_slice()))
                    .extra("cli_event", event)
                    .render(),
            );
        }
    }
    emit(&format!("g-data-14-{arm}.jsonl"), &lines);
}

#[test]
fn unit_swap() {
    run_curation_arm("unit", 10, Some("unit"));
}

#[test]
fn decimal_shift() {
    run_curation_arm("decimal-shift", 20, Some("value"));
}

#[test]
fn swapped_axes() {
    run_curation_arm("swapped-axes", 30, Some("axes"));
}

#[test]
fn missing_uncertainty() {
    run_curation_arm("missing-uncertainty", 40, Some("uncertainty"));
}

#[test]
fn honest_agreeing_pair() {
    run_curation_arm("agreeing-pair", 50, None);
}
