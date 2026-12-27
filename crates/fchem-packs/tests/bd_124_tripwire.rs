//! BD-124.01 & BD-124.02: G-DATA-18 Month-4 tripwire counter (`PM-3`, `PM-6`), fail-closed audit
//! and licence filtering, R1P-095 matched-formulation-pair rules, 1,000-case reprint property,
//! §54.0 rule 3 & rule 7 dispositions (`KILL-DATA-03` + `KILL-WEDGE-09` as one event, `RISK-06`),
//! and 1,000-case random-count disposition property.

#![forbid(unsafe_code)]

mod support;

use fchem_packs::emit::{emit, material_tsv, place};
use fchem_packs::identity::curation::{Curator, Pair, ReadingKind, TwoKeyExtraction};
use fchem_packs::identity::{
    EventFields, ExposureHistoryId, PhysicalMeasurementEvent, Reading, SourceF64, SourceWork,
    Specimen, SpecimenId, WorkType,
};
use fchem_packs::licence::LicenseTier;
use fchem_packs::licence::map::LicenceMap;
use fchem_packs::lint::Registry;
use fchem_packs::manifest::tripwire::{
    AuditStatus, CONTACT_KEYS, CurationStatus, ESTIMATED_CEILING_STATEMENT, FormulationItem,
    ItemOrigin, KillFireKind, PcmBenchmarkItem, PortfolioAction, RECORDS_DIR, ScientificConclusion,
    TestDisposition, TripwireCounts, TripwireManifest, UnmeasuredReason, count_tripwire,
    evaluate_tripwire, validate_tripwire_evaluation,
};
use fchem_packs::manifest::{MvcManifest, MvcRow, TargetClass, TypedRoot, UncertaintyStatus};
use fchem_packs::pack::PackId;
use fchem_packs::rights::{CuratorId, narrower_tier};
use fchem_packs::seal::{Partition, SealedCorpus};
use std::path::Path;
use std::time::Instant;
use support::{Line, Rng, Scalar, b3, measured, request, scratch, tsv, workspace};

const SEED_BD_124_01: u64 = 0xBD12_4001_2026_1220;
const SEED_BD_124_02: u64 = 0xBD12_4002_2026_1220;
const PROP_CASES: usize = 1_000;

fn admitted_pcm(id: &str, event: &str) -> PcmBenchmarkItem {
    PcmBenchmarkItem {
        item_id: id.to_owned(),
        pack_id: PackId::parse(&format!("fchem-pcm-{id}")).unwrap(),
        measurement_event_id: event.to_owned(),
        tier: LicenseTier::AttributedFactsBounded,
        origin: ItemOrigin::Measured,
        curation: CurationStatus::AdmittedTwoKey {
            resolution_id: format!("res-{id}"),
        },
        audit: AuditStatus::Audited {
            target_class: TargetClass::IndependentEndpoint,
            dependence_group: format!("grp-{event}"),
        },
        has_dsc: true,
        has_contact_or_effusivity: true,
    }
}

fn admitted_form(
    id: &str,
    formulation: &str,
    event: &str,
    family: &str,
    protocol: &str,
) -> FormulationItem {
    FormulationItem {
        item_id: id.to_owned(),
        formulation_id: formulation.to_owned(),
        pack_id: PackId::parse(&format!("fchem-{family}-{id}")).unwrap(),
        measurement_event_id: event.to_owned(),
        polymer_family: family.to_owned(),
        protocol_key: protocol.to_owned(),
        tier: LicenseTier::AttributedFactsBounded,
        origin: ItemOrigin::Measured,
        curation: CurationStatus::AdmittedTwoKey {
            resolution_id: format!("res-{id}"),
        },
        audit: AuditStatus::Audited {
            target_class: TargetClass::IndependentEndpoint,
            dependence_group: format!("grp-{event}"),
        },
        uncertainty: UncertaintyStatus::Stated,
    }
}

#[test]
fn bd_124_01_manifest_decode_rejects_malformed_cells_and_injected_rows() {
    let mut valid = TripwireManifest::new("clean");
    valid
        .formulations
        .push(admitted_form("f1", "PU-A", "ev-1", "pu", "DMA"));
    let mut unaud = admitted_form("f2", "PU-B", "ev-2", "pu", "DMA");
    unaud.audit = AuditStatus::Unaudited;
    valid.formulations.push(unaud);
    let enc = valid.encode();
    assert_eq!(TripwireManifest::decode(&enc).unwrap(), valid);

    for (case, from, to) in [
        ("empty-resolution", "\tadmitted:res-f1\t", "\tadmitted:\t"),
        ("blank-group", "\tgrp-ev-1\t", "\t \t"),
        (
            "wrong-family",
            "\tfchem-pu-f1\tev-1\tpu\t",
            "\tfchem-pu-f1\tev-1\tpe\t",
        ),
        ("tab-in-name", "name\tclean\n", "name\tclean\textra\n"),
        (
            "unaudited-meta",
            "\tunaudited\t-\t-\t-\t",
            "\tunaudited\t-\t-\tgrp-x\t",
        ),
    ] {
        let bad = enc.replacen(from, to, 1);
        assert_ne!(bad, enc, "{case}");
        assert!(TripwireManifest::decode(&bad).is_err(), "{case}");
    }

    let mut second = TripwireManifest::new("second");
    second
        .formulations
        .push(admitted_form("f0", "PU-Z", "ev-0", "pu", "DMA"));
    let row = second.encode().lines().nth(2).unwrap().to_owned();
    let mut forged = TripwireManifest::new(format!("clean\n{row}"));
    forged
        .formulations
        .push(admitted_form("f1", "PU-A", "ev-1", "pu", "DMA"));
    assert!(forged.try_encode().is_err());
    assert!(TripwireManifest::decode(&forged.encode()).is_err());
    assert!(forged.digest_b3().is_empty());
    let counts = count_tripwire(&forged);
    assert_eq!(counts.matched_formulation_pairs, 0);
    assert_eq!(counts.excluded[0].kind, "manifest");
    let blocked = evaluate_tripwire(Some(counts), UnmeasuredReason::NoManifest);
    assert!(blocked.counts.is_none());
    assert_eq!(
        blocked.kill_data_03.status.test_disposition,
        TestDisposition::OperationallyBlocked
    );
    validate_tripwire_evaluation(&blocked).unwrap();

    let mut benchmark = admitted_pcm("b", "pcm-ev");
    benchmark.pack_id = valid.formulations[0].pack_id.clone();
    valid.pcm_benchmarks.push(benchmark);
    assert!(valid.try_encode().is_err());

    valid.pcm_benchmarks.clear();
    valid.pcm_benchmarks.push(admitted_pcm("f1", "pcm-ev-1"));
    let shared_id_enc = valid.try_encode().unwrap();
    assert_eq!(TripwireManifest::decode(&shared_id_enc).unwrap(), valid);
    assert_eq!(count_tripwire(&valid).admitted_pcm_benchmarks, 1);

    let mut dup_pcm = valid.clone();
    dup_pcm.pcm_benchmarks.push(admitted_pcm("f1", "pcm-ev-2"));
    let pcm_row = shared_id_enc.lines().nth(2).unwrap();
    let wire_dup_pcm = shared_id_enc.replacen(
        pcm_row,
        &format!("{pcm_row}\n{}", pcm_row.replace("pcm-ev-1", "pcm-ev-2")),
        1,
    );

    let mut dup_form = valid;
    dup_form
        .formulations
        .push(admitted_form("f1", "PU-C", "ev-3", "pu", "DMA"));
    let wire_dup_form = shared_id_enc.replacen("formulation\tf2\t", "formulation\tf1\t", 1);

    for (case, manifest, wire) in [
        ("dup-pcm-id", dup_pcm, wire_dup_pcm),
        ("dup-form-id", dup_form, wire_dup_form),
    ] {
        assert_ne!(wire, shared_id_enc, "{case}");
        assert!(manifest.try_encode().is_err(), "{case}");
        assert!(manifest.digest_b3().is_empty(), "{case}");
        assert!(TripwireManifest::decode(&wire).is_err(), "{case}");
        let counts = count_tripwire(&manifest);
        assert_eq!(counts.admitted_pcm_benchmarks, 0, "{case}");
        assert_eq!(counts.matched_formulation_pairs, 0, "{case}");
        assert_eq!(counts.excluded[0].kind, "manifest", "{case}");
        let blocked = evaluate_tripwire(Some(counts), UnmeasuredReason::NoManifest);
        assert!(blocked.counts.is_none(), "{case}");
        assert_eq!(
            blocked.kill_data_03.status.test_disposition,
            TestDisposition::OperationallyBlocked,
            "{case}"
        );
        validate_tripwire_evaluation(&blocked).unwrap();
    }
}

