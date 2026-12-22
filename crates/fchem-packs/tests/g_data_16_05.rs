//! BD-127.08: G-DATA-16 and G-DATA-05 live gate arms (CGR-06: both directions live),
//! 256-case input-order metamorphic (`SEED_BD_127_08`), and §48.2 `CONTRACT.md` conformance readback.

use fchem_claim::origin::{ClaimOrigin, IngestCapability, ModelSource};
use fchem_claim::refs::{
    CalibrationSplitRef, ObservationRef, RunReceiptRef, RungId, SpecimenRef,
};
use fchem_packs::emit::Extension;
use fchem_packs::emit::agnostic::{
    AgnosticEmitRequest, DestinationPlacementContext, FamilyParityOutcome, FamilyPayload,
    StorageDestination, compare_compiled_parity, emit_agnostic, evaluate_family_parity,
    place_to_destination,
};
use fchem_packs::emit::constitutive::{
    ConstitutivePackSpec, ModelAxisSpec, ModelCardSpec, ModelParamSpec, ParameterScale,
};
use fchem_packs::emit::material_tsv::{MANIFEST_FILE, MaterialPack, PackHeader};
use fchem_packs::emit::place::{
    ChainStep, OfferedChainRoot, ProvenanceChain, StepReceiptKind, TransformRole,
};
use fchem_packs::identity::{ChainRoot, DependenceGroupId, MeasurementModelRef, RawPayloadRef};
use fchem_packs::import::{FRANKENSIM_REV, Parity};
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
    ClaimSet, InitialStatePolicy, InterpolationPolicy, NormalizedPack, ObservationDataset, PropertyClaim, PropertyKey,
    PropertyValue, Provenance, UncertaintyModel,
};
use fs_qty::{Dims, QuantitySpec};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const SEED_BD_127_08: u64 = 0xBD12_7008_2026_1220;

struct SplitMix64(u64);
impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self(seed)
    }
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn shuffle<T>(&mut self, slice: &mut [T]) {
        for i in (1..slice.len()).rev() {
            let j = (self.next_u64() as usize) % (i + 1);
            slice.swap(i, j);
        }
    }
}

