//! `FW-50.05` — Deterministic emission & verification of the first four real `CC-BY-4.0`
//! literature-measured `material-tsv-v1` packs into `data/chemdb/` (`T-OPEN`, `NL-01..NL-08` clean).
//!
//! - Uses `fchem_packs::emit::emit` + `place` through the exact `fs-matdb` reader/writer roundtrip.
//! - Resolves verbatim `"CC-BY-4.0"` through `data/chemreg/licence-map.toml` (two-curator `Applied`).
//! - Excludes only `D1` (`PUF-PCM5.0.cp_apparent`, `5242 J/kg/K` prose unit typo in `PMC6212961.xml`;
//!   see `docs/delivery/FW-50/ANOMALIES.md`) as `FCHEM-CLM-ANOMALY-OPEN`, leaving the immutable
//!   `FW-50.03` staged file under `docs/delivery/FW-50/staged-packs/` untouched.
//! - Normal `cargo test` runs read-only against `data/chemdb/` and verifies that every committed pack
//!   (once placed) is **byte-identical** to `emit(&req).files`, plus checks planted-negative refusals
//!   (`NL-01` computed origin & `T-QUARANTINE` placement refusal).
//! - Set `FCHEM_FW50_PLACE_DIR=<abs-or-rel-dir>` to materialize the 4 emitted pack directories.

#![forbid(unsafe_code)]

mod support;

use fchem_claim::IngestCapability;
use fchem_claim::refs::ObservationRef;
use fchem_packs::emit::material_tsv::{self, MANIFEST_FILE, SOURCE_FILE, TsvFiles};
use fchem_packs::emit::{EmitRequest, EmittedPack, Extension, check_place, emit, place};
use fchem_packs::licence::LicenseTier;
use fchem_packs::licence::map::{LicenceMap, Resolution};
use fchem_packs::lint::nl05::{
    ChainRoot, ClaimSelector, ProvenanceChain, ProvenanceExt, ProvenanceStep, RootKind, StepKind,
};
use fchem_packs::pack::{PackId, PackKind, PackRole, RightsExt};
use std::collections::BTreeMap;
use std::path::Path;
use support::{computed, scratch, tree, workspace};

struct PackSpec {
    pack_id: &'static str,
    doi: &'static str,
    pmcid: &'static str,
    consumer: &'static str,
    pmc_xml_b3: &'static str,
    staged_props_b3: &'static str,
    expected_claims: usize,
    expected_obs: usize,
    drop_d1_cp_apparent: bool,
}

const SPECS: [PackSpec; 4] = [
    PackSpec {
        pack_id: "fchem-pcm-ma11101896",
        doi: "10.3390/ma11101896",
        pmcid: "PMC6212961",
        consumer: "fs-matdb material card (J-A-01 CC-BY-4.0 PCM foam anchor)",
        pmc_xml_b3: "2a19a2f4e24fc5e69270d804331b8728e013a4521145232072febe87411cba20",
        staged_props_b3: "eefbcecb5921498c173909aa50dbfa5e5fb9ea93232a90184cc2094c91d9c7b4",
        expected_claims: 87,
        expected_obs: 30,
        drop_d1_cp_apparent: true,
    },
    PackSpec {
        pack_id: "fchem-pcm-polym13121987",
        doi: "10.3390/polym13121987",
        pmcid: "PMC8235355",
        consumer: "fs-matdb material card (J-A-01 CC-BY-4.0 recycled-PE/paraffin foam anchor)",
        pmc_xml_b3: "fee5d8b32da951912fe4123dcf638061a936d3404cac7e8f68e3d6c958a8992c",
        staged_props_b3: "3ad4073cd058c7e370ff083e127818d36e6b265de84e21a0e990f6b62bd7e37c",
        expected_claims: 75,
        expected_obs: 17,
        drop_d1_cp_apparent: false,
    },
    PackSpec {
        pack_id: "fchem-pu-polym13081255",
        doi: "10.3390/polym13081255",
        pmcid: "PMC8069015",
        consumer: "fs-matdb material card (J-B-01 CC-BY-4.0 bio-PU thermoset network anchor)",
        pmc_xml_b3: "ed5571e7f189bb37de35a4c778b4d53c38e5bf2de08e925e1fc4bfed1cd5b785",
        staged_props_b3: "043594e9f0c4b9f4c8a29f527a140273c8e74fb5a68896efac87e27c14c506fe",
        expected_claims: 77,
        expected_obs: 36,
        drop_d1_cp_apparent: false,
    },
    PackSpec {
        pack_id: "fchem-pu-ijms23147904",
        doi: "10.3390/ijms23147904",
        pmcid: "PMC9319899",
        consumer: "fs-matdb material card (J-B-01 CC-BY-4.0 sucrose-crosslinked PU DMA anchor)",
        pmc_xml_b3: "52c145e06bf87aee6c92b81692d9d5182b2b9e4e431818ece91ad0fabb71e06c",
        staged_props_b3: "45262956ee08ae03ecadf1e894cd610d5ab42adadbe39a059aed03b70cf47bcd",
        expected_claims: 105,
        expected_obs: 38,
        drop_d1_cp_apparent: false,
    },
];