#[test]
fn bd_124_01_unit_pcm_and_matched_formulation_counter_rules() {
    let started = Instant::now();

    // 1. 4 admitted benchmarks -> (a)=4 (<5 fails); 5 -> (a)=5 (passes).
    let mut m4 = TripwireManifest::new("four-pcm");
    for i in 1..=4 {
        m4.pcm_benchmarks
            .push(admitted_pcm(&format!("b{i}"), &format!("ev-{i}")));
    }
    // Add excluded items that MUST NOT increment count (a):
    // - lacking contact/effusivity
    let mut no_eff = admitted_pcm("noeff", "ev-noeff");
    no_eff.has_contact_or_effusivity = false;
    m4.pcm_benchmarks.push(no_eff);
    // - quarantined
    let mut quar = admitted_pcm("quar", "ev-quar");
    quar.tier = LicenseTier::QuarantinedNoRedistribute;
    m4.pcm_benchmarks.push(quar);
    // - duplicate reprint sharing ev-1
    m4.pcm_benchmarks.push(admitted_pcm("reprint1", "ev-1"));
    // - unaudited (§34.1 fail-closed)
    let mut unaud = admitted_pcm("unaud", "ev-unaud");
    unaud.audit = AuditStatus::Unaudited;
    m4.pcm_benchmarks.push(unaud);
    // - synthetic oracle (NL-01)
    let mut synth = admitted_pcm("synth", "ev-synth");
    synth.origin = ItemOrigin::SyntheticOracle;
    m4.pcm_benchmarks.push(synth);
    // - unadmitted (no two-key curation)
    let mut uncur = admitted_pcm("uncur", "ev-uncur");
    uncur.curation = CurationStatus::Unadmitted;
    m4.pcm_benchmarks.push(uncur);

    let c4 = count_tripwire(&m4);
    assert_eq!(c4.admitted_pcm_benchmarks, 4, "excluded={:?}", c4.excluded);
    assert_eq!(c4.matched_formulation_pairs, 0);

    let mut m5 = m4.clone();
    m5.pcm_benchmarks.push(admitted_pcm("b5", "ev-5"));
    let c5 = count_tripwire(&m5);
    assert_eq!(c5.admitted_pcm_benchmarks, 5);

    // 2. Canonical round-trip of TripwireManifest.
    let enc = m5.encode();
    let dec = TripwireManifest::decode(&enc).expect("manifest decode");
    assert_eq!(dec.encode(), enc);

    // 3. Matched formulation-level pair rules (R1P-095):
    // 0 -> 0; 1 valid pair (2 formulations, same family, same protocol, stated uncertainty) -> 1.
    let mut mp = TripwireManifest::new("matched-pairs");
    assert_eq!(count_tripwire(&mp).matched_formulation_pairs, 0);
    mp.formulations
        .push(admitted_form("f1", "PU-A", "fev-1", "pu", "PROT-DMA-01"));
    mp.formulations
        .push(admitted_form("f2", "PU-B", "fev-2", "pu", "PROT-DMA-01"));
    assert_eq!(count_tripwire(&mp).matched_formulation_pairs, 1);

    // Pair across two polymer families -> 0.
    let mut diff_fam = TripwireManifest::new("diff-fam");
    diff_fam
        .formulations
        .push(admitted_form("f1", "PU-A", "fev-1", "pu", "PROT-DMA-01"));
    diff_fam
        .formulations
        .push(admitted_form("f2", "PE-B", "fev-2", "pe", "PROT-DMA-01"));
    assert_eq!(count_tripwire(&diff_fam).matched_formulation_pairs, 0);

    // Pair under two protocol keys -> 0.
    let mut diff_proto = TripwireManifest::new("diff-proto");
    diff_proto
        .formulations
        .push(admitted_form("f1", "PU-A", "fev-1", "pu", "PROT-DMA-01"));
    diff_proto
        .formulations
        .push(admitted_form("f2", "PU-B", "fev-2", "pu", "PROT-DSC-01"));
    assert_eq!(count_tripwire(&diff_proto).matched_formulation_pairs, 0);

    // Member lacking stated uncertainty -> 0.
    let mut unstated = TripwireManifest::new("unstated");
    unstated
        .formulations
        .push(admitted_form("f1", "PU-A", "fev-1", "pu", "PROT-DMA-01"));
    let mut f2_u = admitted_form("f2", "PU-B", "fev-2", "pu", "PROT-DMA-01");
    f2_u.uncertainty = UncertaintyStatus::Unstated;
    unstated.formulations.push(f2_u);
    assert_eq!(count_tripwire(&unstated).matched_formulation_pairs, 0);

    // Member quarantined or unadmitted or unaudited -> 0.
    for defect in ["quarantined", "unadmitted", "unaudited"] {
        let mut bad = TripwireManifest::new(defect);
        bad.formulations
            .push(admitted_form("f1", "PU-A", "fev-1", "pu", "PROT-DMA-01"));
        let mut f2 = admitted_form("f2", "PU-B", "fev-2", "pu", "PROT-DMA-01");
        match defect {
            "quarantined" => f2.tier = LicenseTier::QuarantinedNoRedistribute,
            "unadmitted" => f2.curation = CurationStatus::Unadmitted,
            _ => f2.audit = AuditStatus::Unaudited,
        }
        bad.formulations.push(f2);
        assert_eq!(
            count_tripwire(&bad).matched_formulation_pairs,
            0,
            "defect {defect} must contribute zero matched pairs"
        );
    }

    let line = Line::check("BD-124.01", "tripwire-counter-unit", started)
        .input("manifest", c5.manifest_digest_b3)
        .extra("pcm_count", c5.admitted_pcm_benchmarks.to_string())
        .extra("matched_pairs", "1".to_owned())
        .render();
    assert!(line.contains("\"bead\":\"BD-124.01\""));
}

/// Every order of `items`.
fn orders<T: Clone>(items: &[T]) -> Vec<Vec<T>> {
    if items.is_empty() {
        return vec![Vec::new()];
    }
    let mut all = Vec::new();
    for i in 0..items.len() {
        let mut rest = items.to_vec();
        let first = rest.remove(i);
        for mut order in orders(&rest) {
            order.insert(0, first.clone());
            all.push(order);
        }
    }
    all
}

/// One event measures one specimen, so two labels on it name one formulation. No row order may turn that into a pair.
#[test]
fn bd_124_01_matched_pairs_do_not_depend_on_row_order() {
    let row = |id: &str, label: &str, event: &str| admitted_form(id, label, event, "pu", "DMA");
    for (rows, pairs) in [
        // B is A's first measurement again under another name.
        (
            vec![
                row("1", "A", "E1"),
                row("2", "B", "E1"),
                row("3", "A", "E2"),
            ],
            0,
        ),
        // C is B again; A and B are two formulations.
        (
            vec![
                row("1", "A", "E1"),
                row("2", "B", "E2"),
                row("3", "A", "E3"),
                row("4", "C", "E2"),
            ],
            1,
        ),
        // A-B and B-C share events, so all three are one formulation, and D is another.
        (
            vec![
                row("1", "A", "E1"),
                row("2", "B", "E1"),
                row("3", "B", "E2"),
                row("4", "C", "E2"),
                row("5", "D", "E3"),
            ],
            1,
        ),
    ] {
        let mut first = None;
        for order in orders(&rows) {
            let mut manifest = TripwireManifest::new("row-order");
            manifest.formulations = order;
            let counts = count_tripwire(&manifest);
            assert_eq!(counts.matched_formulation_pairs, pairs, "{manifest:?}");
            assert_eq!(first.get_or_insert_with(|| counts.clone()), &counts);
        }
    }
}

const SOURCE: &[u8] = b"synthetic publication for the month-4 scan";

/// A reading of `property` on `specimen` in the work `work`. Curators who read the same `ticks` agree.
fn blind_reading(
    curator: &str,
    work: &str,
    specimen: &str,
    property: &str,
    ticks: i128,
) -> TwoKeyExtraction {
    let work = SourceWork::new(WorkType::Publication, work, Vec::new()).unwrap();
    TwoKeyExtraction {
        source: *fs_blake3::hash_bytes(SOURCE).as_bytes(),
        tier: LicenseTier::OpenRedistributable,
        publication: work.id(),
        locator: "Table 1".to_owned(),
        curator: CuratorId::new(curator).unwrap(),
        kind: Curator::Human,
        blind: true,
        event: PhysicalMeasurementEvent::new(EventFields {
            specimen: Specimen::Label(specimen.to_owned()),
            property: property.to_owned(),
            method: "bench".to_owned(),
            conditions: [(
                "pressure".to_owned(),
                Reading {
                    value: SourceF64::new(101_325.0).unwrap(),
                    unit: "Pa".to_owned(),
                },
            )]
            .into(),
            history: None,
            replicate: 0,
            first_report: work.id(),
        })
        .unwrap(),
        value: ticks,
        unit: "K".to_owned(),
        axes: "row=specimen,column=T".to_owned(),
        uncertainty: Some(1),
        reading: ReadingKind::Table,
        equation: "T read directly".to_owned(),
        target: TargetClass::IndependentEndpoint,
    }
}

/// Write MVC rows for `(pack, claim, readings)` against `seal`, applying `edit` to each row before pushing.
fn write_records_with(
    ws: &Path,
    seal: [u8; 32],
    claims: &[(&str, &str, [TwoKeyExtraction; 2])],
    mut edit: impl FnMut(&mut MvcRow),
) {
    let mut manifest = MvcManifest::new();
    let mut pairs = String::new();
    for (pack, claim, [a, b]) in claims {
        let pair = Pair::new(a, b).unwrap();
        let event = a.event.id().display();
        let occurrence = pair.transcriptions(SOURCE).unwrap()[0]
            .occurrence()
            .unwrap();
        let mut row = MvcRow {
            pack_id: PackId::parse(pack).unwrap(),
            claim_id: (*claim).to_owned(),
            tier: LicenseTier::OpenRedistributable,
            typed_root: Some(TypedRoot::ReportedEvent {
                event: event.clone(),
                occurrence: occurrence.display(),
            }),
            uncertainty: UncertaintyStatus::Stated,
            event_id: Some(event),
            target: TargetClass::IndependentEndpoint,
            seal_digest: seal,
        };
        edit(&mut row);
        manifest.push(row).unwrap();
        pairs.push_str(&(a.encode().unwrap() + &b.encode().unwrap()));
    }
    let dir = ws.join(RECORDS_DIR);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("item3.manifest.tsv"), manifest.encode()).unwrap();
    std::fs::write(dir.join("item3.extractions.tsv"), pairs).unwrap();
}

/// Write MVC rows for `(pack, claim, readings)` against `seal`, and the pairs they cite.
fn write_records(ws: &Path, seal: [u8; 32], claims: &[(&str, &str, [TwoKeyExtraction; 2])]) {
    write_records_with(ws, seal, claims, |_| {});
}

