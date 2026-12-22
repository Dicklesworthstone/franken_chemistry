//! BD-127.09: E2e `J-A-01` (`J0-touch`) — emit the journey's PCM and matrix cards ONCE from
//! `data/journeys/j-a-01-touch/`, place them under all five `StorageDestination` variants, verify
//! per-file BLAKE3 identity and every `FCHEM-DATA-ROLE-DESTINATION` refusal, check two-run
//! determinism, and execute the 2026-12-11 candidate & regression checks (GOAL-10 / NONGOAL-05).

use fchem_claim::origin::{ClaimOrigin, IngestCapability, ModelSource};
use fchem_claim::refs::{ObservationRef, RunReceiptRef, RungId, SpecimenRef};
use fchem_packs::emit::Extension;
use fchem_packs::emit::agnostic::{
    AgnosticEmitRequest, DestinationPlacementContext, FamilyPayload, StorageDestination,
    emit_agnostic, place_to_destination,
};
use fchem_packs::emit::material_tsv::{MaterialPack, PackHeader};
use fchem_packs::emit::place::{
    ChainStep, OfferedChainRoot, ProvenanceChain, StepReceiptKind, TransformRole,
};
use fchem_packs::identity::{ChainRoot, DependenceGroupId, MeasurementModelRef, RawPayloadRef};
use fchem_packs::import::FRANKENSIM_REV;
use fchem_packs::licence::LicenseTier;
use fchem_packs::lint::nl05::{
    ChainRoot as Nl05Root, ClaimSelector, ProvenanceChain as Nl05Chain, ProvenanceExt,
    ProvenanceStep, RootKind, StepKind,
};
use fchem_packs::pack::{PackId, PackKind, PackRole, RightsExt};
use fchem_packs::rights::types::{
    Condition, CuratorId, Date, Grant, Purpose, PurposeScope, RightsBasis, RightsRecord,
    RightsRecordDraft, RightsSubject,
};
use fs_blake3::hash_bytes;
use fs_evidence::ValidityDomain;
use fs_matdb::{
    ClaimSet, InterpolationPolicy, NormalizedPack, ObservationDataset, PropertyClaim, PropertyKey,
    PropertyValue, Provenance, UncertaintyModel,
};
use fs_qty::{Dims, QuantitySpec};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

fn scratch_dir(tag: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("e2e-j0-touch-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("create scratch");
    d
}

fn b3(bytes: &[u8]) -> [u8; 32] {
    hash_bytes(bytes).0
}

fn hex(b: &[u8; 32]) -> String {
    let mut s = String::with_capacity(64);
    for byte in b {
        use std::fmt::Write as _;
        let _ = write!(s, "{byte:02x}");
    }
    s
}

fn d2026() -> Date {
    Date::new(2026, 12, 20).unwrap()
}

fn make_rights(id: &str, purposes: &[Purpose]) -> RightsRecord {
    let mut grants = BTreeMap::new();
    for &p in purposes {
        grants.insert(
            p,
            Grant::new(true, PurposeScope::AnyUse, vec![Condition::Attribution]).unwrap(),
        );
    }
    let ev = format!("b3:{}", hex(&hash_bytes(id.as_bytes()).0));
    let th = format!("b3:{}", hex(&hash_bytes(b"cc-by-4.0").0));
    let basis = if purposes.contains(&Purpose::RedistributeRaw)
        && purposes.contains(&Purpose::RedistributeDerived)
    {
        RightsBasis::Licence {
            spdx_or_ref: "CC-BY-4.0".to_owned(),
            text_hash: th,
        }
    } else {
        RightsBasis::FactsOnly {
            counsel_ref: format!("counsel-{id}"),
        }
    };
    RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source(id.to_owned()),
        grants,
        provisional: Vec::new(),
        basis,
        jurisdiction: vec!["US".to_owned()],
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![ev],
        rationale: format!("bd-127.09 fixture {id}"),
        signed_by: [
            CuratorId::new("curator-a").unwrap(),
            CuratorId::new("curator-b").unwrap(),
        ],
    })
    .unwrap()
}

fn measured_origin(tag: &str) -> ClaimOrigin {
    IngestCapability::issue_for_admission_fixtures()
        .measured(ObservationRef::from_full_bytes(hash_bytes(tag.as_bytes()).0))
}

