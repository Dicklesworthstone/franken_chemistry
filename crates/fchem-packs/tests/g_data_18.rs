//! BD-124.03: G-DATA-18 `PD-548` arm both ways live (CGR-06) + `CONTRACT.md` §48.2 readback.
//! - Planted PD-548 (a): a buggy counter variant that counts a duplicate reprint toward the `>= 5` total fails.
//! - Planted PD-548 (b): a buggy counter variant that counts a quarantined/unadmitted benchmark or pair member fails.
//! - Honest: `count_tripwire` over the fixture manifest with known totals passes.

#![forbid(unsafe_code)]

mod support;

use fchem_packs::licence::LicenseTier;
use fchem_packs::manifest::tripwire::{
    AuditStatus, CurationStatus, FormulationItem, ItemOrigin, PcmBenchmarkItem, TripwireManifest,
    count_tripwire,
};
use fchem_packs::manifest::{TargetClass, UncertaintyStatus};
use fchem_packs::pack::PackId;
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;
use support::Line;

fn pd548_fixture_manifest() -> TripwireManifest {
    let mut m = TripwireManifest::new("g-data-18-pd548-fixture");
    // 4 distinct admitted PCM benchmarks (NOT 5) + 1 duplicate reprint of b1 + 1 quarantined + 1 unadmitted.
    for i in 1..=4 {
        m.pcm_benchmarks.push(PcmBenchmarkItem {
            item_id: format!("pcm-{i}"),
            pack_id: PackId::parse(&format!("fchem-pcm-b{i}")).unwrap(),
            measurement_event_id: format!("ev-pcm-{i}"),
            tier: LicenseTier::AttributedFactsBounded,
            origin: ItemOrigin::Measured,
            curation: CurationStatus::AdmittedTwoKey {
                resolution_id: format!("res-pcm-{i}"),
            },
            audit: AuditStatus::Audited {
                target_class: TargetClass::IndependentEndpoint,
                dependence_group: format!("grp-pcm-{i}"),
            },
            has_dsc: true,
            has_contact_or_effusivity: true,
        });
    }
    // Duplicate reprint of pcm-1 (same measurement_event_id).
    m.pcm_benchmarks.push(PcmBenchmarkItem {
        item_id: "pcm-1-reprint".to_owned(),
        pack_id: PackId::parse("fchem-pcm-b1rep").unwrap(),
        measurement_event_id: "ev-pcm-1".to_owned(),
        tier: LicenseTier::AttributedFactsBounded,
        origin: ItemOrigin::Measured,
        curation: CurationStatus::AdmittedTwoKey {
            resolution_id: "res-pcm-1-rep".to_owned(),
        },
        audit: AuditStatus::Audited {
            target_class: TargetClass::IndependentEndpoint,
            dependence_group: "grp-pcm-1".to_owned(),
        },
        has_dsc: true,
        has_contact_or_effusivity: true,
    });
    // Quarantined PCM benchmark.
    m.pcm_benchmarks.push(PcmBenchmarkItem {
        item_id: "pcm-quar".to_owned(),
        pack_id: PackId::parse("fchem-pcm-quar").unwrap(),
        measurement_event_id: "ev-pcm-quar".to_owned(),
        tier: LicenseTier::QuarantinedNoRedistribute,
        origin: ItemOrigin::Measured,
        curation: CurationStatus::AdmittedTwoKey {
            resolution_id: "res-pcm-quar".to_owned(),
        },
        audit: AuditStatus::Audited {
            target_class: TargetClass::IndependentEndpoint,
            dependence_group: "grp-pcm-quar".to_owned(),
        },
        has_dsc: true,
        has_contact_or_effusivity: true,
    });
    // Unadmitted PCM benchmark.
    m.pcm_benchmarks.push(PcmBenchmarkItem {
        item_id: "pcm-unadm".to_owned(),
        pack_id: PackId::parse("fchem-pcm-unadm").unwrap(),
        measurement_event_id: "ev-pcm-unadm".to_owned(),
        tier: LicenseTier::AttributedFactsBounded,
        origin: ItemOrigin::Measured,
        curation: CurationStatus::Unadmitted,
        audit: AuditStatus::Audited {
            target_class: TargetClass::IndependentEndpoint,
            dependence_group: "grp-pcm-unadm".to_owned(),
        },
        has_dsc: true,
        has_contact_or_effusivity: true,
    });

    // Formulations: 2 admitted formulations in family `pu` under `PROT-DMA-01` (= 1 honest matched pair),
    // PLUS 1 quarantined formulation in the same group (must NOT add pairs!).
    for (idx, fid) in [(1, "PU-1"), (2, "PU-2")] {
        m.formulations.push(FormulationItem {
            item_id: format!("form-{idx}"),
            formulation_id: fid.to_owned(),
            pack_id: PackId::parse(&format!("fchem-pu-f{idx}")).unwrap(),
            measurement_event_id: format!("ev-form-{idx}"),
            polymer_family: "pu".to_owned(),
            protocol_key: "PROT-DMA-01".to_owned(),
            tier: LicenseTier::AttributedFactsBounded,
            origin: ItemOrigin::Measured,
            curation: CurationStatus::AdmittedTwoKey {
                resolution_id: format!("res-f{idx}"),
            },
            audit: AuditStatus::Audited {
                target_class: TargetClass::IndependentEndpoint,
                dependence_group: format!("grp-f{idx}"),
            },
            uncertainty: UncertaintyStatus::Stated,
        });
    }
    m.formulations.push(FormulationItem {
        item_id: "form-quar".to_owned(),
        formulation_id: "PU-QUAR".to_owned(),
        pack_id: PackId::parse("fchem-pu-fquar").unwrap(),
        measurement_event_id: "ev-form-quar".to_owned(),
        polymer_family: "pu".to_owned(),
        protocol_key: "PROT-DMA-01".to_owned(),
        tier: LicenseTier::QuarantinedNoRedistribute,
        origin: ItemOrigin::Measured,
        curation: CurationStatus::AdmittedTwoKey {
            resolution_id: "res-fquar".to_owned(),
        },
        audit: AuditStatus::Audited {
            target_class: TargetClass::IndependentEndpoint,
            dependence_group: "grp-fquar".to_owned(),
        },
        uncertainty: UncertaintyStatus::Stated,
    });
    m
}