/// Sealed packs count once committed two-key pairs and MVC rows admit their claims, and by nothing else.
#[test]
fn bd_124_04_only_committed_two_key_records_admit_a_sealed_pack() {
    const A: &str = "fchem-pcm-bd124-a";
    const B: &str = "fchem-pcm-bd124-b";
    let ws = scratch("bd124-04-records");
    let chemdb = ws.join("data/chemdb");
    for (id, foam) in [(A, "foam-a"), (B, "foam-b")] {
        let mut files = tsv(
            id,
            &format!("citation of {id}"),
            "CC-BY-4.0",
            &[
                Scalar::new("melting_temperature_dsc", "301", "K").stated("1", "K"),
                Scalar::new("contact_temperature", "305", "K").stated("1", "K"),
            ],
        );
        let source = files.files.get_mut("properties.tsv").unwrap();
        *source = String::from_utf8(source.clone())
            .unwrap()
            .replace("specimen 0", foam)
            .into_bytes();
        let pack = material_tsv::read(&files).unwrap();
        let request = request(id, pack, measured(1), LicenseTier::OpenRedistributable);
        place(&emit(&request).unwrap(), &chemdb).unwrap();
    }
    let corpus = SealedCorpus::scan(&chemdb, Partition::Root).unwrap();
    corpus.write_seal_file().unwrap();
    let totals = || {
        let manifest = TripwireManifest::scan_workspace_chemdb(&ws).unwrap();
        let counts = count_tripwire(&manifest);
        (
            counts.admitted_pcm_benchmarks,
            counts.matched_formulation_pairs,
        )
    };
    let read = |work: &str, foam: &str, property: &str| {
        ["curator-a", "curator-b"].map(|c| blind_reading(c, work, foam, property, 301))
    };

    // No records: both packs have the two kinds of data, and neither is admitted.
    let bare = TripwireManifest::scan_workspace_chemdb(&ws).unwrap();
    assert_eq!(bare.pcm_benchmarks.len(), 2);
    assert!(bare.pcm_benchmarks.iter().all(|p| {
        p.has_dsc && p.has_contact_or_effusivity && p.curation == CurationStatus::Unadmitted
    }));
    assert_eq!(totals(), (0, 0));

    // The emitter names a pack's claims in key order: the contact temperature, then the DSC melting point.
    const CONTACT: &str = "claim-1";
    const DSC: &str = "claim-2";
    let own = [
        (A, DSC, read("work-a", "foam-a", "Tm")),
        (A, CONTACT, read("work-a", "foam-a", "Tc")),
        (B, DSC, read("work-b", "foam-b", "Tm")),
        (B, CONTACT, read("work-b", "foam-b", "Tc")),
    ];
    write_records(&ws, corpus.digest, &own);
    // Two benchmarks, and foam-a with foam-b under each of the two protocols.
    assert_eq!(totals(), (2, 2));

    // B reports A's measurements again: one benchmark, one formulation.
    let mut reprint = own.clone();
    reprint[2].2 = own[0].2.clone();
    reprint[3].2 = own[1].2.clone();
    write_records(&ws, corpus.digest, &reprint);
    assert_eq!(totals(), (1, 0));

    // B's DSC curators read different values. Its contact claim alone makes no benchmark.
    let mut disputed = own.clone();
    disputed[2].2[1].value = 302;
    write_records(&ws, corpus.digest, &disputed);
    assert_eq!(totals(), (1, 1));

    // The rows without the pairs they cite.
    write_records(&ws, corpus.digest, &own);
    std::fs::write(ws.join(RECORDS_DIR).join("item3.extractions.tsv"), "").unwrap();
    assert_eq!(totals(), (0, 0));

    // A row that names a claim its pack does not have.
    let mut misspelt = own.clone();
    misspelt[0].1 = "c1";
    write_records(&ws, corpus.digest, &misspelt);
    let refusal = TripwireManifest::scan_workspace_chemdb(&ws).unwrap_err();
    assert!(refusal.reason.contains("names a claim"), "{refusal}");

    // Rows written against another seal.
    write_records(&ws, [7; 32], &own);
    assert!(TripwireManifest::scan_workspace_chemdb(&ws).is_err());

    // The files that used to admit a pack break its seal.
    write_records(&ws, corpus.digest, &own);
    std::fs::write(chemdb.join(A).join("two_key.tsv"), "").unwrap();
    assert!(TripwireManifest::scan_workspace_chemdb(&ws).is_err());
}

#[test]
fn bd_124_04_tripwire_uses_the_sealed_property_mapping_and_declared_source() {
    use fchem_packs::pack::{COMPOSITE_FILE, CompositeManifest};

    const ID: &str = "fchem-pcm-bd124-mapped";
    let ws = scratch("bd124-04-mapped-source");
    let chemdb = ws.join("data/chemdb");
    let source = tsv(
        ID,
        "mapped thermal pair",
        "CC-BY-4.0",
        &[
            Scalar::new("contact_temperature", "305", "K").stated("1", "K"),
            Scalar::new("melting_temperature_dsc", "301", "K").stated("1", "K"),
        ],
    );
    let material = material_tsv::read(&source).unwrap();
    let mut pack = emit(&request(
        ID,
        material,
        measured(1),
        LicenseTier::OpenRedistributable,
    ))
    .unwrap();
    // Recompile a v3 manifest with a different filename and a local name for
    // the contact reading. Only the property mapping identifies it as contact.
    let raw = pack.files.remove("properties.tsv").unwrap();
    let source = String::from_utf8(raw)
        .unwrap()
        .replace("\tcontact_temperature\t", "\tsurface_probe\t");
    assert!(source.contains("\tsurface_probe\t"));
    let mut header = std::str::from_utf8(&pack.files["manifest.tsv"])
        .unwrap()
        .replace("matdb-manifest.v1", "matdb-manifest.v3")
        .replace("properties.tsv", "readings.tsv");
    header.push_str("property\tsurface_probe\tcontact_temperature\tK\n");
    let mut mapped = material_tsv::TsvFiles::default();
    mapped
        .files
        .insert("manifest.tsv".to_owned(), header.into_bytes());
    mapped
        .files
        .insert("readings.tsv".to_owned(), source.into_bytes());
    let material = material_tsv::read(&mapped).unwrap();
    pack.files.extend(mapped.files);
    pack.files
        .insert("pack.bin".to_owned(), material.pack.to_bytes());
    let mut composite =
        CompositeManifest::parse(std::str::from_utf8(&pack.files[COMPOSITE_FILE]).unwrap())
            .unwrap();
    composite.compiled_hash = *material.pack.content_hash().as_bytes();
    for part in &mut composite.parts {
        if part.name == "source" {
            part.file = "readings.tsv".into();
        }
        part.digest = *fs_blake3::hash_bytes(&pack.files[&part.file]).as_bytes();
    }
    pack.files
        .insert(COMPOSITE_FILE.to_owned(), composite.encode().into_bytes());
    place(&pack, &chemdb).unwrap();
    let corpus = SealedCorpus::scan(&chemdb, Partition::Root).unwrap();
    corpus.write_seal_file().unwrap();
    let bare = TripwireManifest::scan_workspace_chemdb(&ws).unwrap();
    assert!(
        bare.formulations
            .iter()
            .any(|row| row.protocol_key == "method 0::contact_temperature")
    );
    assert!(bare.pcm_benchmarks[0].has_contact_or_effusivity);
    assert!(bare.pcm_benchmarks[0].has_dsc);
    assert_eq!(count_tripwire(&bare).admitted_pcm_benchmarks, 0);

    let read = |property, value| {
        ["curator-a", "curator-b"]
            .map(|c| blind_reading(c, "mapped-work", "specimen 0", property, value))
    };
    write_records(
        &ws,
        corpus.digest,
        &[
            (ID, "claim-1", read("Tc", 305)),
            (ID, "claim-2", read("Tm", 301)),
        ],
    );
    let admitted = TripwireManifest::scan_workspace_chemdb(&ws).unwrap();
    assert_eq!(count_tripwire(&admitted).admitted_pcm_benchmarks, 1);
}

fn pcm_with_repeated_contact(chemdb: &Path, id: &str, specimen: &str, method: &str) {
    let mut files = tsv(
        id,
        &format!("citation of {id}"),
        "CC-BY-4.0",
        &[
            Scalar::new("melting_temperature_dsc", "301", "K").stated("1", "K"),
            Scalar::new("contact_temperature", "305", "K").stated("1", "K"),
        ],
    );
    let source = files.files.get_mut("properties.tsv").unwrap();
    *source = String::from_utf8(source.clone())
        .unwrap()
        .replace(
            "observation\to0\tspecimen 0\tmethod 0\tnone",
            &format!(
                "observation\to0\tspecimen 0\tmethod 0\tfirst\nobservation\to1\t{specimen}\t{method}\tsecond"
            ),
        )
        .replace("scalar\tc1\to0\t", "scalar\tc1\to0,o1\t")
        .into_bytes();
    let pack = material_tsv::read(&files).unwrap();
    let request = request(id, pack, measured(1), LicenseTier::OpenRedistributable);
    place(&emit(&request).unwrap(), chemdb).unwrap();
    let emitted = std::fs::read_to_string(chemdb.join(id).join("properties.tsv")).unwrap();
    assert!(emitted.contains("scalar\tclaim-1\tobs-1,obs-2\tcontact_temperature\t"));
}

fn pcm_contact_only(chemdb: &Path, id: &str) {
    let first = Scalar::new("contact_temperature", "305", "K").stated("1", "K");
    let mut second = first.clone();
    second.observation = 1;
    let mut files = tsv(id, "two contact readings", "CC-BY-4.0", &[first, second]);
    let source = files.files.get_mut("properties.tsv").unwrap();
    *source = String::from_utf8(source.clone())
        .unwrap()
        .replace("specimen 1", "specimen 0")
        .replace("method 0", "contact after DSC")
        .into_bytes();
    let pack = material_tsv::read(&files).unwrap();
    let request = request(id, pack, measured(1), LicenseTier::OpenRedistributable);
    place(&emit(&request).unwrap(), chemdb).unwrap();
}