fn hex32(h: &str) -> [u8; 32] {
    assert_eq!(h.len(), 64, "expected 64-hex digest, got {h:?}");
    let mut out = [0u8; 32];
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(&h[2 * i..2 * i + 2], 16).expect("valid lowercase hex");
    }
    out
}

fn build_pack(ws: &Path, map: &LicenceMap, spec: &PackSpec) -> EmittedPack {
    let dir = ws.join("docs/delivery/FW-50/staged-packs").join(spec.pack_id);
    let manifest_bytes = std::fs::read(dir.join(MANIFEST_FILE)).expect("read manifest.tsv");
    let raw_props = std::fs::read_to_string(dir.join(SOURCE_FILE)).expect("read properties.tsv");
    let actual_props_b3 = fs_blake3::hash_bytes(raw_props.as_bytes()).to_hex();
    assert_eq!(
        actual_props_b3, spec.staged_props_b3,
        "staged properties.tsv hash changed for {}",
        spec.pack_id
    );

    let props_text = if spec.drop_d1_cp_apparent {
        let mut kept = Vec::new();
        let mut dropped = 0usize;
        for line in raw_props.lines() {
            if line.starts_with("scalar\tPUF-PCM5.0.cp_apparent\t")
                || line.starts_with("uncertainty\tPUF-PCM5.0.cp_apparent\t")
            {
                dropped += 1;
            } else {
                kept.push(line);
            }
        }
        assert_eq!(dropped, 2, "expected exactly 2 D1 lines to drop");
        format!("{}\n", kept.join("\n"))
    } else {
        raw_props
    };

    let mut files = BTreeMap::new();
    files.insert(MANIFEST_FILE.to_owned(), manifest_bytes);
    files.insert(SOURCE_FILE.to_owned(), props_text.into_bytes());
    let tsv = TsvFiles { files };
    let material = material_tsv::read(&tsv).unwrap_or_else(|e| panic!("{}: {e}", spec.pack_id));
    let n_claims = material.pack.claims().claims_ordered().count();
    let n_obs = material.pack.claims().observation_ids().count();
    assert_eq!(n_claims, spec.expected_claims, "{} claims", spec.pack_id);
    assert_eq!(n_obs, spec.expected_obs, "{} obs", spec.pack_id);

    let resolved = map.resolve(&material.header.licence);
    assert_eq!(
        resolved.tier,
        LicenseTier::OpenRedistributable,
        "{} must resolve to T-OPEN",
        spec.pack_id
    );
    let resolution = match resolved.resolution {
        Resolution::Applied { signatures } => format!("applied ({signatures} curators)"),
        other => panic!("{} unexpected licence resolution: {other:?}", spec.pack_id),
    };

    let root_bytes = hex32(spec.pmc_xml_b3);
    let step_bytes = hex32(spec.staged_props_b3);
    let prov = ProvenanceExt {
        chains: vec![ProvenanceChain {
            claims: ClaimSelector::Every,
            root: Some(ChainRoot {
                kind: RootKind::LabAcquisition,
                record: root_bytes,
            }),
            root_label: format!(
                "DOI {} ({}) CC-BY-4.0 VoR measured publication",
                spec.doi, spec.pmcid
            ),
            steps: vec![ProvenanceStep {
                kind: StepKind::ObservableExtraction,
                record: step_bytes,
                label: "Two-curator material-tsv-v1 transcription (FW-50.03/04 + subagent 2b91487a)"
                    .to_owned(),
            }],
        }],
    };
    let prov_bytes = prov.encode().into_bytes();
    assert!(
        !String::from_utf8_lossy(&prov_bytes).contains("10.1016"),
        "provenance_ext.bin must never contain quarantined DOI text"
    );

    let origin = IngestCapability::issue_for_admission_fixtures()
        .measured(ObservationRef::from_full_bytes(root_bytes));

    let req = EmitRequest {
        pack_id: PackId::parse(spec.pack_id).expect("pack_id"),
        kind: PackKind::MaterialTsvV1,
        role: PackRole::Observation,
        origin,
        consumer: spec.consumer.to_owned(),
        supersedes: None,
        rights: RightsExt {
            tier: resolved.tier,
            licence: material.header.licence.clone(),
            licence_map: Some(map.digest()),
            resolution,
        },
        material,
        extensions: vec![Extension {
            name: "provenance_ext".to_owned(),
            schema: ProvenanceExt::SCHEMA.to_owned(),
            bytes: prov_bytes,
        }],
        card_state: None,
    };

    let emitted = emit(&req).unwrap_or_else(|e| panic!("emit {}: {e}", spec.pack_id));
    // Determinism check: identical request emits byte-identical output.
    let emitted_again = emit(&req).expect("emit deterministic");
    assert_eq!(emitted, emitted_again, "{} determinism", spec.pack_id);
    emitted
}