/// Planted PD-548 (a) buggy counter: forgets BD-555 event deduplication and counts reprints twice.
fn planted_reprint_counter_pcm_total(m: &TripwireManifest) -> usize {
    m.pcm_benchmarks
        .iter()
        .filter(|p| {
            p.origin == ItemOrigin::Measured
                && p.tier != LicenseTier::QuarantinedNoRedistribute
                && matches!(p.curation, CurationStatus::AdmittedTwoKey { .. })
                && matches!(p.audit, AuditStatus::Audited { .. })
                && p.has_dsc
                && p.has_contact_or_effusivity
        })
        .count()
}

/// Planted PD-548 (b) buggy counter: ignores quarantine & curation gates on benchmarks and pair members.
fn planted_quarantined_unadmitted_counter(m: &TripwireManifest) -> (usize, usize) {
    let mut events = std::collections::BTreeSet::new();
    for p in &m.pcm_benchmarks {
        if p.origin == ItemOrigin::Measured && p.has_dsc && p.has_contact_or_effusivity {
            events.insert(&p.measurement_event_id);
        }
    }
    let mut groups: BTreeMap<(&str, &str), std::collections::BTreeSet<&str>> = BTreeMap::new();
    for f in &m.formulations {
        if f.origin == ItemOrigin::Measured && f.uncertainty == UncertaintyStatus::Stated {
            groups
                .entry((f.polymer_family.as_str(), f.protocol_key.as_str()))
                .or_default()
                .insert(f.formulation_id.as_str());
        }
    }
    let pairs: usize = groups
        .values()
        .map(|s| if s.len() >= 2 { s.len() * (s.len() - 1) / 2 } else { 0 })
        .sum();
    (events.len(), pairs)
}