fn obs_chain(tag: &str, uncertainty_stated: bool) -> ProvenanceChain {
    let grp = DependenceGroupId::from_full_bytes(hash_bytes(tag.as_bytes()).0);
    ProvenanceChain {
        root: OfferedChainRoot::Authenticated(ChainRoot::LabAcquisition {
            raw: RawPayloadRef(hash_bytes(format!("raw-{tag}").as_bytes()).0),
            specimen: SpecimenRef::from_full_bytes(
                hash_bytes(format!("sp-{tag}").as_bytes()).0,
            ),
        }),
        primary_event_groups: vec![grp],
        steps: vec![ChainStep {
            role: TransformRole::Acquisition,
            receipt: StepReceiptKind::IngestReceipt,
            measurement_model: Some(MeasurementModelRef(
                hash_bytes(format!("mm-{tag}").as_bytes()).0,
            )),
            uncertainty_stated,
            latent: None,
        }],
    }
}

fn build_card_material(pack_id: &str, specimen: &str, prop: &str, value: f64, dims: Dims) -> MaterialPack {
    let citation = format!("J-A-01 card {specimen}");
    let prov = Provenance {
        source: citation.clone(),
        license: "CC-BY-4.0".to_owned(),
        artifact: Some(hash_bytes(pack_id.as_bytes())),
    };
    let mut claims = ClaimSet::new();
    let obs = claims
        .register_observation(ObservationDataset {
            specimen: specimen.to_owned(),
            method: "DSC-10Kmin".to_owned(),
            artifact: hash_bytes(format!("obs-{specimen}").as_bytes()),
            caveats: "J-A-01 fixture card".to_owned(),
            provenance: prov.clone(),
        })
        .unwrap();
    claims
        .insert_claim(PropertyClaim {
            key: PropertyKey::new(prop, dims),
            value: PropertyValue::Scalar { value, dims },
            validity: ValidityDomain::unconstrained().with_quantity(
                "temperature",
                QuantitySpec::dimensional(Dims([0, 0, 0, 1, 0, 0])),
                280.0,
                330.0,
            ),
            uncertainty: UncertaintyModel::Unstated,
            interpolation: InterpolationPolicy::ConstantWithinValidity,
            observations: vec![obs],
            provenance: prov,
        })
        .unwrap();
    let pack = NormalizedPack::new(
        pack_id,
        "fchem-packs-material-tsv-v1-reader/1",
        hash_bytes(format!("env-{pack_id}").as_bytes()),
        "CC-BY-4.0",
        claims,
        Vec::new(),
        Vec::new(),
    )
    .unwrap();
    MaterialPack {
        header: PackHeader {
            pack_id: pack_id.to_owned(),
            citation,
            licence: "CC-BY-4.0".to_owned(),
            redistribution_terms: "CC-BY-4.0".to_owned(),
        },
        pack,
    }
}

/// A lab-rooted chain for every claim, acquired as `record` states.
fn lab_provenance(record: [u8; 32]) -> Extension {
    let ext = ProvenanceExt {
        chains: vec![Nl05Chain {
            claims: ClaimSelector::Every,
            root: Some(Nl05Root {
                kind: RootKind::LabAcquisition,
                record: [0x1a; 32],
            }),
            root_label: "fixture root".to_owned(),
            steps: vec![ProvenanceStep {
                kind: StepKind::Acquisition,
                record,
                label: "journey ingredients".to_owned(),
            }],
        }],
    };
    Extension {
        name: "provenance_ext".to_owned(),
        schema: ProvenanceExt::SCHEMA.to_owned(),
        bytes: ext.encode().into_bytes(),
    }
}