#[test]
fn bd_124_04_a_reprint_bridge_unites_both_benchmarks_in_either_order() {
    const A: &str = "fchem-pcm-bridge-a";
    const B: &str = "fchem-pcm-bridge-b";
    const PARTIAL: &str = "fchem-pcm-bridge-x";
    let mut representatives = Vec::new();
    for bridge in ["fchem-pcm-bridge-0", "fchem-pcm-bridge-c"] {
        let ws = scratch("bd124-04-bridge");
        let chemdb = ws.join("data/chemdb");
        for id in [A, B, bridge] {
            pcm_with_repeated_contact(&chemdb, id, "specimen 0", "method 0");
        }
        pcm_contact_only(&chemdb, PARTIAL);
        let corpus = SealedCorpus::scan(&chemdb, Partition::Root).unwrap();
        corpus.write_seal_file().unwrap();
        let scan = || TripwireManifest::scan_workspace_chemdb(&ws).unwrap();
        let bare = scan();
        assert_eq!(bare.formulations.len(), 8);
        assert_eq!(count_tripwire(&bare).admitted_pcm_benchmarks, 0);

        let read = |work: &str, property: &str, ticks| {
            ["curator-a", "curator-b"]
                .map(|c| blind_reading(c, work, "specimen 0", property, ticks))
        };
        let contact_b = read("work-b", "Tc", 305);
        let dsc_a = read("work-a", "Tm", 301);
        let rows = [
            (A, "claim-1", read("work-a", "Tc", 305)),
            (A, "claim-2", dsc_a.clone()),
            (B, "claim-1", contact_b.clone()),
            (B, "claim-2", read("work-b", "Tm", 301)),
            (PARTIAL, "claim-1", read("work-a", "Tc", 305)),
            (PARTIAL, "claim-2", contact_b.clone()),
            (bridge, "claim-1", contact_b),
            (bridge, "claim-2", dsc_a),
        ];
        // Two reprinted contacts cannot bridge two complete benchmarks.
        for n in [4, 6, 7] {
            write_records(&ws, corpus.digest, &rows[..n]);
            let manifest = scan();
            let partial = manifest
                .pcm_benchmarks
                .iter()
                .find(|p| p.pack_id.as_str() == PARTIAL)
                .unwrap();
            assert!(partial.has_contact_or_effusivity && !partial.has_dsc);
            assert_eq!(count_tripwire(&manifest).admitted_pcm_benchmarks, 2);
        }
        write_records(&ws, corpus.digest, &rows);
        let connected = scan();
        assert_eq!(connected.formulations.len(), 8);
        let counts = count_tripwire(&connected);
        assert_eq!(counts.admitted_pcm_benchmarks, 1);
        assert_eq!(counts.matched_formulation_pairs, 0);
        representatives.push(counts.counted_pcm_events);

        // One reported property cannot witness both thermal axes.
        let mut reused = rows;
        reused[1].2 = reused[0].2.clone();
        write_records(&ws, corpus.digest, &reused);
        let err = TripwireManifest::scan_workspace_chemdb(&ws).unwrap_err();
        assert!(
            err.reason.contains("one event for DSC and contact"),
            "{err}"
        );
    }
    assert_eq!(representatives[0], representatives[1]);
}

#[test]
fn bd_124_04_refuses_to_assign_a_mixed_claim_to_the_first_observation() {
    const A: &str = "fchem-pcm-mixed";
    for (specimen, method) in [("specimen 1", "method 0"), ("specimen 0", "method 1")] {
        let ws = scratch("bd124-04-mixed");
        let chemdb = ws.join("data/chemdb");
        pcm_with_repeated_contact(&chemdb, A, specimen, method);
        let corpus = SealedCorpus::scan(&chemdb, Partition::Root).unwrap();
        corpus.write_seal_file().unwrap();
        let bare = TripwireManifest::scan_workspace_chemdb(&ws).unwrap();
        assert_eq!(bare.formulations.len(), 2);
        assert_eq!(count_tripwire(&bare).admitted_pcm_benchmarks, 0);
        let readings =
            ["curator-a", "curator-b"].map(|c| blind_reading(c, "work-a", "specimen 0", "Tc", 305));
        write_records(&ws, corpus.digest, &[(A, "claim-1", readings)]);
        let refusal = TripwireManifest::scan_workspace_chemdb(&ws).unwrap_err();
        assert!(
            refusal.reason.contains("different specimens or methods"),
            "{refusal}"
        );
    }
}

#[test]
fn bd_124_04_admitted_claims_enforces_narrower_tier_and_matching_event_id() {
    const CTRL: &str = "fchem-pcm-tier-ctrl";
    const OPEN: &str = "fchem-pcm-tier-open";
    const FACTS: &str = "fchem-pcm-tier-facts";
    const CONTACT: &str = "claim-1";
    const DSC: &str = "claim-2";

    let ws = scratch("bd124-04-tier-event");
    let chemdb = ws.join("data/chemdb");
    let open = LicenseTier::OpenRedistributable;
    for (id, foam, licence, tier) in [
        (CTRL, "foam-ctrl", "CC-BY-4.0", open),
        (OPEN, "foam-open", "CC-BY-4.0", open),
        (
            FACTS,
            "foam-facts",
            "Work-of-the-US-Government-Public-Use-Permitted",
            LicenseTier::AttributedFactsBounded,
        ),
    ] {
        let mut files = tsv(
            id,
            &format!("citation of {id}"),
            licence,
            &[
                Scalar::new("melting_temperature_dsc", "301", "K").stated("1", "K"),
                Scalar::new("contact_temperature", "305", "K").stated("1", "K"),
            ],
        );
        let source = files.files.get_mut("properties.tsv").unwrap();
        *source = String::from_utf8(source.clone())
            .unwrap()
            .replace("specimen 0", foam)
            .into_bytes();
        let pack = material_tsv::read(&files).unwrap();
        let published = emit(&request(id, pack, measured(1), tier)).unwrap();
        place(&published, &chemdb).unwrap();
    }
    let corpus = SealedCorpus::scan(&chemdb, Partition::Root).unwrap();
    let map = LicenceMap::load(&workspace().join("data/chemreg/licence-map.toml")).unwrap();
    for report in corpus.lint(&Registry::with_licence_map(map)).unwrap() {
        report.into_result().unwrap();
    }
    corpus.write_seal_file().unwrap();

    let read = |work: &str, foam: &str, property: &str, tier: LicenseTier| {
        ["curator-a", "curator-b"].map(|c| {
            let ticks = if property == "Tc" { 305 } else { 301 };
            let mut r = blind_reading(c, work, foam, property, ticks);
            r.tier = tier;
            r
        })
    };
    let totals = || {
        let counts = count_tripwire(&TripwireManifest::scan_workspace_chemdb(&ws).unwrap());
        (
            counts.admitted_pcm_benchmarks,
            counts.matched_formulation_pairs,
        )
    };
    let set_facts_tier = |row: &mut MvcRow| {
        if row.pack_id.as_str() == FACTS {
            row.tier = LicenseTier::AttributedFactsBounded;
        }
    };

    assert_eq!(
        narrower_tier(
            LicenseTier::AttributedFactsBounded,
            LicenseTier::OpenRedistributable,
        ),
        LicenseTier::AttributedFactsBounded
    );
    let base = [
        (CTRL, CONTACT, read("work-ctrl", "foam-ctrl", "Tc", open)),
        (CTRL, DSC, read("work-ctrl", "foam-ctrl", "Tm", open)),
        (OPEN, CONTACT, read("work-open", "foam-open", "Tc", open)),
        (OPEN, DSC, read("work-open", "foam-open", "Tm", open)),
        (FACTS, CONTACT, read("work-facts", "foam-facts", "Tc", open)),
        (FACTS, DSC, read("work-facts", "foam-facts", "Tm", open)),
    ];
    write_records_with(&ws, corpus.digest, &base, set_facts_tier);
    assert_eq!(totals(), (3, 6));

    // Three contact pairs remain, but only CTRL and FACTS can still
    // support a matched DSC pair. Uncertainty is not a gate for (a).
    write_records_with(&ws, corpus.digest, &base, |row| {
        set_facts_tier(row);
        if row.pack_id.as_str() == OPEN && row.claim_id == DSC {
            row.uncertainty = UncertaintyStatus::Unstated;
        }
    });
    assert_eq!(totals(), (3, 4));

    for reading_tier in [
        LicenseTier::AttributedFactsBounded,
        LicenseTier::ShareAlikeIsolated,
        LicenseTier::QuarantinedNoRedistribute,
    ] {
        let mut widened = base.clone();
        widened[3].2 = read("work-open", "foam-open", "Tm", reading_tier);
        write_records_with(&ws, corpus.digest, &widened, set_facts_tier);
        assert_eq!(totals(), (2, 4), "widening from {reading_tier} to T-OPEN");
    }

    for reading_tier in [
        LicenseTier::ShareAlikeIsolated,
        LicenseTier::QuarantinedNoRedistribute,
    ] {
        let mut blocked = base.clone();
        blocked[5].2 = read("work-facts", "foam-facts", "Tm", reading_tier);
        write_records_with(&ws, corpus.digest, &blocked, set_facts_tier);
        assert_eq!(totals(), (2, 4), "blocked {reading_tier} into T-FACTS");
    }

    let wrong_event = base[1].2[0].event.id().display();
    for bad_event in [None, Some(wrong_event)] {
        write_records_with(&ws, corpus.digest, &base, |row| {
            set_facts_tier(row);
            if row.pack_id.as_str() == OPEN && row.claim_id == DSC {
                row.event_id.clone_from(&bad_event);
            }
        });
        assert_eq!(totals(), (2, 4));
    }
}

