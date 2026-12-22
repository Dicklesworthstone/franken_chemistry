//! BD-124.03: G-DATA-18 `PD-548` arm both ways live (CGR-06) + `CONTRACT.md` §48.2 readback.
//! - Planted PD-548 (a): `count_tripwire` blind to shared events counts a duplicate reprint, and fails.
//! - Planted PD-548 (b): `count_tripwire` blind to quarantine and curation counts what they exclude, and fails.
//! - Honest: `count_tripwire` over the fixture manifest with known totals passes.
//!
//! All three go through one evaluator and the product's counter. A planted counter sees the fixture with the fields that
//! its defect ignores blanked out.

#![forbid(unsafe_code)]

mod support;

use fchem_packs::licence::LicenseTier;
use fchem_packs::manifest::tripwire::{
    AuditStatus, CurationStatus, FormulationItem, ItemOrigin, PCM_BENCHMARK_THRESHOLD,
    PcmBenchmarkItem, TripwireCounts, TripwireManifest, count_tripwire,
};
use fchem_packs::manifest::{TargetClass, UncertaintyStatus};
use fchem_packs::pack::PackId;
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
    // PLUS a reprint of the first one's measurement under another label and 1 quarantined formulation in the same
    // group (neither may add pairs).
    for (idx, event, fid) in [(1, 1, "PU-1"), (2, 2, "PU-2"), (3, 1, "PU-1-REPRINT")] {
        m.formulations.push(FormulationItem {
            item_id: format!("form-{idx}"),
            formulation_id: fid.to_owned(),
            pack_id: PackId::parse(&format!("fchem-pu-f{idx}")).unwrap(),
            measurement_event_id: format!("ev-form-{event}"),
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

/// The fixture's totals by construction: 4 benchmarks and 1 matched pair.
const FIXTURE_TOTALS: (usize, usize) = (4, 1);

/// A counter passes when it finds the fixture's totals. `Err` holds what it found.
fn evaluate_g_data_18_counter(
    counter: impl Fn(TripwireManifest) -> TripwireCounts,
) -> Result<TripwireCounts, (usize, usize)> {
    let counts = counter(pd548_fixture_manifest());
    let found = (
        counts.admitted_pcm_benchmarks,
        counts.matched_formulation_pairs,
    );
    if found == FIXTURE_TOTALS {
        Ok(counts)
    } else {
        Err(found)
    }
}

/// Planted PD-548 (a): the product's counter, unable to tell that two items report one event.
fn counter_blind_to_reprints(mut m: TripwireManifest) -> TripwireCounts {
    for p in &mut m.pcm_benchmarks {
        p.measurement_event_id = p.item_id.clone();
    }
    for f in &mut m.formulations {
        f.measurement_event_id = f.item_id.clone();
    }
    count_tripwire(&m)
}

/// Planted PD-548 (b): the product's counter, unable to see a quarantine or a missing two-key admission.
fn counter_blind_to_admission(mut m: TripwireManifest) -> TripwireCounts {
    let admitted = CurationStatus::AdmittedTwoKey {
        resolution_id: "ignored".to_owned(),
    };
    for p in &mut m.pcm_benchmarks {
        p.tier = LicenseTier::AttributedFactsBounded;
        p.curation = admitted.clone();
    }
    for f in &mut m.formulations {
        f.tier = LicenseTier::AttributedFactsBounded;
        f.curation = admitted.clone();
    }
    count_tripwire(&m)
}

fn assert_planted_counter_fails(
    stage: &str,
    counter: fn(TripwireManifest) -> TripwireCounts,
    inflated: (usize, usize),
) {
    let started = Instant::now();
    let verdict = evaluate_g_data_18_counter(counter);
    assert_eq!(
        verdict,
        Err(inflated),
        "planted defect not detected (CGR-06): {stage}"
    );
    assert!(
        inflated.0 >= PCM_BENCHMARK_THRESHOLD,
        "{stage}: the planted total must clear the tripwire, or the defect would change nothing"
    );
    let line = Line::check("BD-124.03", stage, started)
        .input("manifest", pd548_fixture_manifest().digest_b3())
        .extra("honest_pcm", FIXTURE_TOTALS.0.to_string())
        .extra("planted_pcm", inflated.0.to_string())
        .extra("honest_pairs", FIXTURE_TOTALS.1.to_string())
        .extra("planted_pairs", inflated.1.to_string())
        .render();
    assert!(line.contains("\"bead\":\"BD-124.03\""));
}

#[test]
fn g_data_18_pd548_planted_reprint_counted_twice_fails() {
    // One reprinted benchmark, and three formulation labels where there are two formulations.
    assert_planted_counter_fails(
        "pd-548-a-reprint-planted",
        counter_blind_to_reprints,
        (5, 3),
    );
}

#[test]
fn g_data_18_pd548_planted_quarantined_or_unadmitted_counted_fails() {
    // The quarantined and the unadmitted benchmark, and the quarantined formulation.
    assert_planted_counter_fails(
        "pd-548-b-quarantined-unadmitted-planted",
        counter_blind_to_admission,
        (6, 3),
    );
}

#[test]
fn g_data_18_honest_manifest_count_passes() {
    let started = Instant::now();
    let counts = evaluate_g_data_18_counter(|m| count_tripwire(&m))
        .unwrap_or_else(|found| panic!("honest count {found:?}, expected {FIXTURE_TOTALS:?}"));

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
