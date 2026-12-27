//! BD-127.01–.04 unit & 256-case property tests for destination-free `emit_agnostic` across
//! `material-tsv-v1`, `interface-tsv-v1` (FSINTPK), and `constitutive-v1` (FSMODPK).
//!
//! Seeds (logged in delivery §56.0 JSON-lines):
//! - `SEED_BD_127_01`: `0xBD12_7001_2026_1220`
//! - `SEED_BD_127_02`: `0xBD12_7002_2026_1220`
//! - `SEED_BD_127_03`: `0xBD12_7003_2026_1220`
//! - `SEED_BD_127_04`: `0xBD12_7004_2026_1220`

use fchem_claim::origin::{ClaimOrigin, IngestCapability, ModelSource};
use fchem_claim::refs::{CalibrationSplitRef, ObservationRef, RunReceiptRef, RungId};
use fchem_packs::emit::agnostic::{
    AgnosticEmitRequest, FamilyPayload, MAX_MATERIAL_PACK_BYTES, emit_agnostic,
};
use fchem_packs::emit::constitutive::{
    self, ConstitutivePackSpec, MAX_CONSTITUTIVE_AXES, MAX_CONSTITUTIVE_MODELS,
    MAX_CONSTITUTIVE_PARAMETERS, MODELS_FILE, ModelAxisSpec, ModelCardSpec, ModelParamSpec,
    ParameterScale,
};
use fchem_packs::emit::interface_tsv::{self, INTERFACE_FILE, InterfacePackSpec};
use fchem_packs::emit::material_tsv::{MANIFEST_FILE, MaterialPack, PackHeader, TsvFiles};
use fchem_packs::emit::{EmitRequest, Extension, emit};
use fchem_packs::licence::LicenseTier;
use fchem_packs::lint::nl05::{
    ChainRoot as Nl05Root, ClaimSelector, ProvenanceChain as Nl05Chain, ProvenanceExt,
    ProvenanceStep, RootKind, StepKind,
};
use fchem_packs::pack::{PackId, PackKind, PackRole, RightsExt};
use fchem_packs::refusal::Rule;
use fchem_packs::rights::types::RightsRecordId;
use fchem_registry::{Chemistry, FormulationId, MaterialState, PhaseTag, ProcessRouteId};
use fs_blake3::hash_bytes;
use fs_evidence::ValidityDomain;
use fs_matdb::{
    ClaimSet, InitialStatePolicy, InterpolationPolicy, MaterialStateId, NormalizedModelPack,
    NormalizedPack, ObservationDataset, PropertyClaim, PropertyKey, PropertyValue, Provenance,
    SurfaceSpec, SystemContext, UncertaintyModel,
};
use fs_qty::{Dims, QuantitySpec};
use std::collections::BTreeMap;

const SEED_BD_127_01: u64 = 0xBD12_7001_2026_1220;
const SEED_BD_127_02: u64 = 0xBD12_7002_2026_1220;
const SEED_BD_127_03: u64 = 0xBD12_7003_2026_1220;
const SEED_BD_127_04: u64 = 0xBD12_7004_2026_1220;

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
    fn range(&mut self, lo: usize, hi: usize) -> usize {
        lo + (self.next_u64() as usize % (hi - lo + 1))
    }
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
        calibration_set: CalibrationSplitRef::from_full_bytes(hash_bytes(&[h[0]; 32]).0),
    }
}