#[test]
fn bd_124_04_rejects_one_event_for_distinct_properties_outside_pcm() {
    const A: &str = "fchem-pu-prop-a";
    const B: &str = "fchem-pu-prop-b";
    let ws = scratch("bd124-04-nonpcm-prop");
    let chemdb = ws.join("data/chemdb");
    let a_scalars = [
        Scalar::new("storage_modulus", "1e6", "Pa").stated("1e4", "Pa"),
        Scalar::new("tg_dsc_midpoint", "300", "K").stated("1", "K"),
    ];
    let b_scalars = [Scalar::new("storage_modulus", "2e6", "Pa").stated("1e4", "Pa")];
    for (id, foam, scalars) in [
        (A, "foam-a", a_scalars.as_slice()),
        (B, "foam-b", b_scalars.as_slice()),
    ] {
        let mut files = tsv(id, &format!("citation of {id}"), "CC-BY-4.0", scalars);
        let source = files.files.get_mut("properties.tsv").unwrap();
        *source = String::from_utf8(source.clone())
            .unwrap()
            .replace("specimen 0", foam)
            .into_bytes();
        let pack = material_tsv::read(&files).unwrap();
        let req = request(id, pack, measured(1), LicenseTier::OpenRedistributable);
        place(&emit(&req).unwrap(), &chemdb).unwrap();
    }
    let emitted_a = std::fs::read_to_string(chemdb.join(A).join("properties.tsv")).unwrap();
    assert!(emitted_a.contains("scalar\tclaim-1\tobs-1\tstorage_modulus\t"));
    assert!(emitted_a.contains("scalar\tclaim-2\tobs-1\ttg_dsc_midpoint\t"));

    let corpus = SealedCorpus::scan(&chemdb, Partition::Root).unwrap();
    corpus.write_seal_file().unwrap();

    let read = |work: &str, foam: &str, property: &str, unit: &str, ticks: i128| {
        ["curator-a", "curator-b"].map(|c| {
            let mut r = blind_reading(c, work, foam, property, ticks);
            r.unit = unit.to_owned();
            r
        })
    };
    let tg_a = read("work-a", "foam-a", "tg_dsc_midpoint", "K", 300);
    let dma_b = read("work-b", "foam-b", "storage_modulus", "Pa", 2_000_000);

    write_records(
        &ws,
        corpus.digest,
        &[(A, "claim-2", tg_a.clone()), (B, "claim-1", dma_b.clone())],
    );
    let honest = TripwireManifest::scan_workspace_chemdb(&ws).unwrap();
    assert_eq!(count_tripwire(&honest).matched_formulation_pairs, 0);

    write_records(
        &ws,
        corpus.digest,
        &[
            (A, "claim-1", tg_a.clone()),
            (A, "claim-2", tg_a),
            (B, "claim-1", dma_b),
        ],
    );
    let err = TripwireManifest::scan_workspace_chemdb(&ws).unwrap_err();
    assert!(
        err.reason.contains("one event for distinct properties"),
        "{err}"
    );
}

/// DSC and contact claims on different specimens in one pack do not compose into a PCM benchmark.
#[test]
fn bd_124_04_split_specimen_axes_do_not_make_a_pcm_benchmark() {
    const PACK: &str = "fchem-pcm-split";
    for (contact_specimen, expected_benchmarks) in [("foam-b", 0), ("foam-a", 1)] {
        let ws = scratch("bd124-04-split-specimen");
        let chemdb = ws.join("data/chemdb");
        let dsc = Scalar::new("melting_temperature_dsc", "301", "K").stated("1", "K");
        let mut contact = Scalar::new("contact_temperature", "305", "K").stated("1", "K");
        contact.observation = 1;
        let mut files = tsv(
            PACK,
            "two specimens in one pack",
            "CC-BY-4.0",
            &[dsc, contact],
        );
        let source = files.files.get_mut("properties.tsv").unwrap();
        *source = String::from_utf8(source.clone())
            .unwrap()
            .replace("specimen 0", "foam-a")
            .replace("specimen 1", contact_specimen)
            .into_bytes();
        let pack = material_tsv::read(&files).unwrap();
        let req = request(PACK, pack, measured(1), LicenseTier::OpenRedistributable);
        place(&emit(&req).unwrap(), &chemdb).unwrap();
        let emitted = std::fs::read_to_string(chemdb.join(PACK).join("properties.tsv")).unwrap();
        assert!(emitted.contains("scalar\tclaim-1\tobs-2\tcontact_temperature\t"));
        assert!(emitted.contains("scalar\tclaim-2\tobs-1\tmelting_temperature_dsc\t"));

        let corpus = SealedCorpus::scan(&chemdb, Partition::Root).unwrap();
        corpus.write_seal_file().unwrap();

        let read = |specimen: &str, property: &str, ticks| {
            ["curator-a", "curator-b"]
                .map(|c| blind_reading(c, "work-a", specimen, property, ticks))
        };
        write_records(
            &ws,
            corpus.digest,
            &[
                (PACK, "claim-1", read(contact_specimen, "Tc", 305)),
                (PACK, "claim-2", read("foam-a", "Tm", 301)),
            ],
        );

        let manifest = TripwireManifest::scan_workspace_chemdb(&ws).unwrap();
        assert_eq!(manifest.formulations.len(), 2);
        assert!(manifest.formulations.iter().all(|f| {
            matches!(f.curation, CurationStatus::AdmittedTwoKey { .. })
                && matches!(
                    f.audit,
                    AuditStatus::Audited {
                        target_class: TargetClass::IndependentEndpoint,
                        ..
                    }
                )
        }));
        let specimen_for = |claim: &str| {
            manifest
                .formulations
                .iter()
                .find(|f| f.item_id == format!("{PACK}:{claim}"))
                .unwrap()
                .formulation_id
                .as_str()
        };
        assert_eq!(specimen_for("claim-1"), contact_specimen);
        assert_eq!(specimen_for("claim-2"), "foam-a");

        let counts = count_tripwire(&manifest);
        assert_eq!(counts.admitted_pcm_benchmarks, expected_benchmarks);
        assert_eq!(counts.matched_formulation_pairs, 0);
    }
}

/// An incomplete coupon inside a pack with a complete coupon cannot bridge that pack to an external benchmark.
#[test]
fn bd_124_04_partial_coupon_in_mixed_pack_does_not_bridge_external_benchmark() {
    const MIXED: &str = "fchem-pcm-mixed-part";
    const EXT: &str = "fchem-pcm-ext-ctrl";
    let ws = scratch("bd124-04-mixed-partial");
    let chemdb = ws.join("data/chemdb");

    let ext_dsc = Scalar::new("melting_temperature_dsc", "302", "K").stated("1", "K");
    let mut ext_contact = Scalar::new("contact_temperature", "306", "K").stated("1", "K");
    ext_contact.observation = 1;
    let mut ext_files = tsv(
        EXT,
        "external benchmark",
        "CC-BY-4.0",
        &[ext_dsc, ext_contact],
    );
    let ext_src = ext_files.files.get_mut("properties.tsv").unwrap();
    *ext_src = String::from_utf8(ext_src.clone())
        .unwrap()
        .replace("specimen 0", "foam-b")
        .replace("specimen 1", "foam-b")
        .into_bytes();
    let ext_pack = material_tsv::read(&ext_files).unwrap();
    let ext_req = request(EXT, ext_pack, measured(1), LicenseTier::OpenRedistributable);
    place(&emit(&ext_req).unwrap(), &chemdb).unwrap();
    let emitted_ext = std::fs::read_to_string(chemdb.join(EXT).join("properties.tsv")).unwrap();
    assert!(emitted_ext.contains("scalar\tclaim-1\tobs-2\tcontact_temperature\t"));
    assert!(emitted_ext.contains("scalar\tclaim-2\tobs-1\tmelting_temperature_dsc\t"));

    let dsc_a = Scalar::new("melting_temperature_dsc", "301", "K").stated("1", "K");
    let mut contact_a = Scalar::new("contact_temperature", "305", "K").stated("1", "K");
    contact_a.observation = 1;
    let mut contact_b = Scalar::new("contact_temperature", "306", "K").stated("1", "K");
    contact_b.observation = 2;
    let mut mixed_files = tsv(
        MIXED,
        "complete coupon plus partial reprint",
        "CC-BY-4.0",
        &[dsc_a, contact_a, contact_b],
    );
    let mixed_src = mixed_files.files.get_mut("properties.tsv").unwrap();
    *mixed_src = String::from_utf8(mixed_src.clone())
        .unwrap()
        .replace("specimen 0", "foam-a")
        .replace("specimen 1", "foam-a")
        .replace("specimen 2", "foam-b")
        .replace("method 2", "method 1")
        .into_bytes();
    let mixed_pack = material_tsv::read(&mixed_files).unwrap();
    let mixed_req = request(
        MIXED,
        mixed_pack,
        measured(1),
        LicenseTier::OpenRedistributable,
    );
    place(&emit(&mixed_req).unwrap(), &chemdb).unwrap();
    let emitted_mixed = std::fs::read_to_string(chemdb.join(MIXED).join("properties.tsv")).unwrap();
    assert!(emitted_mixed.contains("scalar\tclaim-1\tobs-2\tcontact_temperature\t"));
    assert!(emitted_mixed.contains("scalar\tclaim-2\tobs-3\tcontact_temperature\t"));
    assert!(emitted_mixed.contains("scalar\tclaim-3\tobs-1\tmelting_temperature_dsc\t"));

    let corpus = SealedCorpus::scan(&chemdb, Partition::Root).unwrap();
    corpus.write_seal_file().unwrap();

    let read = |work: &str, specimen: &str, property: &str, ticks| {
        ["curator-a", "curator-b"].map(|c| blind_reading(c, work, specimen, property, ticks))
    };
    let shared_contact_b = read("work-b", "foam-b", "Tc", 306);
    write_records(
        &ws,
        corpus.digest,
        &[
            (MIXED, "claim-1", read("work-a", "foam-a", "Tc", 305)),
            (MIXED, "claim-2", shared_contact_b.clone()),
            (MIXED, "claim-3", read("work-a", "foam-a", "Tm", 301)),
            (EXT, "claim-1", shared_contact_b),
            (EXT, "claim-2", read("work-b", "foam-b", "Tm", 302)),
        ],
    );

    let manifest = TripwireManifest::scan_workspace_chemdb(&ws).unwrap();
    assert_eq!(manifest.formulations.len(), 5);
    assert!(manifest.formulations.iter().all(|f| {
        matches!(f.curation, CurationStatus::AdmittedTwoKey { .. })
            && matches!(
                f.audit,
                AuditStatus::Audited {
                    target_class: TargetClass::IndependentEndpoint,
                    ..
                }
            )
    }));

    let counts = count_tripwire(&manifest);
    assert_eq!(counts.admitted_pcm_benchmarks, 2);
    assert_eq!(counts.matched_formulation_pairs, 2);
}