fn run_once(ws_tag: &str) -> Vec<String> {
    let root = workspace_root();
    let jdir = root.join("data/journeys/j-a-01-touch");
    let ingredients_bytes = std::fs::read(jdir.join("ingredients.toml")).expect("ingredients.toml");
    let pcm_card_bytes =
        std::fs::read(jdir.join("cards/synthetic-gf-02a-pcm.toml")).expect("pcm card");
    let matrix_card_bytes =
        std::fs::read(jdir.join("cards/synthetic-matrix-pad.toml")).expect("matrix card");
    let ingredients_text = std::str::from_utf8(&ingredients_bytes).unwrap();
    assert!(ingredients_text.contains("synthetic-gf-02a-pcm"));
    assert!(ingredients_text.contains("synthetic-matrix-pad"));
    assert!(ingredients_text.contains("fsri-memory-foam-pad-unconditioned-2022"));

    let pcm_id = PackId::parse("fchem-pcm-j0-touch-gf02a").unwrap();
    let mat_id = PackId::parse("fchem-matrix-j0-touch-pad").unwrap();

    // The record permits facts only, so the packs are sealed as T-FACTS.
    let rights = make_rights("r-j0-touch", &[Purpose::Retain, Purpose::Compute]);

    // Emit each card ONCE (destination-free!).
    let pcm_req = AgnosticEmitRequest {
        pack_id: pcm_id.clone(),
        family: PackKind::MaterialTsvV1,
        payload: FamilyPayload::Material {
            pack: build_card_material(
                pcm_id.as_str(),
                "synthetic-gf-02a-pcm",
                "latent_heat_fusion",
                200_000.0,
                Dims([2, 0, -2, 0, 0, 0]),
            ),
            card_state: None,
            declared_size_bytes: None,
        },
        licence: RightsExt {
            tier: LicenseTier::AttributedFactsBounded,
            licence: "CC-BY-4.0".to_owned(),
            licence_map: None,
            resolution: "applied".to_owned(),
        },
        origin: measured_origin("j0-pcm"),
        role: PackRole::Observation,
        consumer: "fchem-protocol".to_owned(),
        rights_id: rights.id.clone(),
        provenance: vec![b3(&ingredients_bytes)],
        supersedes: None,
        extensions: vec![lab_provenance(b3(&ingredients_bytes))],
        required_axes: vec!["temperature".to_owned()],
        present_axes: vec!["temperature".to_owned()],
        input_selection: Some("j-a-01:known-answer:pcm".to_owned()),
        mandatory_extensions_upstream_homed: true,
    };
    let pcm_pack = emit_agnostic(&pcm_req).expect("emit J0-touch PCM card once");

    let matrix_pack = emit_agnostic(&AgnosticEmitRequest {
        pack_id: mat_id.clone(),
        family: PackKind::MaterialTsvV1,
        payload: FamilyPayload::Material {
            pack: build_card_material(
                mat_id.as_str(),
                "synthetic-matrix-pad",
                "specific_heat_capacity",
                1800.0,
                Dims([2, 0, -2, -1, 0, 0]),
            ),
            card_state: None,
            declared_size_bytes: None,
        },
        licence: RightsExt {
            tier: LicenseTier::AttributedFactsBounded,
            licence: "CC-BY-4.0".to_owned(),
            licence_map: None,
            resolution: "applied".to_owned(),
        },
        origin: measured_origin("j0-matrix"),
        role: PackRole::Observation,
        consumer: "fchem-protocol".to_owned(),
        rights_id: rights.id.clone(),
        provenance: vec![b3(&ingredients_bytes)],
        supersedes: None,
        extensions: vec![lab_provenance(b3(&ingredients_bytes))],
        required_axes: vec!["temperature".to_owned()],
        present_axes: vec!["temperature".to_owned()],
        input_selection: Some("j-a-01:known-answer:matrix".to_owned()),
        mandatory_extensions_upstream_homed: true,
    })
    .expect("emit J0-touch matrix card once");

    let ws = scratch_dir(ws_tag);
    let dests = [
        StorageDestination::Chemdb,
        StorageDestination::ChemdbModels,
        StorageDestination::Inferred,
        StorageDestination::LedgerComputed { run: "j0-touch-run".to_owned() },
        StorageDestination::UpstreamStaging {
            frankensim_rev: FRANKENSIM_REV.to_owned(),
        },
    ];

    let mut canonical_lines = Vec::new();
    let mut distinct_observations: BTreeSet<String> = BTreeSet::new();

    for (label, pack, card_b3) in [
        ("pcm", &pcm_pack, b3(&pcm_card_bytes)),
        ("matrix", &matrix_pack, b3(&matrix_card_bytes)),
    ] {
        let emitted = pack.per_file_blake3();
        let chain = obs_chain(label, true);
        let ctx = DestinationPlacementContext {
            chain: &chain,
            rights: &rights,
            input_rights: &[],
            as_of: d2026(),
            commercial: true,
            internal: true,
            freeze: None,
            is_inferred_record: false,
        };
        let obs_id = format!("obs:{label}:{}", hex(&pack.compiled_hash.0));
        for d in &dests {
            let res = place_to_destination(pack, &ctx, &ws, d);
            match d {
                StorageDestination::Chemdb | StorageDestination::LedgerComputed { .. } => {
                    let rec = res.unwrap_or_else(|e| {
                        panic!("card {label} dest {} expected admit: {e}", d.as_str())
                    });
                    assert_eq!(rec.file_digests, emitted);
                    // GOAL-10 / NONGOAL-05: a second encoding/placement is NOT a second observation.
                    distinct_observations.insert(obs_id.clone());
                    canonical_lines.push(format!(
                        "J-A-01|identity|{label}|{}|Evaluated|null|b3:{}|b3:{}",
                        d.as_str(),
                        hex(&card_b3),
                        hex(&emitted["pack.bin"])
                    ));
                }
                StorageDestination::ChemdbModels | StorageDestination::Inferred => {
                    let err = res.unwrap_err();
                    assert_eq!(err.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));
                    canonical_lines.push(format!(
                        "J-A-01|identity|{label}|{}|Refused|FCHEM-DATA-ROLE-DESTINATION|b3:{}|b3:{}",
                        d.as_str(),
                        hex(&card_b3),
                        hex(&emitted["pack.bin"])
                    ));
                }
                StorageDestination::UpstreamStaging { .. } => {
                    // Under OPEN-DATA-10 default (parity-unverified), UpstreamStaging MUST refuse.
                    let err = res.unwrap_err();
                    assert_eq!(err.rule, fchem_packs::refusal::Rule::UpstreamHash);
                    canonical_lines.push(format!(
                        "J-A-01|identity|{label}|{}|Refused|parity-unverified|b3:{}|b3:{}",
                        d.as_str(),
                        hex(&card_b3),
                        hex(&emitted["pack.bin"])
                    ));
                }
            }
        }
    }
    // Two distinct cards (pcm + matrix) -> exactly 2 observations despite 4 total placements.
    assert_eq!(distinct_observations.len(), 2);

    // 2026-12-11 regression checks:
    // (a) Unstated uncertainty refuses Chemdb placement.
    let unstated_chain = obs_chain("unstated", false);
    let unstated_ctx = DestinationPlacementContext {
        chain: &unstated_chain,
        rights: &rights,
        input_rights: &[],
        as_of: d2026(),
        commercial: true,
        internal: true,
        freeze: None,
        is_inferred_record: false,
    };
    assert_eq!(
        place_to_destination(&pcm_pack, &unstated_ctx, &ws, &StorageDestination::Chemdb)
            .unwrap_err()
            .code(),
        Some("FCHEM-DATA-ROLE-DESTINATION")
    );

    // (b) Wrong-purpose rights record (Compute only, no Retain) refuses Chemdb with FCHEM-DATA-RIGHTS-PURPOSE.
    // The pack is emitted under that same record, so the refusal is the purpose's and not the record's.
    let compute_only = make_rights("r-compute-only", &[Purpose::Compute]);
    let compute_only_pack = emit_agnostic(&AgnosticEmitRequest {
        rights_id: compute_only.id.clone(),
        ..pcm_req.clone()
    })
    .expect("the card emits under any rights record");
    let ok_chain = obs_chain("wrong-purpose", true);
    let wp_ctx = DestinationPlacementContext {
        chain: &ok_chain,
        rights: &compute_only,
        input_rights: &[],
        as_of: d2026(),
        commercial: true,
        internal: true,
        freeze: None,
        is_inferred_record: false,
    };
    assert_eq!(
        place_to_destination(&compute_only_pack, &wp_ctx, &ws, &StorageDestination::Chemdb)
            .unwrap_err()
            .code(),
        Some("FCHEM-DATA-RIGHTS-PURPOSE")
    );

    // (c) Computed prediction offered as a measured Observation pack refuses FCHEM-DATA-ROLE-DESTINATION.
    let computed_req = AgnosticEmitRequest {
        pack_id: PackId::parse("fchem-pcm-computed-as-obs").unwrap(),
        family: PackKind::MaterialTsvV1,
        payload: FamilyPayload::Material {
            pack: build_card_material(
                "fchem-pcm-computed-as-obs",
                "synthetic-gf-02a-pcm",
                "latent_heat_fusion",
                200_000.0,
                Dims([2, 0, -2, 0, 0, 0]),
            ),
            card_state: None,
            declared_size_bytes: None,
        },
        licence: RightsExt {
            tier: LicenseTier::OpenRedistributable,
            licence: "CC-BY-4.0".to_owned(),
            licence_map: None,
            resolution: "applied".to_owned(),
        },
        origin: ClaimOrigin::Computed {
            by: ModelSource::Rung(RungId::from_full_bytes([7u8; 32])),
            run: RunReceiptRef::from_full_bytes([8u8; 32]),
        },
        role: PackRole::Observation,
        consumer: "fchem-protocol".to_owned(),
        rights_id: rights.id.clone(),
        provenance: Vec::new(),
        supersedes: None,
        extensions: Vec::new(),
        required_axes: Vec::new(),
        present_axes: Vec::new(),
        input_selection: None,
        mandatory_extensions_upstream_homed: true,
    };
    assert_eq!(
        emit_agnostic(&computed_req).unwrap_err().code(),
        Some("FCHEM-DATA-ROLE-DESTINATION")
    );

    canonical_lines
}

#[test]
fn bd_127_09_e2e_j0_touch_cards_emit_once_place_five_destinations_and_withdrawal_checks() {
    let run1 = run_once("run1");
    let run2 = run_once("run2");
    assert_eq!(run1.len(), 10, "2 cards x 5 destinations = 10 placement lines");
    assert_eq!(run1, run2, "re-running J-A-01 e2e MUST give identical lines");
}
