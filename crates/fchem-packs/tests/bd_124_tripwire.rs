//! BD-124.01 & BD-124.02: G-DATA-18 Month-4 tripwire counter (`PM-3`, `PM-6`), fail-closed audit
//! and licence filtering, R1P-095 matched-formulation-pair rules, 1,000-case reprint property,
//! §54.0 rule 3 & rule 7 dispositions (`KILL-DATA-03` + `KILL-WEDGE-09` as one event, `RISK-06`),
//! and 1,000-case random-count disposition property.

#![forbid(unsafe_code)]

mod support;

use fchem_packs::emit::{emit, material_tsv, place};
use fchem_packs::identity::curation::{Curator, Pair, ReadingKind, TwoKeyExtraction};
use fchem_packs::identity::{
    EventFields, PhysicalMeasurementEvent, Reading, SourceF64, SourceWork, Specimen, WorkType,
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