/// One pack specimen cannot combine admitted axes whose curated events name conflicting specimens.
#[test]
fn bd_124_04_rejects_conflicting_curated_specimens_on_one_pack_label() {
    const ID: &str = "fchem-pcm-event-spec";
    let ws = scratch("bd124-04-event-specimen");
    let chemdb = ws.join("data/chemdb");
    let files = tsv(
        ID,
        "single pack specimen",
        "CC-BY-4.0",
        &[
            Scalar::new("contact_temperature", "305", "K").stated("1", "K"),
            Scalar::new("melting_temperature_dsc", "301", "K").stated("1", "K"),
        ],
    );
    let pack = material_tsv::read(&files).unwrap();
    let req = request(ID, pack, measured(1), LicenseTier::OpenRedistributable);
    place(&emit(&req).unwrap(), &chemdb).unwrap();
    let emitted = std::fs::read_to_string(chemdb.join(ID).join("properties.tsv")).unwrap();
    assert!(emitted.contains("scalar\tclaim-1\tobs-1\tcontact_temperature\t"));
    assert!(emitted.contains("scalar\tclaim-2\tobs-1\tmelting_temperature_dsc\t"));

    let corpus = SealedCorpus::scan(&chemdb, Partition::Root).unwrap();
    corpus.write_seal_file().unwrap();

    let read = |work: &str, specimen: &Specimen, property: &str, ticks| {
        ["curator-a", "curator-b"].map(|c| {
            let mut r = blind_reading(c, work, "placeholder", property, ticks);
            let mut fields = r.event.fields().clone();
            fields.specimen = specimen.clone();
            r.event = PhysicalMeasurementEvent::new(fields).unwrap();
            r
        })
    };
    let id_a = Specimen::Identified(SpecimenId::from_full_bytes([1; 32]));
    let id_b = Specimen::Identified(SpecimenId::from_full_bytes([2; 32]));
    let label_a = Specimen::Label("coupon-a".to_owned());
    let label_b = Specimen::Label("coupon-b".to_owned());

    for (case, w_tc, s_tc, w_tm, s_tm) in [
        ("durable-same-work", "work-a", &id_a, "work-a", &id_b),
        ("durable-cross-work", "work-a", &id_a, "work-b", &id_b),
        ("label-same-work", "work-a", &label_a, "work-a", &label_b),
    ] {
        write_records(
            &ws,
            corpus.digest,
            &[
                (ID, "claim-1", read(w_tc, s_tc, "Tc", 305)),
                (ID, "claim-2", read(w_tm, s_tm, "Tm", 301)),
            ],
        );
        let err = TripwireManifest::scan_workspace_chemdb(&ws).unwrap_err();
        assert!(err.reason.contains("conflicting specimen"), "{case}: {err}");
    }

    for (case, w_tc, s_tc, w_tm, s_tm) in [
        (
            "same-durable-id-same-work",
            "work-a",
            &id_a,
            "work-a",
            &id_a,
        ),
        (
            "same-durable-id-cross-work",
            "work-a",
            &id_a,
            "work-b",
            &id_a,
        ),
        (
            "same-in-report-label",
            "work-a",
            &label_a,
            "work-a",
            &label_a,
        ),
    ] {
        write_records(
            &ws,
            corpus.digest,
            &[
                (ID, "claim-1", read(w_tc, s_tc, "Tc", 305)),
                (ID, "claim-2", read(w_tm, s_tm, "Tm", 301)),
            ],
        );
        let manifest = TripwireManifest::scan_workspace_chemdb(&ws).unwrap();
        assert_eq!(
            count_tripwire(&manifest).admitted_pcm_benchmarks,
            1,
            "{case}"
        );
    }
}

/// An admitted claim lacking stated uncertainty in either the sealed pack or the MVC row
/// cannot bridge formulation aliases through `formulation_witnesses`.
#[test]
fn bd_124_04_unstated_claim_does_not_bridge_formulation_aliases() {
    const A: &str = "fchem-pcm-unc-a";
    const B: &str = "fchem-pcm-unc-b";
    const C: &str = "fchem-pcm-unc-c";
    let id_a = Specimen::Identified(SpecimenId::from_full_bytes([11; 32]));
    let id_b = Specimen::Identified(SpecimenId::from_full_bytes([12; 32]));
    let read = |work: &str, specimen: &Specimen, property: &str, ticks, replicate| {
        ["curator-a", "curator-b"].map(|c| {
            let mut r = blind_reading(c, work, "placeholder", property, ticks);
            let mut fields = r.event.fields().clone();
            fields.specimen = specimen.clone();
            fields.replicate = replicate;
            r.event = PhysicalMeasurementEvent::new(fields).unwrap();
            r
        })
    };
    let rows = [
        (A, "claim-1", read("work-a", &id_a, "Tc", 305, 0)),
        (B, "claim-1", read("work-b", &id_b, "Tc", 306, 0)),
        (C, "claim-1", read("work-c", &id_a, "Tm", 301, 1)),
    ];

    for (case, sealed_stated, mvc_uncertainty, expected_pairs) in [
        ("mvc-unstated", true, UncertaintyStatus::Unstated, 1),
        ("sealed-unstated", false, UncertaintyStatus::Stated, 1),
        ("both-stated", true, UncertaintyStatus::Stated, 0),
    ] {
        let ws = scratch(&format!("bd124-04-unc-bridge-{case}"));
        let chemdb = ws.join("data/chemdb");
        let c_scalar = if sealed_stated {
            Scalar::new("melting_temperature_dsc", "301", "K").stated("1", "K")
        } else {
            Scalar::new("melting_temperature_dsc", "301", "K")
        };
        for (id, specimen, scalar) in [
            (
                A,
                "foam-a",
                Scalar::new("contact_temperature", "305", "K").stated("1", "K"),
            ),
            (
                B,
                "foam-b",
                Scalar::new("contact_temperature", "306", "K").stated("1", "K"),
            ),
            (C, "foam-b", c_scalar),
        ] {
            let mut files = tsv(id, &format!("citation of {id}"), "CC-BY-4.0", &[scalar]);
            let src = files.files.get_mut("properties.tsv").unwrap();
            *src = String::from_utf8(src.clone())
                .unwrap()
                .replace("specimen 0", specimen)
                .into_bytes();
            let pack = material_tsv::read(&files).unwrap();
            let req = request(id, pack, measured(1), LicenseTier::OpenRedistributable);
            place(&emit(&req).unwrap(), &chemdb).unwrap();
        }
        let corpus = SealedCorpus::scan(&chemdb, Partition::Root).unwrap();
        corpus.write_seal_file().unwrap();
        write_records_with(&ws, corpus.digest, &rows, |row| {
            if row.pack_id.as_str() == C {
                row.uncertainty = mvc_uncertainty;
            }
        });

        let manifest = TripwireManifest::scan_workspace_chemdb(&ws).unwrap();
        let c_item = manifest
            .formulations
            .iter()
            .find(|f| f.item_id == format!("{C}:claim-1"))
            .unwrap();
        let expected_c_unc = if sealed_stated && mvc_uncertainty == UncertaintyStatus::Stated {
            UncertaintyStatus::Stated
        } else {
            UncertaintyStatus::Unstated
        };
        assert_eq!(c_item.uncertainty, expected_c_unc, "{case}");
        let counts = count_tripwire(&manifest);
        assert_eq!(counts.matched_formulation_pairs, expected_pairs, "{case}");
    }
}

/// A second measurement of an identified coupon cannot create a new formulation pair.
#[test]
fn bd_124_04_one_specimen_under_two_labels_is_not_two_formulations() {
    const A: &str = "fchem-pcm-label-a";
    const B: &str = "fchem-pcm-label-b";
    const C: &str = "fchem-pcm-label-c";
    let ws = scratch("bd124-04-partial-reprint-label");
    let chemdb = ws.join("data/chemdb");

    let place_pack = |id: &str, specimen: Option<&str>, scalars: &[Scalar]| {
        let mut files = tsv(id, &format!("citation of {id}"), "CC-BY-4.0", scalars);
        if let Some(name) = specimen {
            let src = files.files.get_mut("properties.tsv").unwrap();
            *src = String::from_utf8(src.clone())
                .unwrap()
                .replace("specimen 0", name)
                .into_bytes();
        }
        let pack = material_tsv::read(&files).unwrap();
        let req = request(id, pack, measured(1), LicenseTier::OpenRedistributable);
        place(&emit(&req).unwrap(), &chemdb).unwrap();
    };
    place_pack(
        A,
        Some("foam-a"),
        &[
            Scalar::new("melting_temperature_dsc", "301", "K").stated("1", "K"),
            Scalar::new("contact_temperature", "305", "K").stated("1", "K"),
        ],
    );
    place_pack(
        B,
        Some("foam-b"),
        &[
            Scalar::new("melting_temperature_dsc", "302", "K").stated("1", "K"),
            Scalar::new("contact_temperature", "306", "K").stated("1", "K"),
        ],
    );
    place_pack(
        C,
        Some("foam-c"),
        &[Scalar::new("melting_temperature_dsc", "303", "K").stated("1", "K")],
    );
    for (id, expected) in [
        (A, "scalar\tclaim-2\tobs-1\tmelting_temperature_dsc\t"),
        (B, "scalar\tclaim-2\tobs-1\tmelting_temperature_dsc\t"),
        (C, "scalar\tclaim-1\tobs-1\tmelting_temperature_dsc\t"),
    ] {
        let emitted = std::fs::read_to_string(chemdb.join(id).join("properties.tsv")).unwrap();
        assert!(emitted.contains(expected), "{id}: {emitted}");
    }

    let corpus = SealedCorpus::scan(&chemdb, Partition::Root).unwrap();
    corpus.write_seal_file().unwrap();

    let read = |work: &str, specimen: &Specimen, property: &str, ticks, replicate| {
        ["curator-a", "curator-b"].map(|c| {
            let mut r = blind_reading(c, work, "placeholder", property, ticks);
            let mut fields = r.event.fields().clone();
            fields.specimen = specimen.clone();
            fields.replicate = replicate;
            r.event = PhysicalMeasurementEvent::new(fields).unwrap();
            r
        })
    };
    let id_a = Specimen::Identified(SpecimenId::from_full_bytes([1; 32]));
    let id_b = Specimen::Identified(SpecimenId::from_full_bytes([2; 32]));
    let label = Specimen::Label("coupon".to_owned());
    for (case, original, work, later, expected) in [
        ("durable", &id_a, "work-c", &id_a, 2),
        ("local", &label, "work-a", &label, 2),
        ("other work", &label, "work-c", &label, 4),
    ] {
        let rows = [
            (A, "claim-1", read("work-a", original, "Tc", 305, 0)),
            (A, "claim-2", read("work-a", original, "Tm", 301, 0)),
            (B, "claim-1", read("work-b", &id_b, "Tc", 306, 0)),
            (B, "claim-2", read("work-b", &id_b, "Tm", 302, 0)),
            (C, "claim-1", read(work, later, "Tm", 303, 1)),
        ];
        // A different numeric reading alone does not change an event ID.
        assert_ne!(rows[1].2[0].event.id(), rows[4].2[0].event.id(), "{case}");
        write_records(&ws, corpus.digest, &rows);
        let manifest = TripwireManifest::scan_workspace_chemdb(&ws).unwrap();
        let counts = count_tripwire(&manifest);
        assert_eq!(counts.admitted_pcm_benchmarks, 2, "{case}");
        // A/B contact and A/B DSC. Only a distinct C adds A/C and B/C DSC.
        assert_eq!(counts.matched_formulation_pairs, expected, "{case}");
    }
}