fn make_material_pack(pack_id: &str, prop_name: &str, value: f64, dims: Dims) -> MaterialPack {
    let citation = format!("Fixture citation for {pack_id}");
    let prov = Provenance {
        source: citation.clone(),
        license: "CC-BY-4.0".to_owned(),
        artifact: Some(hash_bytes(pack_id.as_bytes())),
    };
    let mut claims = ClaimSet::new();
    let obs = claims
        .register_observation(ObservationDataset {
            specimen: format!("specimen-{pack_id}"),
            method: "DSC-10Kmin".to_owned(),
            artifact: hash_bytes(format!("obs-{pack_id}").as_bytes()),
            caveats: "fixture".to_owned(),
            provenance: prov.clone(),
        })
        .expect("register observation");
    claims
        .insert_claim(PropertyClaim {
            key: PropertyKey::new(prop_name, dims),
            value: PropertyValue::Scalar { value, dims },
            validity: ValidityDomain::unconstrained().with_quantity(
                "temperature",
                QuantitySpec::dimensional(Dims([0, 0, 0, 1, 0, 0])),
                280.0,
                340.0,
            ),
            uncertainty: UncertaintyModel::Unstated,
            interpolation: InterpolationPolicy::ConstantWithinValidity,
            observations: vec![obs],
            provenance: prov,
        })
        .expect("insert claim");
    let pack = NormalizedPack::new(
        pack_id,
        "fchem-packs-material-tsv-v1-reader/1",
        hash_bytes(format!("env-{pack_id}").as_bytes()),
        "CC-BY-4.0",
        claims,
        Vec::new(),
        Vec::new(),
    )
    .expect("normalized pack");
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

/// The record every fixture step names.
const STEP: [u8; 32] = [0x2b; 32];

fn rights_id(tag: &[u8]) -> RightsRecordId {
    RightsRecordId::parse(format!("b3:{}", hash_bytes(tag).to_hex())).unwrap()
}

fn lab_provenance() -> Extension {
    provenance_from(RootKind::LabAcquisition)
}

/// One chain for every claim, from a root of `kind` through one acquisition step.
fn provenance_from(kind: RootKind) -> Extension {
    let ext = ProvenanceExt {
        chains: vec![Nl05Chain {
            claims: ClaimSelector::Every,
            root: Some(Nl05Root {
                kind,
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

fn open_rights_ext() -> RightsExt {
    RightsExt {
        tier: LicenseTier::OpenRedistributable,
        licence: "CC-BY-4.0".to_owned(),
        licence_map: None,
        resolution: "applied".to_owned(),
    }
}

fn sample_surface(chem: &str, frame: &str, rev: u32) -> SurfaceSpec {
    SurfaceSpec {
        material: MaterialStateId {
            chemistry: chem.to_owned(),
            phase: "solid".to_owned(),
            process: "molded".to_owned(),
            revision: rev,
        },
        texture_frame: frame.to_owned(),
    }
}

fn sample_context(history: &str) -> SystemContext {
    SystemContext {
        medium: "dry-air".to_owned(),
        third_body: None,
        environment: "298K-50pctRH".to_owned(),
        history: history.to_owned(),
    }
}

fn prony_spec(pack_id: &str, n_models: usize, n_params_each: usize, n_axes_each: usize) -> ConstitutivePackSpec {
    let mut models = Vec::with_capacity(n_models);
    for m in 0..n_models {
        let mut parameters = Vec::with_capacity(n_params_each);
        for p in 0..n_params_each {
            parameters.push(ModelParamSpec {
                name: format!("g_{p}"),
                value: 1.0e5 * (p as f64 + 1.0) + (m as f64),
                unit: "Pa".to_owned(),
                dims: Dims([-1, 1, -2, 0, 0, 0]),
                scale: ParameterScale::Linear,
            });
        }
        let mut axes = Vec::with_capacity(n_axes_each);
        for a in 0..n_axes_each {
            axes.push(ModelAxisSpec {
                axis: format!("axis_{a}"),
                lo: 250.0 + a as f64,
                hi: 350.0 + a as f64,
                unit: "K".to_owned(),
                dims: Dims([0, 0, 0, 1, 0, 0]),
            });
        }
        models.push(ModelCardSpec {
            id: format!("m{m}"),
            law_id: format!("prony-viscoelastic-m{m}"),
            law_version: 1,
            state_schema_version: 0,
            initial_state: InitialStatePolicy::ZeroInternalState,
            parameters,
            axes,
            licence: "CC-BY-4.0".to_owned(),
        });
    }
    ConstitutivePackSpec {
        header: PackHeader {
            pack_id: pack_id.to_owned(),
            citation: format!("Prony fixture {pack_id}"),
            licence: "CC-BY-4.0".to_owned(),
            redistribution_terms: "CC-BY-4.0".to_owned(),
        },
        models,
    }
}

#[test]
fn bd_127_01_unit_lints_destination_free_and_deterministic() {
    // 1. NL-02 pack id break refused.
    assert_eq!(
        PackId::parse("seed-not-fchem").unwrap_err().rule,
        Rule::PackId
    );

    let pid = PackId::parse("fchem-pcm-bd127-unit").unwrap();
    let mat = make_material_pack(pid.as_str(), "specific_heat_capacity", 2100.0, Dims([2, 0, -2, -1, 0, 0]));
    let base_req = AgnosticEmitRequest {
        pack_id: pid.clone(),
        family: PackKind::MaterialTsvV1,
        payload: FamilyPayload::Material {
            pack: mat,
            card_state: None,
            declared_size_bytes: None,
        },
        licence: open_rights_ext(),
        origin: measured_origin("bd127-01"),
        role: PackRole::Observation,
        consumer: "fchem-protocol".to_owned(),
        rights_id: rights_id(b"rights-1"),
        provenance: vec![STEP],
        supersedes: None,
        extensions: vec![lab_provenance()],
        required_axes: vec!["temperature".to_owned(), "heating_rate".to_owned()],
        present_axes: vec!["temperature".to_owned(), "heating_rate".to_owned()],
        input_selection: None,
        mandatory_extensions_upstream_homed: true,
    };

    // 2. Missing consumer (INV-DATA-07) refused.
    let mut no_cons = base_req.clone();
    no_cons.consumer = "   ".to_owned();
    assert_eq!(emit_agnostic(&no_cons).unwrap_err().rule, Rule::ConsumerMissing);

    // 3. Missing mandatory axis refuses FCHEM-DATA-AXES-MISSING.
    let mut no_axis = base_req.clone();
    no_axis.present_axes = vec!["temperature".to_owned()];
    let err_axis = emit_agnostic(&no_axis).unwrap_err();
    assert_eq!(err_axis.rule, Rule::AxesMissing);
    assert_eq!(err_axis.code(), Some("FCHEM-DATA-AXES-MISSING"));

    // 4. Family-limit breach refuses FCHEM-DATA-EMIT-FAMILY-LIMIT.
    let mut too_big = base_req.clone();
    if let FamilyPayload::Material {
        ref mut declared_size_bytes,
        ..
    } = too_big.payload
    {
        *declared_size_bytes = Some(MAX_MATERIAL_PACK_BYTES + 1);
    }
    let err_lim = emit_agnostic(&too_big).unwrap_err();
    assert_eq!(err_lim.rule, Rule::EmitFamilyLimit);
    assert_eq!(err_lim.code(), Some("FCHEM-DATA-EMIT-FAMILY-LIMIT"));

    // 5. Grammar violation refuses FCHEM-DATA-EMIT-GRAMMAR.
    let mut bad_lic = base_req.clone();
    bad_lic.licence.licence = "MIT".to_owned();
    let err_gram = emit_agnostic(&bad_lic).unwrap_err();
    assert_eq!(err_gram.rule, Rule::EmitGrammar);
    assert_eq!(err_gram.code(), Some("FCHEM-DATA-EMIT-GRAMMAR"));

    // 6. Destination-free emit is byte-identical across calls on one request.
    let first = emit_agnostic(&base_req).expect("first emit");
    let second = emit_agnostic(&base_req).expect("second emit");
    assert_eq!(first, second);
    first.verify_compiled().expect("from_bytes_verified");
}

#[test]
fn bd_127_01_property_three_families_emit_and_verify_256_cases() {
    let mut rng = SplitMix64::new(SEED_BD_127_01);
    for case in 0..256u64 {
        let fam_idx = case % 3;
        let pid = PackId::parse(&format!("fchem-mix-prop-{case}")).unwrap();
        let val = 100.0 + (rng.next_u64() % 5000) as f64 * 0.25;
        let (family, payload, origin, role) = match fam_idx {
            0 => (
                PackKind::MaterialTsvV1,
                FamilyPayload::Material {
                    pack: make_material_pack(pid.as_str(), "thermal_conductivity", val * 1e-4, Dims([1, 1, -3, -1, 0, 0])),
                    card_state: None,
                    declared_size_bytes: None,
                },
                measured_origin(&format!("m-{case}")),
                PackRole::Observation,
            ),
            1 => (
                PackKind::InterfaceTsvV1,
                FamilyPayload::Interface(InterfacePackSpec {
                    material: make_material_pack(pid.as_str(), "contact_conductance", val, Dims([0, 1, -3, -1, 0, 0])),
                    surface_a: sample_surface(&format!("probe-{case}"), "frame-a", 1),
                    surface_b: sample_surface(&format!("foam-{case}"), "frame-b", 1),
                    context: sample_context(&format!("cycle-{case}")),
                }),
                measured_origin(&format!("i-{case}")),
                PackRole::Observation,
            ),
            _ => (
                PackKind::ConstitutiveV1,
                FamilyPayload::Constitutive(prony_spec(pid.as_str(), 1, 2, 1)),
                calibrated_origin(&case.to_le_bytes()),
                PackRole::CalibratedModel,
            ),
        };
        let req = AgnosticEmitRequest {
            pack_id: pid.clone(),
            family,
            payload,
            licence: open_rights_ext(),
            origin,
            role,
            consumer: "fchem-protocol".to_owned(),
            rights_id: rights_id(&case.to_le_bytes()),
            provenance: vec![STEP],
            supersedes: None,
            extensions: vec![lab_provenance()],
            required_axes: Vec::new(),
            present_axes: Vec::new(),
            input_selection: None,
            mandatory_extensions_upstream_homed: true,
        };
        let emitted = emit_agnostic(&req).unwrap_or_else(|e| {
            panic!("seed={SEED_BD_127_01} case={case} pack={pid} family={:?}: {e}", family)
        });
        emitted.verify_compiled().unwrap_or_else(|e| {
            panic!("seed={SEED_BD_127_01} case={case} pack={pid} family={:?} verify failed: {e}", family)
        });
    }
}

#[test]
fn bd_127_02_unit_interface_pack_ordered_pair_and_duplicate_surface_a_refusal() {
    let pid = PackId::parse("fchem-iface-probe-foam").unwrap();
    let mat = make_material_pack(pid.as_str(), "contact_conductance", 420.0, Dims([0, 1, -3, -1, 0, 0]));
    let sa = sample_surface("aluminum-probe", "smooth-1", 1);
    let sb = sample_surface("pu-foam-pad", "open-cell-2", 1);

    let req_ab = AgnosticEmitRequest {
        pack_id: pid.clone(),
        family: PackKind::InterfaceTsvV1,
        payload: FamilyPayload::Interface(InterfacePackSpec {
            material: mat.clone(),
            surface_a: sa.clone(),
            surface_b: sb.clone(),
            context: sample_context("virgin"),
        }),
        licence: open_rights_ext(),
        origin: measured_origin("iface-ab"),
        role: PackRole::Observation,
        consumer: "fchem-protocol".to_owned(),
        rights_id: rights_id(b"r-iface"),
        provenance: vec![STEP],
        supersedes: None,
        extensions: vec![lab_provenance()],
        required_axes: Vec::new(),
        present_axes: Vec::new(),
        input_selection: None,
        mandatory_extensions_upstream_homed: true,
    };
    let pack_ab = emit_agnostic(&req_ab).expect("emit interface-tsv-v1");
    assert_eq!(&pack_ab.compiled[..8], b"FSINTPK\0");
    pack_ab.verify_compiled().expect("from_bytes_verified");

    // Swapping surface_a and surface_b MUST give a different pack (ordered pair).
    let mut req_ba = req_ab.clone();
    req_ba.payload = FamilyPayload::Interface(InterfacePackSpec {
        material: mat.clone(),
        surface_a: sb.clone(),
        surface_b: sa.clone(),
        context: sample_context("virgin"),
    });
    let pack_ba = emit_agnostic(&req_ba).expect("emit reversed interface");
    assert_ne!(pack_ab.compiled_hash, pack_ba.compiled_hash);

    // History is identity.
    let mut req_aged = req_ab.clone();
    req_aged.payload = FamilyPayload::Interface(InterfacePackSpec {
        material: mat,
        surface_a: sa,
        surface_b: sb,
        context: sample_context("aged-500h-85C"),
    });
    let pack_aged = emit_agnostic(&req_aged).expect("emit aged interface");
    assert_ne!(pack_ab.compiled_hash, pack_aged.compiled_hash);

    // Planted grammar violation: two `surface_a` rows MUST refuse FCHEM-DATA-EMIT-GRAMMAR.
    let mut dup_tsv = pack_ab.tsv.clone();
    let mut raw = String::from_utf8(dup_tsv.get(INTERFACE_FILE).unwrap().clone()).unwrap();
    raw.push_str("surface_a\tsteel\tsolid\tground\t1\tframe-dup\n");
    dup_tsv.insert(INTERFACE_FILE.to_owned(), raw.into_bytes());
    let err = interface_tsv::read_and_compile(&fchem_packs::emit::material_tsv::TsvFiles {
        files: dup_tsv,
    })
    .unwrap_err();
    assert_eq!(err.rule, Rule::EmitGrammar);
    assert_eq!(err.code(), Some("FCHEM-DATA-EMIT-GRAMMAR"));
}

#[test]
fn bd_127_02_property_interface_round_trip_256_cases() {
    let mut rng = SplitMix64::new(SEED_BD_127_02);
    for case in 0..256u64 {
        let pid = PackId::parse(&format!("fchem-iface-prop-{case}")).unwrap();
        let val = 50.0 + (rng.next_u64() % 10_000) as f64 * 0.1;
        let rev_a = 1 + (rng.next_u64() % 5) as u32;
        let rev_b = 1 + (rng.next_u64() % 5) as u32;
        let spec = InterfacePackSpec {
            material: make_material_pack(pid.as_str(), "probe_tack_work", val, Dims([0, 1, -2, 0, 0, 0])),
            surface_a: sample_surface(&format!("probe-{case}"), &format!("f-a-{case}"), rev_a),
            surface_b: sample_surface(&format!("coat-{case}"), &format!("f-b-{case}"), rev_b),
            context: sample_context(&format!("hist-{}", rng.next_u64() % 1000)),
        };
        let req = AgnosticEmitRequest {
            pack_id: pid.clone(),
            family: PackKind::InterfaceTsvV1,
            payload: FamilyPayload::Interface(spec),
            licence: open_rights_ext(),
            origin: measured_origin(&format!("ip-{case}")),
            role: PackRole::Observation,
            consumer: "fchem-protocol".to_owned(),
            rights_id: rights_id(&case.to_le_bytes()),
            provenance: vec![STEP],
            supersedes: None,
            extensions: vec![lab_provenance()],
            required_axes: Vec::new(),
            present_axes: Vec::new(),
            input_selection: None,
            mandatory_extensions_upstream_homed: true,
        };
        let emitted = emit_agnostic(&req).unwrap_or_else(|e| {
            panic!("seed={SEED_BD_127_02} case={case} pack={pid}: {e}")
        });
        assert_eq!(&emitted.compiled[..8], b"FSINTPK\0");
        emitted.verify_compiled().unwrap_or_else(|e| {
            panic!("seed={SEED_BD_127_02} case={case} pack={pid} verify: {e}")
        });
    }
}

#[test]
fn bd_127_03_unit_constitutive_prony_limits_and_log_unit_refusal() {
    let pid = PackId::parse("fchem-model-prony-foam").unwrap();
    let cal_origin = calibrated_origin(b"prony-foam");
    let make_req = |spec: ConstitutivePackSpec| AgnosticEmitRequest {
        pack_id: pid.clone(),
        family: PackKind::ConstitutiveV1,
        payload: FamilyPayload::Constitutive(spec),
        licence: open_rights_ext(),
        origin: cal_origin.clone(),
        role: PackRole::CalibratedModel,
        consumer: "fchem-protocol".to_owned(),
        rights_id: rights_id(b"r-mod"),
        provenance: vec![STEP],
        supersedes: None,
        extensions: vec![lab_provenance()],
        required_axes: Vec::new(),
        present_axes: Vec::new(),
        input_selection: None,
        mandatory_extensions_upstream_homed: true,
    };

    // Valid Prony card emits FSMODPK and passes from_bytes_verified.
    let ok_pack = emit_agnostic(&make_req(prony_spec(pid.as_str(), 2, 4, 2))).expect("prony emit");
    assert_eq!(&ok_pack.compiled[..8], b"FSMODPK\0");
    ok_pack.verify_compiled().expect("FSMODPK from_bytes_verified");

    // > 128 models refused (FCHEM-DATA-EMIT-FAMILY-LIMIT).
    let err_m = emit_agnostic(&make_req(prony_spec(
        pid.as_str(),
        MAX_CONSTITUTIVE_MODELS + 1,
        1,
        1,
    )))
    .unwrap_err();
    assert_eq!(err_m.rule, Rule::EmitFamilyLimit);
    assert_eq!(err_m.code(), Some("FCHEM-DATA-EMIT-FAMILY-LIMIT"));

    // > 128 parameters refused (FCHEM-DATA-EMIT-FAMILY-LIMIT).
    let err_p = emit_agnostic(&make_req(prony_spec(
        pid.as_str(),
        1,
        MAX_CONSTITUTIVE_PARAMETERS + 1,
        1,
    )))
    .unwrap_err();
    assert_eq!(err_p.rule, Rule::EmitFamilyLimit);
    assert_eq!(err_p.code(), Some("FCHEM-DATA-EMIT-FAMILY-LIMIT"));

    // > 32 axes refused (FCHEM-DATA-EMIT-FAMILY-LIMIT).
    let err_a = emit_agnostic(&make_req(prony_spec(
        pid.as_str(),
        1,
        1,
        MAX_CONSTITUTIVE_AXES + 1,
    )))
    .unwrap_err();
    assert_eq!(err_a.rule, Rule::EmitFamilyLimit);
    assert_eq!(err_a.code(), Some("FCHEM-DATA-EMIT-FAMILY-LIMIT"));

    // Parameter in log units refused (FCHEM-DATA-EMIT-GRAMMAR).
    let mut log_spec = prony_spec(pid.as_str(), 1, 2, 1);
    log_spec.models[0].parameters[0].scale = ParameterScale::Log;
    let err_log = emit_agnostic(&make_req(log_spec)).unwrap_err();
    assert_eq!(err_log.rule, Rule::EmitGrammar);
    assert_eq!(err_log.code(), Some("FCHEM-DATA-EMIT-GRAMMAR"));

    let mut log_tok = prony_spec(pid.as_str(), 1, 2, 1);
    log_tok.models[0].parameters[0].unit = "log10(Pa)".to_owned();
    let err_log_tok = emit_agnostic(&make_req(log_tok)).unwrap_err();
    assert_eq!(err_log_tok.rule, Rule::EmitGrammar);
    assert_eq!(err_log_tok.code(), Some("FCHEM-DATA-EMIT-GRAMMAR"));
}

#[test]
fn bd_127_03_property_constitutive_round_trip_256_cases() {
    let mut rng = SplitMix64::new(SEED_BD_127_03);
    for case in 0..256u64 {
        let pid = PackId::parse(&format!("fchem-model-prop-{case}")).unwrap();
        let n_models = match case {
            0 => MAX_CONSTITUTIVE_MODELS, // boundary: exactly 128 models (1 param each)
            1 => 1,                       // boundary: 1 model with 128 params
            _ => rng.range(1, 6),
        };
        let n_params = if case == 1 {
            MAX_CONSTITUTIVE_PARAMETERS // boundary: exactly 128 params in 1 model
        } else if case == 0 {
            1
        } else {
            rng.range(1, (MAX_CONSTITUTIVE_PARAMETERS / n_models).min(12))
        };
        let n_axes = if case == 2 {
            MAX_CONSTITUTIVE_AXES // boundary: exactly 32 axes
        } else {
            rng.range(1, 5)
        };
        let spec = prony_spec(pid.as_str(), n_models, n_params, n_axes);
        let req = AgnosticEmitRequest {
            pack_id: pid.clone(),
            family: PackKind::ConstitutiveV1,
            payload: FamilyPayload::Constitutive(spec),
            licence: open_rights_ext(),
            origin: calibrated_origin(&case.to_le_bytes()),
            role: PackRole::CalibratedModel,
            consumer: "fchem-protocol".to_owned(),
            rights_id: rights_id(&case.to_le_bytes()),
            provenance: vec![STEP],
            supersedes: None,
            extensions: vec![lab_provenance()],
            required_axes: Vec::new(),
            present_axes: Vec::new(),
            input_selection: None,
            mandatory_extensions_upstream_homed: true,
        };
        let emitted = emit_agnostic(&req).unwrap_or_else(|e| {
            panic!("seed={SEED_BD_127_03} case={case} models={n_models} params={n_params} axes={n_axes}: {e}")
        });
        emitted.verify_compiled().unwrap_or_else(|e| {
            panic!("seed={SEED_BD_127_03} case={case} models={n_models} params={n_params} axes={n_axes} verify: {e}")
        });
    }
}

fn sample_material_state(tag: &str) -> MaterialState {
    MaterialState::new(
        Chemistry::Formulation(FormulationId::from_full_bytes(hash_bytes(tag.as_bytes()).0)),
        PhaseTag::parse("cured-network").expect("vocabulary phase tag"),
        ProcessRouteId::from_full_bytes(hash_bytes(format!("proc-{tag}").as_bytes()).0),
    )
}

#[test]
fn bd_127_04_unit_material_wrapped_state_256mib_refusal_and_m0_byte_identity() {
    let pid = PackId::parse("fchem-pcm-mat-bd12704").unwrap();
    let mat = make_material_pack(pid.as_str(), "latent_heat_fusion", 215_000.0, Dims([2, 0, -2, 0, 0, 0]));
    let state = sample_material_state("pcm-04");

    for opt_state in [None, Some(state)] {
        let m0 = emit(&EmitRequest {
            pack_id: pid.clone(),
            kind: PackKind::MaterialTsvV1,
            role: PackRole::Observation,
            origin: measured_origin("m0-04"),
            consumer: "fchem-protocol".to_owned(),
            supersedes: None,
            rights: open_rights_ext(),
            material: mat.clone(),
            extensions: vec![lab_provenance()],
            card_state: opt_state.clone(),
        })
        .expect("M0 emit");

        let m1 = emit_agnostic(&AgnosticEmitRequest {
            pack_id: pid.clone(),
            family: PackKind::MaterialTsvV1,
            payload: FamilyPayload::Material {
                pack: mat.clone(),
                card_state: opt_state.clone(),
                declared_size_bytes: None,
            },
            licence: open_rights_ext(),
            origin: measured_origin("m0-04"),
            role: PackRole::Observation,
            consumer: "fchem-protocol".to_owned(),
            rights_id: rights_id(b"r-04"),
            provenance: vec![STEP],
            supersedes: None,
            extensions: vec![lab_provenance()],
            required_axes: Vec::new(),
            present_axes: Vec::new(),
            input_selection: None,
            mandatory_extensions_upstream_homed: true,
        })
        .expect("M1 agnostic emit");

        assert_eq!(m1.files, m0.files, "M1 emit MUST be byte-identical to M0 emit");
        m1.verify_compiled().expect("verify_compiled");
        if opt_state.is_some() {
            let cb = m1.card_compiled.as_ref().expect("FSMCDPK present");
            assert_eq!(&cb[..8], b"FSMCDPK\0");
        } else {
            assert!(m1.card_compiled.is_none());
        }
    }

    // Over 256 MiB refused with FCHEM-DATA-EMIT-FAMILY-LIMIT.
    let err = emit_agnostic(&AgnosticEmitRequest {
        pack_id: pid.clone(),
        family: PackKind::MaterialTsvV1,
        payload: FamilyPayload::Material {
            pack: mat,
            card_state: None,
            declared_size_bytes: Some(MAX_MATERIAL_PACK_BYTES + 4096),
        },
        licence: open_rights_ext(),
        origin: measured_origin("m0-04-big"),
        role: PackRole::Observation,
        consumer: "fchem-protocol".to_owned(),
        rights_id: rights_id(b"r-04"),
        provenance: vec![STEP],
        supersedes: None,
        extensions: vec![lab_provenance()],
        required_axes: Vec::new(),
        present_axes: Vec::new(),
        input_selection: None,
        mandatory_extensions_upstream_homed: true,
    })
    .unwrap_err();
    assert_eq!(err.rule, Rule::EmitFamilyLimit);
    assert_eq!(err.code(), Some("FCHEM-DATA-EMIT-FAMILY-LIMIT"));
}

#[test]
fn bd_127_04_property_m0_byte_identity_256_cases() {
    let mut rng = SplitMix64::new(SEED_BD_127_04);
    for case in 0..256u64 {
        let pid = PackId::parse(&format!("fchem-pcm-m0eq-{case}")).unwrap();
        let val = 1000.0 + (rng.next_u64() % 50_000) as f64 * 0.5;
        let mat = make_material_pack(pid.as_str(), "density", val, Dims([-3, 1, 0, 0, 0, 0]));
        let opt_state = if case % 2 == 0 {
            Some(sample_material_state(&format!("st-{case}")))
        } else {
            None
        };
        let m0 = emit(&EmitRequest {
            pack_id: pid.clone(),
            kind: PackKind::MaterialTsvV1,
            role: PackRole::Observation,
            origin: measured_origin(&format!("eq-{case}")),
            consumer: "fchem-protocol".to_owned(),
            supersedes: None,
            rights: open_rights_ext(),
            material: mat.clone(),
            extensions: vec![lab_provenance()],
            card_state: opt_state.clone(),
        })
        .unwrap();
        let m1 = emit_agnostic(&AgnosticEmitRequest {
            pack_id: pid.clone(),
            family: PackKind::MaterialTsvV1,
            payload: FamilyPayload::Material {
                pack: mat,
                card_state: opt_state,
                declared_size_bytes: None,
            },
            licence: open_rights_ext(),
            origin: measured_origin(&format!("eq-{case}")),
            role: PackRole::Observation,
            consumer: "fchem-protocol".to_owned(),
            rights_id: rights_id(&case.to_le_bytes()),
            provenance: vec![STEP],
            supersedes: None,
            extensions: vec![lab_provenance()],
            required_axes: Vec::new(),
            present_axes: Vec::new(),
            input_selection: None,
            mandatory_extensions_upstream_homed: true,
        })
        .unwrap();
        assert_eq!(
            m1.files, m0.files,
            "seed={SEED_BD_127_04} case={case} pack={pid}: M1 emit diverged from M0 emit"
        );
        m1.verify_compiled().unwrap();
    }
}

/// One request per family, each of which emits.
fn family_requests() -> Vec<AgnosticEmitRequest> {
    let request = |pid: &str, payload: FamilyPayload, origin, role| AgnosticEmitRequest {
        pack_id: PackId::parse(pid).unwrap(),
        family: payload.family(),
        payload,
        licence: open_rights_ext(),
        origin,
        role,
        consumer: "fchem-protocol".to_owned(),
        rights_id: rights_id(b"r-family"),
        provenance: vec![STEP],
        supersedes: None,
        extensions: vec![lab_provenance()],
        required_axes: Vec::new(),
        present_axes: Vec::new(),
        input_selection: None,
        mandatory_extensions_upstream_homed: true,
    };
    let pressure = Dims([-1, 1, -2, 0, 0, 0]);
    let requests = vec![
        request(
            "fchem-pcm-family",
            FamilyPayload::Material {
                pack: make_material_pack("fchem-pcm-family", "bulk_modulus", 2.0e9, pressure),
                card_state: None,
                declared_size_bytes: None,
            },
            measured_origin("family-m"),
            PackRole::Observation,
        ),
        request(
            "fchem-iface-family",
            FamilyPayload::Interface(InterfacePackSpec {
                material: make_material_pack("fchem-iface-family", "peak_tack", 1.0e4, pressure),
                surface_a: sample_surface("aluminum-probe", "frame-a", 1),
                surface_b: sample_surface("pu-foam-pad", "frame-b", 1),
                context: sample_context("virgin"),
            }),
            measured_origin("family-i"),
            PackRole::Observation,
        ),
        request(
            "fchem-model-family",
            FamilyPayload::Constitutive(prony_spec("fchem-model-family", 2, 2, 1)),
            calibrated_origin(b"family-c"),
            PackRole::CalibratedModel,
        ),
    ];
    for req in &requests {
        emit_agnostic(req).unwrap_or_else(|e| panic!("{}: {e}", req.pack_id));
    }
    requests
}

#[test]
fn bd_127_01_the_no_laundering_lint_runs_for_every_family() {
    for req in family_requests() {
        let family = req.family.as_str();

        // NL-05: a pack with no provenance, and one whose values came out of a run.
        let mut rootless = req.clone();
        rootless.extensions.clear();
        rootless.provenance.clear();
        let err = emit_agnostic(&rootless).unwrap_err();
        assert_eq!(err.code(), Some("FCHEM-DATA-ROLE-DESTINATION"), "{family}: {err}");
        let mut computed = req.clone();
        computed.extensions = vec![provenance_from(RootKind::RunReceipt)];
        let err = emit_agnostic(&computed).unwrap_err();
        assert_eq!(err.code(), Some("FCHEM-DATA-ROLE-DESTINATION"), "{family}: {err}");

        // NL-04: a non-commercial licence sealed as open.
        let mut closed = req.clone();
        let nc = "CC-BY-NC-4.0".to_owned();
        closed.licence.licence.clone_from(&nc);
        match &mut closed.payload {
            FamilyPayload::Material { pack, .. } => relicense(pack, &nc),
            FamilyPayload::Interface(spec) => relicense(&mut spec.material, &nc),
            FamilyPayload::Constitutive(spec) => {
                spec.header.licence.clone_from(&nc);
                for model in &mut spec.models {
                    model.licence.clone_from(&nc);
                }
            }
        }
        let err = emit_agnostic(&closed).unwrap_err();
        assert_eq!(err.rule, Rule::LicenceAllowList, "{family}: {err}");
    }
}

/// Put a material pack, header and claims, under `licence`.
fn relicense(material: &mut MaterialPack, licence: &str) {
    let mut claims = ClaimSet::new();
    let old = material.pack.claims();
    let mut renamed = BTreeMap::new();
    for id in old.observation_ids() {
        let mut observation = old.observation(id).unwrap().clone();
        observation.provenance.license = licence.to_owned();
        renamed.insert(id, claims.register_observation(observation).unwrap());
    }
    for (_, claim) in old.claims_ordered() {
        let mut claim = claim.clone();
        claim.provenance.license = licence.to_owned();
        claim.observations = claim.observations.iter().map(|id| renamed[id]).collect();
        claims.insert_claim(claim).unwrap();
    }
    material.pack = NormalizedPack::new(
        material.header.pack_id.clone(),
        "fchem-packs-material-tsv-v1-reader/1",
        hash_bytes(b"relicensed"),
        material.header.redistribution_terms.clone(),
        claims,
        Vec::new(),
        Vec::new(),
    )
    .unwrap();
    material.header.licence = licence.to_owned();
}

#[test]
fn bd_127_01_the_request_and_the_extension_name_the_same_provenance_steps() {
    for req in family_requests() {
        for provenance in [Vec::new(), vec![[0x3c; 32]], vec![STEP, [0x3c; 32]]] {
            let mut other = req.clone();
            other.provenance = provenance;
            let err = emit_agnostic(&other).unwrap_err();
            assert_eq!(err.rule, Rule::EmitGrammar, "{err}");
            assert!(err.reason.contains("name different steps"), "{err}");
        }
    }
}

#[test]
fn bd_127_01_a_latent_state_pack_may_state_its_inference_and_an_observation_may_not() {
    let mut req = family_requests().remove(0);
    let mut latent = provenance_from(RootKind::LabAcquisition);
    latent.bytes = String::from_utf8(latent.bytes)
        .unwrap()
        .replace("step\tacquisition\t", "step\tlatent-state-inference\t")
        .into_bytes();
    req.extensions = vec![latent];
    let err = emit_agnostic(&req).unwrap_err();
    assert_eq!(err.code(), Some("FCHEM-DATA-ROLE-DESTINATION"), "{err}");
    req.role = PackRole::LatentState;
    emit_agnostic(&req).expect("a latent-state pack states the inference it came from");

    // Its root and its forward predictions are judged as any other pack's.
    let run_rooted = provenance_from(RootKind::RunReceipt);
    let mut predicted = provenance_from(RootKind::LabAcquisition);
    predicted.bytes = String::from_utf8(predicted.bytes)
        .unwrap()
        .replace("step\tacquisition\t", "step\tforward-prediction\t")
        .into_bytes();
    for ext in [run_rooted, predicted] {
        req.extensions = vec![ext];
        let err = emit_agnostic(&req).unwrap_err();
        assert_eq!(err.code(), Some("FCHEM-DATA-ROLE-DESTINATION"), "{err}");
    }
}

#[test]
fn bd_127_02_a_third_body_that_would_read_back_as_absent_is_refused() {
    let mut req = family_requests().remove(1);
    let mut third_body = |name: &str| {
        let FamilyPayload::Interface(spec) = &mut req.payload else {
            panic!("the second request is the interface pack");
        };
        spec.context.third_body = Some(name.to_owned());
        emit_agnostic(&req)
    };
    let err = third_body("-").unwrap_err();
    assert_eq!(err.rule, Rule::EmitGrammar, "{err}");
    let kept = third_body("rosin").expect("a named third body emits");
    let (_, _, context) = interface_tsv::parse_interface_tsv(&kept.tsv[INTERFACE_FILE]).unwrap();
    assert_eq!(context.third_body.as_deref(), Some("rosin"));
}

#[test]
fn bd_127_03_a_unit_is_converted_or_refused_never_read_as_si() {
    let base = family_requests().remove(2);
    let emit_with = |edit: &dyn Fn(&mut ModelCardSpec)| {
        let mut req = base.clone();
        let FamilyPayload::Constitutive(spec) = &mut req.payload else {
            panic!("the third request is the constitutive pack");
        };
        edit(&mut spec.models[0]);
        emit_agnostic(&req)
    };
    let kelvin = Dims([0, 0, 0, 1, 0, 0]);
    let parameter = |value: f64, unit: &str, dims: Dims| {
        let unit = unit.to_owned();
        emit_with(&move |m: &mut ModelCardSpec| {
            m.parameters[0].value = value;
            m.parameters[0].unit.clone_from(&unit);
            m.parameters[0].dims = dims;
        })
    };
    let pressure = Dims([-1, 1, -2, 0, 0, 0]);
    // 25 degC must not become 25 K, nor 1 bar 1 Pa; and a pressure is not a temperature.
    for (value, unit, dims) in [
        (25.0, "degC", kelvin),
        (1.0, "bar", pressure),
        (1.0, "kPa", kelvin),
    ] {
        let err = parameter(value, unit, dims).unwrap_err();
        assert_eq!(err.rule, Rule::EmitGrammar, "{value} {unit}: {err}");
    }
    let err = emit_with(&|m: &mut ModelCardSpec| m.axes[0].unit = "degC".to_owned()).unwrap_err();
    assert_eq!(err.rule, Rule::EmitGrammar, "{err}");

    let kilo = parameter(100.0, "kPa", pressure).expect("kPa converts");
    let pack = NormalizedModelPack::from_bytes(&kilo.compiled).unwrap();
    let card = pack.models().iter().find(|m| m.law.0 == "prony-viscoelastic-m0");
    let value = &card.expect("the edited card").parameters["g_0"];
    assert_eq!((value.value, value.dims), (100_000.0, pressure));
}

#[test]
fn bd_127_03_model_cards_are_calibrated_and_share_the_pack_licence() {
    let mut req = family_requests().remove(2);
    let FamilyPayload::Constitutive(spec) = &mut req.payload else {
        panic!("the third request is the constitutive pack");
    };
    spec.models[1].licence = "CC-BY-NC-4.0".to_owned();
    let err = emit_agnostic(&req).unwrap_err();
    assert_eq!(err.rule, Rule::EmitGrammar, "{err}");

    let mut observed = family_requests().remove(2);
    observed.role = PackRole::Observation;
    observed.origin = measured_origin("model-as-observation");
    let err = emit_agnostic(&observed).unwrap_err();
    assert_eq!(err.code(), Some("FCHEM-DATA-ROLE-DESTINATION"), "{err}");
}

#[test]
fn bd_127_03_composite_powers_survive_parameter_and_axis_normalization() {
    let mut spec = prony_spec("fchem-composite-units", 1, 1, 1);
    // Only the unit grammar is under test. Use a synthetic model with no physical interpretation.
    let model = &mut spec.models[0];
    model.law_id = "composite-unit-fixture".to_owned();
    model.parameters[0].unit = "W^5".to_owned();
    model.parameters[0].dims = Dims([10, 5, -15, 0, 0, 0]);
    model.axes[0].unit = "m^7*m^6".to_owned();
    model.axes[0].dims = Dims([13, 0, 0, 0, 0, 0]);

    let compiled =
        constitutive::write_and_compile(&spec).expect("net powers are not factor powers");
    let normalized = &compiled.spec.models[0];
    assert_eq!(normalized.parameters[0].unit, "m^10*kg^5*s^-12*s^-3");
    assert_eq!(normalized.axes[0].unit, "m^12*m");
    assert_eq!(
        normalized.parameters[0].dims,
        spec.models[0].parameters[0].dims
    );
    assert_eq!(normalized.axes[0].dims, spec.models[0].axes[0].dims);
    assert_eq!(
        constitutive::read_and_compile(&compiled.tsv).unwrap(),
        compiled
    );

    spec.models[0].axes[0].unit = "W^12*W^12".to_owned();
    spec.models[0].axes[0].dims = Dims([48, 24, -72, 0, 0, 0]);
    let err = constitutive::write(&spec).expect_err("SI base expansion would exceed 64 bytes");
    assert_eq!(err.rule, Rule::EmitGrammar);
}

/// The source text of the pinned FrankenSim compiler's own test (`xtask/src/matdb_pack/constitutive.rs`, `OGDEN`).
const OGDEN: &str = concat!(
    "frankensim.constitutive-source.v1\n",
    "model\tsoft\togden-decoupled\t1\t1\tzero\tbounded\n",
    "parameter\tsoft\tstretch_limit\t3\t1\n",
    "parameter\tsoft\tvolumetric_kind\t0\t1\n",
    "parameter\tsoft\tkappa\t5000\tkPa\n",
    "parameter\tsoft\tterm_count\t1\t1\n",
    "parameter\tsoft\tmu_0\t200\tkPa\n",
    "parameter\tsoft\talpha_0\t2\t1\n",
    "validity\tsoft\tstretch\t0.3333333333333333\t3\t1\n",
);

/// The files of a constitutive pack whose manifest is the pinned compiler's test fixture.
fn pinned_files(source: &str) -> TsvFiles {
    let manifest = "frankensim.matdb-manifest.v1\npack_id\tfixture-alloy-x\nredistribution\tpermitted\tCC-BY-4.0 \
                    redistribution with attribution\ncitation\tfixture handbook table 7\nlicense\tCC-BY-4.0\n\
                    source\tprimary\tsource.tsv\tconstitutive-v1\n";
    TsvFiles {
        files: BTreeMap::from([
            (MANIFEST_FILE.to_owned(), manifest.as_bytes().to_vec()),
            ("source.tsv".to_owned(), source.as_bytes().to_vec()),
        ]),
    }
}

/// `constitutive-v1` is FrankenSim's grammar: its compiler's own fixtures read here, and the rows its tests refuse are
/// refused here.
#[test]
fn bd_127_03_the_source_grammar_is_the_pinned_compilers() {
    let read = |source: &str| constitutive::read_and_compile(&pinned_files(source));
    let compiled = read(OGDEN).expect("the pinned fixture reads");
    let [card] = compiled.pack.models() else {
        panic!("one model");
    };
    assert_eq!(card.law.0, "ogden-decoupled");
    assert_eq!((card.law_version, card.state_schema_version), (1, 1));
    assert_eq!(card.parameters["mu_0"].value, 200_000.0);
    assert_eq!(card.parameters["kappa"].value, 5_000_000.0);
    assert_eq!(card.provenance.source, "fixture handbook table 7 [model:soft]");
    assert_eq!(card.validity.bounds()["stretch"], (0.3333333333333333, 3.0));

    let header = "frankensim.constitutive-source.v1";
    for source in [
        format!("{header}\n"),
        format!("{header}\nmodel\n"),
        OGDEN.replace("zero\tbounded", "virgin\tbounded"),
        OGDEN.replace("zero\tbounded", "zero\tunconstrained"),
        OGDEN.replace("mu_0\t200\tkPa", "mu_0\t200\tdegC"),
        OGDEN.replace("parameter\tsoft\tmu_0", "parameter\tunknown\tmu_0"),
        format!("{OGDEN}parameter\tsoft\tmu_0\t200\tkPa\n"),
        OGDEN.replace("validity\tsoft\tstretch\t0.3333333333333333\t3\t1\n", ""),
        OGDEN.replace("mu_0\t200", "mu_0\tNaN"),
        format!("{OGDEN}\n"),
    ] {
        assert!(read(&source).is_err(), "{source}");
    }
}

/// What the emitter writes, byte for byte: models by id, rows by name, coherent SI.
#[test]
fn bd_127_03_the_emitted_source_is_exact_and_reads_back() {
    let mut spec = prony_spec("fchem-model-exact", 2, 2, 1);
    spec.models.reverse();
    spec.models[0].parameters.reverse();
    spec.models[1].parameters[0].unit = "kPa".to_owned();
    spec.models[1].axes.clear();
    spec.models[1].initial_state = InitialStatePolicy::RequiresDeclaredState;
    let compiled = constitutive::write_and_compile(&spec).expect("emits");
    let text = |name: &str| std::str::from_utf8(&compiled.tsv.files[name]).unwrap();
    assert_eq!(
        text(MANIFEST_FILE),
        "frankensim.matdb-manifest.v1\npack_id\tfchem-model-exact\nredistribution\tpermitted\tCC-BY-4.0\n\
         citation\tProny fixture fchem-model-exact\nlicense\tCC-BY-4.0\n\
         source\tprimary\tmodels.tsv\tconstitutive-v1\n"
    );
    assert_eq!(
        text(MODELS_FILE),
        "frankensim.constitutive-source.v1\n\
         model\tm0\tprony-viscoelastic-m0\t1\t0\tdeclared\tunconstrained\n\
         parameter\tm0\tg_0\t100000000.0\tm^-1*kg*s^-2\n\
         parameter\tm0\tg_1\t200000.0\tm^-1*kg*s^-2\n\
         model\tm1\tprony-viscoelastic-m1\t1\t0\tzero\tbounded\n\
         parameter\tm1\tg_0\t100001.0\tm^-1*kg*s^-2\n\
         parameter\tm1\tg_1\t200001.0\tm^-1*kg*s^-2\n\
         validity\tm1\taxis_0\t250.0\t350.0\tK\n"
    );
    let read = constitutive::read_and_compile(&compiled.tsv).unwrap();
    assert_eq!(read, compiled);
}