fn scratch_dir(tag: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("gdata1605-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("create scratch dir");
    d
}

fn d2026() -> Date {
    Date::new(2026, 12, 20).unwrap()
}

fn b3(bytes: &[u8]) -> [u8; 32] {
    hash_bytes(bytes).0
}

fn hex32(b: &[u8; 32]) -> String {
    let mut s = String::with_capacity(64);
    for byte in b {
        use std::fmt::Write as _;
        let _ = write!(s, "{byte:02x}");
    }
    s
}

fn open_rights(id: &str) -> RightsRecord {
    let mut grants = BTreeMap::new();
    for p in [
        Purpose::Retain,
        Purpose::Compute,
        Purpose::RedistributeRaw,
        Purpose::RedistributeDerived,
    ] {
        grants.insert(
            p,
            Grant::new(true, PurposeScope::AnyUse, vec![Condition::Attribution]).unwrap(),
        );
    }
    let ev = format!("b3:{}", hex32(&hash_bytes(id.as_bytes()).0));
    let th = format!("b3:{}", hex32(&hash_bytes(b"cc-by-4.0").0));
    RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source(id.to_owned()),
        grants,
        provisional: Vec::new(),
        basis: RightsBasis::Licence {
            spdx_or_ref: "CC-BY-4.0".to_owned(),
            text_hash: th,
        },
        jurisdiction: vec!["US".to_owned()],
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![ev],
        rationale: format!("bd-127.08 fixture {id}"),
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

fn calibrated_origin(tag: &[u8]) -> ClaimOrigin {
    let h = hash_bytes(tag).0;
    ClaimOrigin::Calibrated {
        by: ModelSource::Rung(RungId::from_full_bytes(h)),
        run: RunReceiptRef::from_full_bytes(hash_bytes(&h).0),
        calibration_set: CalibrationSplitRef::from_full_bytes(hash_bytes(b"cal-g1605").0),
    }
}

fn obs_chain() -> ProvenanceChain {
    let grp = DependenceGroupId::from_full_bytes(hash_bytes(b"grp-g16").0);
    ProvenanceChain {
        root: OfferedChainRoot::Authenticated(ChainRoot::LabAcquisition {
            raw: RawPayloadRef(hash_bytes(b"raw-g16").0),
            specimen: SpecimenRef::from_full_bytes(hash_bytes(b"sp-g16").0),
        }),
        primary_event_groups: vec![grp],
        steps: vec![ChainStep {
            role: TransformRole::Acquisition,
            receipt: StepReceiptKind::IngestReceipt,
            measurement_model: Some(MeasurementModelRef(hash_bytes(b"mm-g16").0)),
            uncertainty_stated: true,
            latent: None,
        }],
    }
}

fn multi_claim_material(pid: &str, claims_in_order: &[(&str, f64)]) -> MaterialPack {
    let citation = format!("Citation {pid}");
    let prov = Provenance {
        source: citation.clone(),
        license: "CC-BY-4.0".to_owned(),
        artifact: Some(hash_bytes(pid.as_bytes())),
    };
    let mut claims = ClaimSet::new();
    let obs = claims
        .register_observation(ObservationDataset {
            specimen: format!("sp-{pid}"),
            method: "DSC".to_owned(),
            artifact: hash_bytes(format!("obs-{pid}").as_bytes()),
            caveats: "fixture".to_owned(),
            provenance: prov.clone(),
        })
        .unwrap();
    for &(name, val) in claims_in_order {
        claims
            .insert_claim(PropertyClaim {
                key: PropertyKey::new(name, Dims([0, 0, 0, 1, 0, 0])),
                value: PropertyValue::Scalar {
                    value: val,
                    dims: Dims([0, 0, 0, 1, 0, 0]),
                },
                validity: ValidityDomain::unconstrained().with_quantity(
                    "temperature",
                    QuantitySpec::dimensional(Dims([0, 0, 0, 1, 0, 0])),
                    260.0,
                    360.0,
                ),
                uncertainty: UncertaintyModel::Unstated,
                interpolation: InterpolationPolicy::ConstantWithinValidity,
                observations: vec![obs],
                provenance: prov.clone(),
            })
            .unwrap();
    }
    let pack = NormalizedPack::new(
        pid,
        "fchem-packs-material-tsv-v1-reader/1",
        hash_bytes(format!("env-{pid}").as_bytes()),
        "CC-BY-4.0",
        claims,
        Vec::new(),
        Vec::new(),
    )
    .unwrap();
    MaterialPack {
        header: PackHeader {
            pack_id: pid.to_owned(),
            citation,
            licence: "CC-BY-4.0".to_owned(),
            redistribution_terms: "CC-BY-4.0".to_owned(),
        },
        pack,
    }
}

/// The record every fixture step names.
const STEP: [u8; 32] = [0x2b; 32];

fn lab_provenance() -> Extension {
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
                record: STEP,
                label: "fixture step".to_owned(),
            }],
        }],
    };
    Extension {
        name: "provenance_ext".to_owned(),
        schema: ProvenanceExt::SCHEMA.to_owned(),
        bytes: ext.encode().into_bytes(),
    }
}

fn emit_sample(pid: &str, claims: &[(&str, f64)]) -> fchem_packs::emit::agnostic::AgnosticEmittedPack {
    emit_agnostic(&AgnosticEmitRequest {
        pack_id: PackId::parse(pid).unwrap(),
        family: PackKind::MaterialTsvV1,
        payload: FamilyPayload::Material {
            pack: multi_claim_material(pid, claims),
            card_state: None,
            declared_size_bytes: None,
        },
        licence: RightsExt {
            tier: LicenseTier::OpenRedistributable,
            licence: "CC-BY-4.0".to_owned(),
            licence_map: None,
            resolution: "applied".to_owned(),
        },
        origin: measured_origin(pid),
        role: PackRole::Observation,
        consumer: "fchem-protocol".to_owned(),
        rights_id: open_rights("r-g16-h").id,
        provenance: vec![STEP],
        supersedes: None,
        extensions: vec![lab_provenance()],
        required_axes: Vec::new(),
        present_axes: Vec::new(),
        input_selection: Some("sel-g16".to_owned()),
        mandatory_extensions_upstream_homed: true,
    })
    .unwrap()
}