/// Same raw observation method and compiled property do not pair two formulations when curated
/// protocol method, conditions, or exposure history disagree.
#[test]
fn bd_124_04_curated_protocol_fields_gate_matched_pairs() {
    const A: &str = "fchem-pu-proto-a";
    const B: &str = "fchem-pu-proto-b";
    let ws = scratch("bd124-04-curated-protocol");
    let chemdb = ws.join("data/chemdb");

    for (id, specimen, value) in [(A, "foam-a", "305"), (B, "foam-b", "306")] {
        let mut files = tsv(
            id,
            &format!("citation of {id}"),
            "CC-BY-4.0",
            &[Scalar::new("contact_temperature", value, "K").stated("1", "K")],
        );
        let src = files.files.get_mut("properties.tsv").unwrap();
        *src = String::from_utf8(src.clone())
            .unwrap()
            .replace("specimen 0", specimen)
            .into_bytes();
        let pack = material_tsv::read(&files).unwrap();
        let req = request(id, pack, measured(1), LicenseTier::OpenRedistributable);
        place(&emit(&req).unwrap(), &chemdb).unwrap();
    }
    let corpus = SealedCorpus::scan(&chemdb, Partition::Root).unwrap();
    corpus.write_seal_file().unwrap();

    let id_a = Specimen::Identified(SpecimenId::from_full_bytes([1; 32]));
    let id_b = Specimen::Identified(SpecimenId::from_full_bytes([2; 32]));
    let pair = |work: &str, spec: &Specimen, ticks, tweak: fn(&mut EventFields)| {
        ["curator-a", "curator-b"].map(|c| {
            let mut r = blind_reading(c, work, "placeholder", "Tc", ticks);
            let mut fields = r.event.fields().clone();
            fields.specimen = spec.clone();
            tweak(&mut fields);
            r.event = PhysicalMeasurementEvent::new(fields).unwrap();
            r
        })
    };

    let base_a = pair("work-a", &id_a, 305, |_| {});
    type ProtocolChange = fn(&mut EventFields);
    let cases: [(&str, ProtocolChange, usize); 4] = [
        ("matched", |_| {}, 1),
        ("diff-method", |f| f.method = "DSC-10Kmin".to_owned(), 0),
        (
            "diff-condition",
            |f| {
                f.conditions.insert(
                    "pressure".to_owned(),
                    Reading {
                        value: SourceF64::new(200_000.0).unwrap(),
                        unit: "Pa".to_owned(),
                    },
                );
            },
            0,
        ),
        (
            "diff-history",
            |f| f.history = Some(ExposureHistoryId::from_full_bytes([7; 32])),
            0,
        ),
    ];

    for (case, tweak_b, expected) in cases {
        let pair_b = pair("work-b", &id_b, 306, tweak_b);
        write_records(
            &ws,
            corpus.digest,
            &[(A, "claim-1", base_a.clone()), (B, "claim-1", pair_b)],
        );
        let manifest = TripwireManifest::scan_workspace_chemdb(&ws).unwrap();
        assert_eq!(manifest.formulations.len(), 2, "{case}");
        assert!(
            manifest.formulations.iter().all(|f| {
                matches!(f.curation, CurationStatus::AdmittedTwoKey { .. })
                    && matches!(f.audit, AuditStatus::Audited { .. })
                    && f.uncertainty == UncertaintyStatus::Stated
            }),
            "{case}"
        );
        assert_eq!(
            count_tripwire(&manifest).matched_formulation_pairs,
            expected,
            "{case}"
        );
    }
}

/// "Contact or effusivity" is the registry's `contact` family, whatever instrument a source names.
#[test]
fn bd_124_04_contact_keys_are_the_registrys_contact_family() {
    let registry =
        std::fs::read_to_string(workspace().join("registries/property_keys.toml")).unwrap();
    let registered: Vec<&str> = registry
        .split("[[key]]")
        .filter(|key| key.lines().any(|l| l == "family = \"contact\""))
        .filter_map(|key| key.lines().find_map(|l| l.strip_prefix("name = ")))
        .map(|name| name.trim_matches('"'))
        .collect();
    assert_eq!(registered, CONTACT_KEYS);
}

/// Property (§56.0 rule 3): seeded generator draws 1,000 fixture MVC-0 manifests (mix of admitted,
/// quarantined, unaudited, and synthetic items) and appends 1..=3 reprints of admitted benchmarks
/// sharing their measurement event; count (a) NEVER changes.
#[test]
fn bd_124_01_property_adding_reprints_never_changes_count_a_1000_cases() {
    let started = Instant::now();
    let mut rng = Rng::new(SEED_BD_124_01);

    for case in 0..PROP_CASES {
        let mut manifest = TripwireManifest::new(format!("prop-{case}"));
        let n_items = 2 + (rng.below(10) as usize);
        let mut admitted_events = Vec::new();

        for i in 0..n_items {
            let mut item = admitted_pcm(&format!("c{case}i{i}"), &format!("ev-{case}-{i}"));
            match rng.below(5) {
                0 => {
                    admitted_events.push(item.measurement_event_id.clone());
                }
                1 => item.tier = LicenseTier::QuarantinedNoRedistribute,
                2 => item.audit = AuditStatus::Unaudited,
                3 => item.origin = ItemOrigin::SyntheticOracle,
                _ => item.has_contact_or_effusivity = false,
            }
            manifest.pcm_benchmarks.push(item);
        }
        if admitted_events.is_empty() {
            let item = admitted_pcm(&format!("c{case}base"), &format!("ev-{case}-base"));
            admitted_events.push(item.measurement_event_id.clone());
            manifest.pcm_benchmarks.push(item);
        }

        let before = count_tripwire(&manifest);
        let n_reprints = 1 + (rng.below(3) as usize);
        let mut with_reprints = manifest.clone();
        for r in 0..n_reprints {
            let ev = &admitted_events[(rng.below(admitted_events.len() as u64)) as usize];
            with_reprints
                .pcm_benchmarks
                .push(admitted_pcm(&format!("c{case}rep{r}"), ev));
        }
        let after = count_tripwire(&with_reprints);
        assert_eq!(
            before.admitted_pcm_benchmarks,
            after.admitted_pcm_benchmarks,
            "seed={SEED_BD_124_01:#x} case={case}: reprint changed count (a) from {} to {}",
            before.admitted_pcm_benchmarks,
            after.admitted_pcm_benchmarks
        );
    }

    let line = Line::check("BD-124.01", "reprint-invariance-property-1000", started)
        .seed(SEED_BD_124_01)
        .input("cases", b3(format!("cases={PROP_CASES}").as_bytes()))
        .render();
    assert!(line.contains("\"bead\":\"BD-124.01\""));
}

fn synthetic_counts(a: usize, b: usize) -> TripwireCounts {
    TripwireCounts {
        manifest_name: format!("synth-a{a}-b{b}"),
        manifest_digest_b3: b3(format!("a={a};b={b}").as_bytes()),
        admitted_pcm_benchmarks: a,
        counted_pcm_events: (0..a).map(|i| format!("ev-{i}")).collect(),
        matched_formulation_pairs: b,
        excluded: vec![],
    }
}

#[test]
fn bd_124_02_invalid_or_mismatched_counts_refuse_and_block() {
    let green = evaluate_tripwire(Some(synthetic_counts(5, 1)), UnmeasuredReason::NoManifest);
    validate_tripwire_evaluation(&green).unwrap();

    type Mutation = fn(&mut TripwireCounts);
    let variants: [(&str, Mutation); 6] = [
        ("bad-digest", |c| c.manifest_digest_b3 = "b3:bad".to_owned()),
        ("empty-digest", |c| c.manifest_digest_b3.clear()),
        ("uppercase", |c| {
            c.manifest_digest_b3 = format!("b3:{}", "A".repeat(64))
        }),
        ("blank-event", |c| c.counted_pcm_events[0] = " ".into()),
        ("duplicate-event", |c| {
            c.counted_pcm_events[1] = c.counted_pcm_events[0].clone();
        }),
        ("missing-event", |c| c.counted_pcm_events.truncate(4)),
    ];
    for (case, mutate) in variants {
        let mut broken = synthetic_counts(5, 1);
        mutate(&mut broken);
        let blocked = evaluate_tripwire(Some(broken.clone()), UnmeasuredReason::NoManifest);
        assert!(blocked.counts.is_none(), "{case}");
        assert_eq!(
            blocked.kill_data_03.fire_kind,
            KillFireKind::UnmeasuredKilled,
            "{case}"
        );
        assert_eq!(
            blocked.kill_data_03.status.test_disposition,
            TestDisposition::OperationallyBlocked,
            "{case}"
        );
        validate_tripwire_evaluation(&blocked).unwrap();
        let mut forged = green.clone();
        forged.counts = Some(broken);
        assert!(validate_tripwire_evaluation(&forged).is_err(), "{case}");
    }
    let mut mismatched = green.clone();
    mismatched.pm3_fired = true;
    assert!(validate_tripwire_evaluation(&mismatched).is_err());
    let mut mismatched = green.clone();
    mismatched.g_data_18.scientific_conclusion = ScientificConclusion::Confirmed;
    assert!(validate_tripwire_evaluation(&mismatched).is_err());
    let mut mismatched = green;
    mismatched
        .counts
        .as_mut()
        .unwrap()
        .matched_formulation_pairs = 0;
    assert!(validate_tripwire_evaluation(&mismatched).is_err());
}