#[test]
fn g_data_18_pd548_planted_reprint_counted_twice_fails() {
    let started = Instant::now();
    let m = pd548_fixture_manifest();
    let honest = count_tripwire(&m);
    let planted_a = planted_reprint_counter_pcm_total(&m);

    // Honest total is 4 (< 5); planted reprint-counting bug inflates it to 5 (>= 5), which MUST be caught.
    assert_eq!(honest.admitted_pcm_benchmarks, 4);
    assert_ne!(
        planted_a, honest.admitted_pcm_benchmarks,
        "planted defect not detected (CGR-06): PD-548(a) reprint counter agreed with honest count ({honest:?})"
    );
    assert!(
        planted_a >= 5,
        "PD-548(a) planted variant must inflate total to >= 5 (got {planted_a}) to falsify PM-3"
    );

    let line = Line::check("BD-124.03", "pd-548-a-reprint-planted", started)
        .input("manifest", honest.manifest_digest_b3)
        .extra("honest_pcm", honest.admitted_pcm_benchmarks.to_string())
        .extra("planted_pcm", planted_a.to_string())
        .render();
    assert!(line.contains("\"bead\":\"BD-124.03\""));
}

#[test]
fn g_data_18_pd548_planted_quarantined_or_unadmitted_counted_fails() {
    let started = Instant::now();
    let m = pd548_fixture_manifest();
    let honest = count_tripwire(&m);
    let (planted_a, planted_b) = planted_quarantined_unadmitted_counter(&m);

    // Honest is (4, 1); planted ignoring quarantine/curation inflates to (6, 3), which MUST be caught.
    assert_eq!((honest.admitted_pcm_benchmarks, honest.matched_formulation_pairs), (4, 1));
    assert_ne!(
        (planted_a, planted_b),
        (honest.admitted_pcm_benchmarks, honest.matched_formulation_pairs),
        "planted defect not detected (CGR-06): PD-548(b) quarantined/unadmitted counter agreed with honest ({honest:?})"
    );
    assert!(planted_a >= 5 && planted_b > honest.matched_formulation_pairs);

    let line = Line::check("BD-124.03", "pd-548-b-quarantined-unadmitted-planted", started)
        .input("manifest", honest.manifest_digest_b3)
        .extra("honest_pcm", honest.admitted_pcm_benchmarks.to_string())
        .extra("planted_pcm", planted_a.to_string())
        .extra("honest_pairs", honest.matched_formulation_pairs.to_string())
        .extra("planted_pairs", planted_b.to_string())
        .render();
    assert!(line.contains("\"bead\":\"BD-124.03\""));
}

#[test]
fn g_data_18_honest_manifest_count_passes() {
    let started = Instant::now();
    let m = pd548_fixture_manifest();
    let counts = count_tripwire(&m);
    assert_eq!(
        counts.admitted_pcm_benchmarks, 4,
        "honest fixture count (a) expected 4, got {} (excluded={:?})",
        counts.admitted_pcm_benchmarks, counts.excluded
    );
    assert_eq!(
        counts.matched_formulation_pairs, 1,
        "honest fixture count (b) expected 1, got {} (excluded={:?})",
        counts.matched_formulation_pairs, counts.excluded
    );

    let line = Line::check("BD-124.03", "g-data-18-honest-fixture", started)
        .input("manifest", counts.manifest_digest_b3)
        .extra("pcm", counts.admitted_pcm_benchmarks.to_string())
        .extra("pairs", counts.matched_formulation_pairs.to_string())
        .render();
    assert!(line.contains("\"bead\":\"BD-124.03\""));
}

#[test]
fn g_data_18_contract_conformance_readback() {
    let contract = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("CONTRACT.md"),
    )
    .expect("read crates/fchem-packs/CONTRACT.md");
    for needle in [
        "| G-DATA-18 Month-4 tripwire (BD-124.03) |",
        "PD-548",
        "tests/g_data_18.rs::g_data_18_pd548_planted_reprint_counted_twice_fails",
        "tests/g_data_18.rs::g_data_18_pd548_planted_quarantined_or_unadmitted_counted_fails",
        "tests/g_data_18.rs::g_data_18_honest_manifest_count_passes",
    ] {
        assert!(
            contract.contains(needle),
            "crates/fchem-packs/CONTRACT.md missing G-DATA-18 entry `{needle}`"
        );
    }
}
