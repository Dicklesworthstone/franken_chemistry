//! BD-038.04: `NetworkModelId` (kind `network`) records are outputs only (DR-X1-6, INV-DATA-14).
//!
//! Unit: model, support, estimator and seed/ensemble receipt each change the id; the support is a set; malformed
//! records refuse, including through the decoder. Structural: no source file other than the record's own module and
//! the crate root names a network model, so no design input (spec, architecture, MWD, BigSMILES) can take one; the
//! `compile_fail` doctest in `src/network.rs` shows a network id cannot stand in for a functionality distribution.
//!
//! Green does NOT prove anything about network maths (gel point, w_sol, ν_e belong to `fchem-rung-network`, M1) or
//! that downstream crates keep the record output-only; it proves the record's identity and this crate's boundary.

mod support;

use fchem_elements::codec;
use fchem_polymer::{
    EnsembleReceipt, NetworkModelId, NetworkModelRecord, PolymerSpecId, SpecError, SupportRef,
};
use std::collections::BTreeSet;
use std::time::Instant;
use support::{Log, peo};

fn spec_ref() -> SupportRef {
    SupportRef::of(&peo().id())
}

fn other_ref() -> SupportRef {
    SupportRef::of(&PolymerSpecId::from_full_bytes([7; 32]))
}

fn base() -> NetworkModelRecord {
    NetworkModelRecord::new(
        "miller-macosko-recursive",
        [spec_ref()],
        "mean-field-expectation",
        EnsembleReceipt::Deterministic,
    )
    .unwrap()
}

#[test]
fn each_hashed_field_changes_the_network_id() {
    let mut log = Log::new("bd038_04_network_fields.jsonl", "BD-038.04");
    let id = base().id();
    assert_eq!(id.kind(), "network");
    assert!(id.display().starts_with("fchem:network:"));
    let with = |model: &str, support: Vec<SupportRef>, estimator: &str, receipt| {
        NetworkModelRecord::new(model, support, estimator, receipt)
            .unwrap()
            .id()
    };
    let digest = [9; 32];
    let variants: Vec<(&str, NetworkModelId)> = vec![
        (
            "model",
            with(
                "kinetic-monte-carlo",
                vec![spec_ref()],
                "mean-field-expectation",
                EnsembleReceipt::Deterministic,
            ),
        ),
        (
            "support-added",
            with(
                "miller-macosko-recursive",
                vec![spec_ref(), other_ref()],
                "mean-field-expectation",
                EnsembleReceipt::Deterministic,
            ),
        ),
        (
            "support-replaced",
            with(
                "miller-macosko-recursive",
                vec![other_ref()],
                "mean-field-expectation",
                EnsembleReceipt::Deterministic,
            ),
        ),
        (
            // Same 32 bytes under a different kind is a different input.
            "support-kind",
            with(
                "miller-macosko-recursive",
                vec![SupportRef::of(&NetworkModelId::from_full_bytes(
                    *peo().id().as_bytes(),
                ))],
                "mean-field-expectation",
                EnsembleReceipt::Deterministic,
            ),
        ),
        (
            "estimator",
            with(
                "miller-macosko-recursive",
                vec![spec_ref()],
                "ensemble-median",
                EnsembleReceipt::Deterministic,
            ),
        ),
        (
            "receipt-seed-1",
            with(
                "miller-macosko-recursive",
                vec![spec_ref()],
                "mean-field-expectation",
                EnsembleReceipt::Seed(1),
            ),
        ),
        (
            "receipt-seed-2",
            with(
                "miller-macosko-recursive",
                vec![spec_ref()],
                "mean-field-expectation",
                EnsembleReceipt::Seed(2),
            ),
        ),
        (
            "receipt-ensemble",
            with(
                "miller-macosko-recursive",
                vec![spec_ref()],
                "mean-field-expectation",
                EnsembleReceipt::Ensemble {
                    members: 64,
                    digest,
                },
            ),
        ),
        (
            "receipt-ensemble-size",
            with(
                "miller-macosko-recursive",
                vec![spec_ref()],
                "mean-field-expectation",
                EnsembleReceipt::Ensemble {
                    members: 65,
                    digest,
                },
            ),
        ),
    ];
    let mut seen = BTreeSet::from([id]);
    for (name, variant) in &variants {
        let started = Instant::now();
        let fresh = seen.insert(*variant);
        log.case(
            &format!("polymer/network/field-{name}"),
            &variant.display(),
            fresh,
            None,
            "expected an id distinct from the base record and every other variant",
            started,
        );
        assert!(fresh, "{name}");
    }
    log.emit();
}

#[test]
fn support_is_a_set() {
    let listed = NetworkModelRecord::new(
        "miller-macosko-recursive",
        [other_ref(), spec_ref(), other_ref()],
        "mean-field-expectation",
        EnsembleReceipt::Seed(42),
    )
    .unwrap();
    let sorted = NetworkModelRecord::new(
        "miller-macosko-recursive",
        [spec_ref(), other_ref()],
        "mean-field-expectation",
        EnsembleReceipt::Seed(42),
    )
    .unwrap();
    assert_eq!(listed.support().len(), 2);
    assert_eq!(listed.id(), sorted.id());
}