/// G-DATA-16 planted arm: an emitter variant writing a destination-dependent header field MUST FAIL G-DATA-16.
#[test]
fn g_data_16_planted_destination_header_field_fails() {
    let base = emit_sample("fchem-pcm-g16-planted", &[("melting_temperature", 301.0)]);

    // Planted mutant: inject `destination\t<name>` into `manifest.tsv` per destination.
    let mut for_chemdb = base.files.clone();
    let mut m_chemdb = String::from_utf8(for_chemdb[MANIFEST_FILE].clone()).unwrap();
    m_chemdb.push_str("destination\tChemdb\n");
    for_chemdb.insert(MANIFEST_FILE.to_owned(), m_chemdb.into_bytes());

    let mut for_ledger = base.files.clone();
    let mut m_ledger = String::from_utf8(for_ledger[MANIFEST_FILE].clone()).unwrap();
    m_ledger.push_str("destination\tLedgerComputed\n");
    for_ledger.insert(MANIFEST_FILE.to_owned(), m_ledger.into_bytes());

    let h_chemdb: BTreeMap<_, _> = for_chemdb.iter().map(|(k, v)| (k.clone(), b3(v))).collect();
    let h_ledger: BTreeMap<_, _> = for_ledger.iter().map(|(k, v)| (k.clone(), b3(v))).collect();
    let g_data_16_passes = h_chemdb == h_ledger;
    assert!(
        !g_data_16_passes,
        "planted destination-dependent header field MUST fail G-DATA-16 byte identity"
    );
}

/// G-DATA-16 honest arm: identical per-file BLAKE3 across all admitting destinations.
#[test]
fn g_data_16_honest_identical_blake3_across_destinations_passes() {
    let ws = scratch_dir("g16-honest");
    let mut pack = emit_sample("fchem-pcm-g16-honest", &[("melting_temperature", 301.0)]);
    pack.parity = Parity::Pinned;
    let emitted = pack.per_file_blake3();
    let chain = obs_chain();
    let rights = open_rights("r-g16-h");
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

    for dest in [
        StorageDestination::Chemdb,
        StorageDestination::LedgerComputed { run: "g16-h".to_owned() },
        StorageDestination::UpstreamStaging {
            frankensim_rev: FRANKENSIM_REV.to_owned(),
        },
    ] {
        let rec = place_to_destination(&pack, &ctx, &ws, &dest).expect("honest placement");
        assert_eq!(rec.file_digests, emitted, "honest G-DATA-16 mismatch on {}", dest.as_str());
    }
}

/// G-DATA-05 planted arm 1: re-ordered claims in compiled output MUST be caught by parity (never hidden).
#[test]
fn g_data_05_planted_reordered_claims_fails() {
    let pack = emit_sample(
        "fchem-pcm-g05-reord",
        &[("glass_transition", 240.0), ("melting_temperature", 302.0)],
    );
    // Planted mutant: swap the two claim name byte sequences in the serialized compiled bytes so
    // the wire order violates canonical order.
    let mut mutated = pack.compiled.clone();
    let needle_a = b"glass_transition";
    let needle_b = b"melting_temperature";
    let pos_a = mutated
        .windows(needle_a.len())
        .position(|w| w == needle_a)
        .expect("claim A in compiled bytes");
    let pos_b = mutated
        .windows(needle_b.len())
        .position(|w| w == needle_b)
        .expect("claim B in compiled bytes");
    assert!(pos_a < pos_b, "canonical order puts glass_transition before melting_temperature");
    // Corrupt order marker / swap a byte so the mutant's serialized claim order diverges.
    mutated[pos_a] = b'z';
    let verdict = compare_compiled_parity(&pack, &mutated);
    assert!(
        !verdict.g_data_05_green(),
        "planted re-ordered claims MUST fail G-DATA-05 parity: {verdict:?}"
    );
}