#[test]
fn fw50_05_emit_and_verify_four_ccby_packs_and_planted_negatives() {
    let ws = workspace();
    let map = LicenceMap::load(&ws.join("data/chemreg/licence-map.toml")).expect("licence map");
    let place_target = std::env::var_os("FCHEM_FW50_PLACE_DIR").map(std::path::PathBuf::from);
    let tmp_dest = scratch("fw50-05-emit-check").join("data/chemdb");

    let mut total_claims = 0usize;
    let mut total_obs = 0usize;
    for spec in &SPECS {
        let emitted = build_pack(&ws, &map, spec);
        // Verify check_place passes cleanly into a scratch chemdb partition.
        check_place(&emitted, &tmp_dest)
            .unwrap_or_else(|e| panic!("check_place {}: {e}", spec.pack_id));
        let scratch_dir = place(&emitted, &tmp_dest).expect("place scratch");
        assert_eq!(tree(&scratch_dir), emitted.files);

        if let Some(ref dst) = place_target {
            let pdir = dst.join(spec.pack_id);
            if !pdir.exists() {
                place(&emitted, dst)
                    .unwrap_or_else(|e| panic!("place {} into {}: {e}", spec.pack_id, dst.display()));
            }
            assert_eq!(
                tree(&pdir),
                emitted.files,
                "placed {} diverges from emit()",
                spec.pack_id
            );
        }

        // Assert exact byte-for-byte reproducibility against committed data/chemdb/<pack_id>!
        // Only skip when caller explicitly targets an alternate FCHEM_FW50_PLACE_DIR.
        if place_target.is_none() {
            let committed = ws.join("data/chemdb").join(spec.pack_id);
            assert!(
                committed.is_dir(),
                "expected sealed pack directory data/chemdb/{} to exist (no silent skip)",
                spec.pack_id
            );
            assert_eq!(
                tree(&committed),
                emitted.files,
                "committed data/chemdb/{} must match emit() byte-for-byte",
                spec.pack_id
            );
        }

        total_claims += spec.expected_claims;
        total_obs += spec.expected_obs;
    }
    assert_eq!(total_claims, 344);
    assert_eq!(total_obs, 121);

    // Planted negative 1 (NL-01): Computed origin rejected for PackRole::Observation.
    let s0 = &SPECS[0];
    let dir0 = ws.join("docs/delivery/FW-50/staged-packs").join(s0.pack_id);
    let tsv0 = material_tsv::read_dir(&dir0).expect("read_dir");
    let mat0 = material_tsv::read(&tsv0).expect("read");
    let bad_req = EmitRequest {
        pack_id: PackId::parse(s0.pack_id).expect("id"),
        kind: PackKind::MaterialTsvV1,
        role: PackRole::Observation,
        origin: computed(7),
        consumer: s0.consumer.to_owned(),
        supersedes: None,
        rights: RightsExt {
            tier: LicenseTier::OpenRedistributable,
            licence: mat0.header.licence.clone(),
            licence_map: Some(map.digest()),
            resolution: "applied (2 curators)".to_owned(),
        },
        material: mat0,
        extensions: vec![],
        card_state: None,
    };
    assert!(
        emit(&bad_req).is_err(),
        "planted NL-01 computed origin must be refused"
    );

    // Planted negative 2: T-QUARANTINE pack placement into data/chemdb refused.
    let mut quar_pack = build_pack(&ws, &map, &SPECS[1]);
    quar_pack.tier = LicenseTier::QuarantinedNoRedistribute;
    assert!(
        check_place(&quar_pack, &tmp_dest).is_err(),
        "planted T-QUARANTINE placement must be refused"
    );
}