#[test]
fn malformed_records_are_refused() {
    let mut log = Log::new("bd038_04_network_refusals.jsonl", "BD-038.04");
    let make = |model: &str, support: Vec<SupportRef>, estimator: &str, receipt| {
        NetworkModelRecord::new(model, support, estimator, receipt)
    };
    let long = "m".repeat(129);
    let cases: Vec<(&str, Result<NetworkModelRecord, SpecError>)> = vec![
        (
            "blank-model",
            make("  ", vec![spec_ref()], "e", EnsembleReceipt::Deterministic),
        ),
        (
            "long-model",
            make(&long, vec![spec_ref()], "e", EnsembleReceipt::Deterministic),
        ),
        (
            "control-estimator",
            make(
                "m",
                vec![spec_ref()],
                "e\u{7}",
                EnsembleReceipt::Deterministic,
            ),
        ),
        (
            "empty-support",
            make("m", vec![], "e", EnsembleReceipt::Deterministic),
        ),
        (
            "empty-ensemble",
            make(
                "m",
                vec![spec_ref()],
                "e",
                EnsembleReceipt::Ensemble {
                    members: 0,
                    digest: [0; 32],
                },
            ),
        ),
    ];
    for (name, result) in &cases {
        let started = Instant::now();
        let ok = matches!(result, Err(SpecError::Field(_)));
        log.case(
            &format!("polymer/network/refuse-{name}"),
            name,
            ok,
            None,
            &format!("expected SpecError::Field; observed {result:?}"),
            started,
        );
        assert!(ok, "{name}: {result:?}");
    }
    log.emit();
}

#[test]
fn record_round_trips_and_the_decoder_refuses_what_new_refuses() {
    let record = NetworkModelRecord::new(
        "miller-macosko-recursive",
        [spec_ref(), other_ref()],
        "mean-field-expectation",
        EnsembleReceipt::Ensemble {
            members: 8,
            digest: [3; 32],
        },
    )
    .unwrap();
    let bytes = codec::encode(&record);
    let back: NetworkModelRecord = codec::decode(&bytes).unwrap();
    assert_eq!(back, record);
    assert_eq!(back.id(), record.id());
    // An invalid support kind can only arrive through bytes: rename "polymer" to "Polymer" in place.
    let at = bytes.windows(7).position(|w| w == b"polymer").unwrap();
    let mut bad_kind = bytes.clone();
    bad_kind[at] = b'P';
    assert!(codec::decode::<NetworkModelRecord>(&bad_kind).is_err());
    // An unsorted support: swap the two 32-byte hashes.
    let (a, b) = (*record.support()[0].bytes(), *record.support()[1].bytes());
    let (pa, pb) = (
        bytes.windows(32).position(|w| w == a).unwrap(),
        bytes.windows(32).position(|w| w == b).unwrap(),
    );
    let mut unsorted = bytes.clone();
    unsorted[pa..pa + 32].copy_from_slice(&b);
    unsorted[pb..pb + 32].copy_from_slice(&a);
    assert!(codec::decode::<NetworkModelRecord>(&unsorted).is_err());
    // A zero-member ensemble refuses on decode as it does on construction: members are the u64 before the digest.
    let digest_at = bytes.windows(32).rposition(|w| w == [3; 32]).unwrap();
    let members_at = bytes[..digest_at]
        .windows(8)
        .rposition(|w| w == 8u64.to_le_bytes())
        .unwrap();
    let mut empty = bytes.clone();
    empty[members_at..members_at + 8].copy_from_slice(&0u64.to_le_bytes());
    assert!(codec::decode::<NetworkModelRecord>(&empty).is_err());
}

#[test]
fn no_design_input_names_a_network_model() {
    // Structural scan of this crate's sources: only the record's module and the crate root (its re-export) may
    // name a network model. A planted mention in any other module is reported with its file.
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut offenders = Vec::new();
    let mut scanned = 0;
    for entry in std::fs::read_dir(&src).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        scanned += 1;
        let text = std::fs::read_to_string(&path).unwrap();
        if offending(&name, &text) {
            offenders.push(name);
        }
    }
    assert!(scanned >= 8, "scanned only {scanned} files");
    assert!(
        offenders.is_empty(),
        "design-input modules name a network model: {offenders:?}"
    );
    // Planted: a spec module that accepted a network id would be caught.
    assert!(offending(
        "spec.rs",
        "pub fn with_network(id: NetworkModelId) {}"
    ));
    assert!(!offending(
        "network.rs",
        "pub type NetworkModelId = Id<NetworkKind>;"
    ));
}

fn offending(file: &str, text: &str) -> bool {
    !matches!(file, "network.rs" | "lib.rs")
        && (text.contains("NetworkModel") || text.contains("NetworkKind"))
}