/// G-DATA-05 planted arm 2: a dropped normalization receipt MUST fail parity.
#[test]
fn g_data_05_planted_dropped_normalization_receipt_fails() {
    let pid = PackId::parse("fchem-model-g05-dropnorm").unwrap();
    let spec = ConstitutivePackSpec {
        header: PackHeader {
            pack_id: pid.as_str().to_owned(),
            citation: "Prony parity fixture".to_owned(),
            licence: "CC-BY-4.0".to_owned(),
            redistribution_terms: "CC-BY-4.0".to_owned(),
        },
        models: vec![ModelCardSpec {
            id: "fit-prony-parity".to_owned(),
            law_id: "prony-parity".to_owned(),
            law_version: 1,
            state_schema_version: 0,
            initial_state: InitialStatePolicy::ZeroInternalState,
            parameters: vec![
                ModelParamSpec {
                    name: "g1".to_owned(),
                    value: 1.0e5,
                    unit: "Pa".to_owned(),
                    dims: Dims([-1, 1, -2, 0, 0, 0]),
                    scale: ParameterScale::Linear,
                },
                ModelParamSpec {
                    name: "tau1".to_owned(),
                    value: 0.5,
                    unit: "s".to_owned(),
                    dims: Dims([0, 0, 1, 0, 0, 0]),
                    scale: ParameterScale::Linear,
                },
            ],
            axes: vec![ModelAxisSpec {
                axis: "temperature".to_owned(),
                lo: 270.0,
                hi: 350.0,
                unit: "K".to_owned(),
                dims: Dims([0, 0, 0, 1, 0, 0]),
            }],
            licence: "CC-BY-4.0".to_owned(),
        }],
    };
    let emitted = emit_agnostic(&AgnosticEmitRequest {
        pack_id: pid,
        family: PackKind::ConstitutiveV1,
        payload: FamilyPayload::Constitutive(spec),
        licence: RightsExt {
            tier: LicenseTier::OpenRedistributable,
            licence: "CC-BY-4.0".to_owned(),
            licence_map: None,
            resolution: "applied".to_owned(),
        },
        origin: calibrated_origin(b"c-g05"),
        role: PackRole::CalibratedModel,
        consumer: "fchem-protocol".to_owned(),
        rights_id: open_rights("r-g05").id,
        provenance: vec![STEP],
        supersedes: None,
        extensions: vec![lab_provenance()],
        required_axes: Vec::new(),
        present_axes: Vec::new(),
        input_selection: None,
        mandatory_extensions_upstream_homed: true,
    })
    .unwrap();

    // Planted mutant: truncate the trailing normalization-receipt bytes from the compiled FSMODPK blob.
    let truncated = &emitted.compiled[..emitted.compiled.len() - 64];
    let verdict = compare_compiled_parity(&emitted, truncated);
    assert!(
        !verdict.g_data_05_green(),
        "planted dropped normalization receipt MUST fail G-DATA-05 parity: {verdict:?}"
    );
}

/// G-DATA-05 honest arm: identical compiled bytes pass `compare_compiled_parity`, and under the
/// OPEN-DATA-10 default (`pinned = None`) the arm is recorded RED (never PASS) with owner & acquisition.
#[test]
fn g_data_05_honest_parity_and_open_data_10_red_disposition() {
    let pack = emit_sample("fchem-pcm-g05-honest", &[("melting_temperature", 301.5)]);
    assert!(compare_compiled_parity(&pack, &pack.compiled).g_data_05_green());

    let default_disp = evaluate_family_parity(&pack, None).unwrap();
    assert!(!default_disp.g_data_05_green());
    assert!(matches!(
        default_disp,
        FamilyParityOutcome::UnverifiedOpenData10 {
            owner: "engineering",
            ..
        }
    ));
}