#[test]
fn bd_124_02_unit_dispositions_kill_linkage_unmeasured_and_rule7_rejections() {
    let started = Instant::now();

    // 1. (a)=5, (b)=1 -> G-DATA-18 CriterionMet, both kills NOT-FIRED (CriterionMet, Inconclusive, Continue), no RISK-06.
    let e51 = evaluate_tripwire(Some(synthetic_counts(5, 1)), UnmeasuredReason::NoManifest);
    validate_tripwire_evaluation(&e51).expect("valid e51");
    assert_eq!(e51.g_data_18.test_disposition, TestDisposition::CriterionMet);
    assert!(!e51.pm3_fired && !e51.pm6_fired && !e51.risk_06_proxy_transfer_warning);
    assert_eq!(e51.kill_data_03.fire_kind, KillFireKind::NotFired);
    assert_eq!(e51.kill_wedge_09.fire_kind, KillFireKind::NotFired);
    assert_eq!(e51.kill_data_03.status.portfolio_action, PortfolioAction::Continue);
    assert_eq!(e51.kill_data_03.status, e51.kill_wedge_09.status);

    // 2. (a)=4, (b)=1 -> MEASURED-MISS on both kills as one event (CriterionNotMet, Inconclusive, Shelve), no RISK-06.
    let e41 = evaluate_tripwire(Some(synthetic_counts(4, 1)), UnmeasuredReason::NoManifest);
    validate_tripwire_evaluation(&e41).expect("valid e41");
    assert_eq!(e41.g_data_18.test_disposition, TestDisposition::CriterionNotMet);
    assert!(e41.pm3_fired && !e41.pm6_fired && !e41.risk_06_proxy_transfer_warning);
    assert_eq!(e41.kill_data_03.fire_kind, KillFireKind::MeasuredMiss);
    assert_eq!(e41.kill_wedge_09.fire_kind, KillFireKind::MeasuredMiss);
    assert_eq!(e41.kill_data_03.status.test_disposition, TestDisposition::CriterionNotMet);
    assert_eq!(e41.kill_data_03.status.scientific_conclusion, ScientificConclusion::Inconclusive);
    assert_eq!(e41.kill_data_03.status.portfolio_action, PortfolioAction::Shelve);
    assert_eq!(e41.kill_data_03.status, e41.kill_wedge_09.status);
    assert!(e41.kill_wedge_09.fallback_text.contains("F-E2 unscored"));
    assert!(e41.kill_wedge_09.fallback_text.contains("capped at tooling correctness"));

    // 3. (a)=5, (b)=0 -> G-DATA-18 CriterionNotMet, both kills NOT-FIRED, RISK-06 warning SET.
    let e50 = evaluate_tripwire(Some(synthetic_counts(5, 0)), UnmeasuredReason::NoManifest);
    validate_tripwire_evaluation(&e50).expect("valid e50");
    assert_eq!(e50.g_data_18.test_disposition, TestDisposition::CriterionNotMet);
    assert!(!e50.pm3_fired && e50.pm6_fired && e50.risk_06_proxy_transfer_warning);
    assert_eq!(e50.kill_data_03.fire_kind, KillFireKind::NotFired);
    assert_eq!(e50.kill_wedge_09.fire_kind, KillFireKind::NotFired);

    // 4. No count by month 4 -> G-DATA-18 Pending (NEVER CriterionMet), kills UNMEASURED-KILLED with Unavailable/OperationallyBlocked.
    for (reason, expected_disp) in [
        (UnmeasuredReason::NoManifest, TestDisposition::Unavailable),
        (UnmeasuredReason::CountBlocked, TestDisposition::OperationallyBlocked),
    ] {
        let eu = evaluate_tripwire(None, reason);
        validate_tripwire_evaluation(&eu).expect("valid unmeasured");
        assert_eq!(eu.g_data_18.test_disposition, TestDisposition::Pending);
        assert_ne!(eu.g_data_18.test_disposition, TestDisposition::CriterionMet);
        assert_eq!(eu.kill_data_03.fire_kind, KillFireKind::UnmeasuredKilled);
        assert_eq!(eu.kill_data_03.status.test_disposition, expected_disp);
        assert_eq!(eu.kill_data_03.status, eu.kill_wedge_09.status);
        assert_eq!(eu.estimated_ceiling, ESTIMATED_CEILING_STATEMENT);
    }

    // 5. Rule-7 invalid records MUST be rejected:
    // (i) fired kill with Continue
    let mut bad_cont = e41.clone();
    bad_cont.kill_data_03.status.portfolio_action = PortfolioAction::Continue;
    bad_cont.kill_wedge_09.status.portfolio_action = PortfolioAction::Continue;
    assert!(validate_tripwire_evaluation(&bad_cont).is_err());

    // (ii) fired kill with empty fallback text
    let mut bad_empty = e41.clone();
    bad_empty.kill_data_03.fallback_text.clear();
    assert!(validate_tripwire_evaluation(&bad_empty).is_err());

    // (iii) kill with Disproven
    let mut bad_disp = e41.clone();
    bad_disp.kill_data_03.status.scientific_conclusion = ScientificConclusion::Disproven;
    bad_disp.kill_wedge_09.status.scientific_conclusion = ScientificConclusion::Disproven;
    assert!(validate_tripwire_evaluation(&bad_disp).is_err());

    // (iv) two kills carrying different values
    let mut bad_split = e41.clone();
    bad_split.kill_wedge_09.fire_kind = KillFireKind::NotFired;
    assert!(validate_tripwire_evaluation(&bad_split).is_err());

    // (v) unmeasured kill carrying Pending
    let mut bad_pend = evaluate_tripwire(None, UnmeasuredReason::NoManifest);
    bad_pend.kill_data_03.status.test_disposition = TestDisposition::Pending;
    bad_pend.kill_wedge_09.status.test_disposition = TestDisposition::Pending;
    assert!(validate_tripwire_evaluation(&bad_pend).is_err());

    let line = Line::check("BD-124.02", "dispositions-unit", started)
        .input("fixture", b3(b"bd124-02-dispositions"))
        .render();
    assert!(line.contains("\"bead\":\"BD-124.02\""));
}

/// Property (§56.0 rule 3): seeded generator draws 1,000 count pairs `(a, b)` in `0..=20` plus a
/// 10% share of "no count" cases; verifies kills fire iff `a < 5` (or unrun), `RISK-06` fires iff
/// `b == 0` (or unrun), and every evaluation passes `validate_tripwire_evaluation`.
#[test]
fn bd_124_02_property_random_counts_and_unrun_dispositions_1000_cases() {
    let started = Instant::now();
    let mut rng = Rng::new(SEED_BD_124_02);

    for case in 0..PROP_CASES {
        let is_unrun = rng.below(10) == 0;
        if is_unrun {
            let reason = if rng.below(2) == 0 {
                UnmeasuredReason::NoManifest
            } else {
                UnmeasuredReason::CountBlocked
            };
            let eval = evaluate_tripwire(None, reason);
            validate_tripwire_evaluation(&eval)
                .unwrap_or_else(|e| panic!("seed={SEED_BD_124_02:#x} case={case} unrun invalid: {e}"));
            assert_eq!(eval.g_data_18.test_disposition, TestDisposition::Pending);
            assert_eq!(eval.kill_data_03.fire_kind, KillFireKind::UnmeasuredKilled);
            assert_eq!(eval.kill_wedge_09.fire_kind, KillFireKind::UnmeasuredKilled);
            assert!(eval.risk_06_proxy_transfer_warning);
        } else {
            let a = rng.below(21) as usize;
            let b = rng.below(21) as usize;
            let eval = evaluate_tripwire(Some(synthetic_counts(a, b)), UnmeasuredReason::NoManifest);
            validate_tripwire_evaluation(&eval)
                .unwrap_or_else(|e| panic!("seed={SEED_BD_124_02:#x} case={case} a={a} b={b} invalid: {e}"));
            assert_eq!(
                eval.pm3_fired,
                a < 5,
                "seed={SEED_BD_124_02:#x} case={case} a={a} b={b}: PM-3 mismatch"
            );
            assert_eq!(
                eval.kill_data_03.fire_kind == KillFireKind::MeasuredMiss,
                a < 5
            );
            assert_eq!(eval.kill_data_03.status, eval.kill_wedge_09.status);
            assert_eq!(
                eval.risk_06_proxy_transfer_warning,
                b == 0,
                "seed={SEED_BD_124_02:#x} case={case} a={a} b={b}: RISK-06 mismatch"
            );
            assert_eq!(
                eval.g_data_18.test_disposition == TestDisposition::CriterionMet,
                a >= 5 && b >= 1
            );
        }
    }

    let line = Line::check("BD-124.02", "dispositions-property-1000", started)
        .seed(SEED_BD_124_02)
        .input("cases", b3(format!("cases={PROP_CASES}").as_bytes()))
        .render();
    assert!(line.contains("\"bead\":\"BD-124.02\""));
}