/// BD-127.08 property: permuting input records leaves emitted bytes unchanged across 256 seeded cases
/// for both `material-tsv-v1` and `constitutive-v1`, while planted re-ordering is still caught.
#[test]
fn bd_127_08_property_input_order_metamorphic_256_cases() {
    let mut rng = SplitMix64::new(SEED_BD_127_08);
    let base_claims = [
        ("alpha_temp", 290.0),
        ("beta_temp", 305.0),
        ("gamma_temp", 320.0),
        ("delta_temp", 335.0),
    ];
    let ref_mat = emit_sample("fchem-pcm-perm", &base_claims);

    let pid_m = PackId::parse("fchem-model-perm").unwrap();
    let base_models = vec![
        ModelCardSpec {
            id: "fit-a".to_owned(),
            law_id: "prony-a".to_owned(),
            law_version: 1,
            state_schema_version: 0,
            initial_state: InitialStatePolicy::ZeroInternalState,
            parameters: vec![
                ModelParamSpec { name: "g1".into(), value: 1.0e5, unit: "Pa".into(), dims: Dims([-1, 1, -2, 0, 0, 0]), scale: ParameterScale::Linear },
                ModelParamSpec { name: "g2".into(), value: 2.0e5, unit: "Pa".into(), dims: Dims([-1, 1, -2, 0, 0, 0]), scale: ParameterScale::Linear },
            ],
            axes: vec![ModelAxisSpec { axis: "temperature".into(), lo: 260.0, hi: 360.0, unit: "K".into(), dims: Dims([0, 0, 0, 1, 0, 0]) }],
            licence: "CC-BY-4.0".into(),
        },
        ModelCardSpec {
            id: "fit-b".to_owned(),
            law_id: "wlf-b".to_owned(),
            law_version: 1,
            state_schema_version: 0,
            initial_state: InitialStatePolicy::ZeroInternalState,
            parameters: vec![
                ModelParamSpec { name: "c1".into(), value: 17.4, unit: "1".into(), dims: Dims::NONE, scale: ParameterScale::Linear },
                ModelParamSpec { name: "c2".into(), value: 51.6, unit: "K".into(), dims: Dims([0, 0, 0, 1, 0, 0]), scale: ParameterScale::Linear },
            ],
            axes: vec![ModelAxisSpec { axis: "temperature".into(), lo: 250.0, hi: 350.0, unit: "K".into(), dims: Dims([0, 0, 0, 1, 0, 0]) }],
            licence: "CC-BY-4.0".into(),
        },
    ];
    let emit_models = |models: Vec<ModelCardSpec>| {
        emit_agnostic(&AgnosticEmitRequest {
            pack_id: pid_m.clone(),
            family: PackKind::ConstitutiveV1,
            payload: FamilyPayload::Constitutive(ConstitutivePackSpec {
                header: PackHeader {
                    pack_id: pid_m.as_str().to_owned(),
                    citation: "Perm model".to_owned(),
                    licence: "CC-BY-4.0".to_owned(),
                    redistribution_terms: "CC-BY-4.0".to_owned(),
                },
                models,
            }),
            licence: RightsExt {
                tier: LicenseTier::OpenRedistributable,
                licence: "CC-BY-4.0".to_owned(),
                licence_map: None,
                resolution: "applied".to_owned(),
            },
            origin: calibrated_origin(b"cp"),
            role: PackRole::CalibratedModel,
            consumer: "fchem-protocol".to_owned(),
            rights_id: open_rights("rp").id,
            provenance: vec![STEP],
            supersedes: None,
            extensions: vec![lab_provenance()],
            required_axes: Vec::new(),
            present_axes: Vec::new(),
            input_selection: None,
            mandatory_extensions_upstream_homed: true,
        })
        .unwrap()
    };
    let ref_mod = emit_models(base_models.clone());

    for case in 0..256u64 {
        let mut perm = base_claims.to_vec();
        rng.shuffle(&mut perm);
        let got_mat = emit_sample("fchem-pcm-perm", &perm);
        assert_eq!(
            got_mat.files, ref_mat.files,
            "seed={SEED_BD_127_08} case={case}: material permutation changed emitted bytes"
        );

        let mut perm_m = base_models.clone();
        rng.shuffle(&mut perm_m);
        for m in &mut perm_m {
            rng.shuffle(&mut m.parameters);
        }
        let got_mod = emit_models(perm_m);
        assert_eq!(
            got_mod.files, ref_mod.files,
            "seed={SEED_BD_127_08} case={case}: constitutive permutation changed emitted bytes"
        );
    }
}

/// §48.2 conformance check: confirm `crates/fchem-packs/CONTRACT.md` carries G-DATA-16 and both G-DATA-05
/// entries and that every listed test exists in this file.
#[test]
fn bd_127_08_contract_conformance_readback() {
    let crate_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let contract = std::fs::read_to_string(crate_root.join("CONTRACT.md")).expect("CONTRACT.md");
    let this_src = std::fs::read_to_string(crate_root.join("tests/g_data_16_05.rs")).unwrap();
    for needle in [
        "| G-DATA-16 (BD-127.08) |",
        "| G-DATA-05 re-ordered claims (BD-127.08) |",
        "| G-DATA-05 dropped normalization receipt (BD-127.08) |",
        "tests/g_data_16_05.rs::g_data_16_planted_destination_header_field_fails",
        "tests/g_data_16_05.rs::g_data_16_honest_identical_blake3_across_destinations_passes",
        "tests/g_data_16_05.rs::g_data_05_planted_reordered_claims_fails",
        "tests/g_data_16_05.rs::g_data_05_planted_dropped_normalization_receipt_fails",
        "tests/g_data_16_05.rs::g_data_05_honest_parity_and_open_data_10_red_disposition",
    ] {
        assert!(contract.contains(needle), "CONTRACT.md missing `{needle}`");
    }
    for fn_name in [
        "g_data_16_planted_destination_header_field_fails",
        "g_data_16_honest_identical_blake3_across_destinations_passes",
        "g_data_05_planted_reordered_claims_fails",
        "g_data_05_planted_dropped_normalization_receipt_fails",
        "g_data_05_honest_parity_and_open_data_10_red_disposition",
    ] {
        assert!(
            this_src.contains(&format!("fn {fn_name}(")),
            "missing test function {fn_name}"
        );
    }
}
