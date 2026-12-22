//! `BD-556.01`–`BD-556.05`: `CompositeManifest` part digests & seal binding, mandatory-extension
//! detection (`FCHEM-DATA-EXTENSION-MISSING`), `fchem-pack downgrade` + `LossReport` (`INV-CLM-03`),
//! `registries/pack-compat.toml` compatibility matrix, and `OPEN-DATA-91` export wait.
//!
//! Seeds (logged in `docs/delivery/BD-556/` §56.0 JSON-lines):
//! - `SEED_BD_556_01 = 0x5eed_0556_0001` (1,000 cases: extension change moves composite digest & seal)
//! - `SEED_BD_556_02 = 0x5eed_0556_0002` (1,000 cases: absent/tampered mandatory extension refuses use)
//! - `SEED_BD_556_03 = 0x5eed_0556_0003` (1,000 cases: downgraded view grants never wider than original)
//! - `SEED_BD_556_04 = 0x5eed_0556_0004` (1,000 cases per listed lossless pair = 4,000 round trips)

mod support;

use fchem_claim::origin::IngestCapability;
use fchem_claim::refs::{ObservationRef, SpecimenRef};
use fchem_packs::emit::agnostic::{
    AgnosticEmitRequest, DestinationPlacementContext, FamilyPayload, StorageDestination,
    emit_agnostic, place_to_destination,
};
use fchem_packs::emit::material_tsv::{MaterialPack, PackHeader};
use fchem_packs::emit::place::{
    ChainStep, OfferedChainRoot, ProvenanceChain, StepReceiptKind, TransformRole,
};
use fchem_packs::emit::{EmittedPack, Extension, emit as emit_pack, place};
use fchem_packs::identity::{
    ChainRoot, DependenceGroupId, MeasurementModelRef, RawPayloadRef,
};
use fchem_packs::import::{FRANKENSIM_REV, Parity};
use fchem_packs::licence::LicenseTier;
use fchem_packs::lint::nl05::{
    ChainRoot as Nl05Root, ClaimSelector, ProvenanceChain as Nl05Chain, ProvenanceExt, RootKind,
};
use fchem_packs::pack::compat::{CompatMatrix, MigrationMode, PACK_COMPAT_FILE};
use fchem_packs::pack::composite::{
    ExtensionKind, PackUse, downgrade_pack_dir, verify_composite_for_use,
};
use fchem_packs::pack::{COMPOSITE_FILE, CompositeManifest, PackId, PackKind, PackRole, RightsExt};
use fchem_packs::refusal::Rule;
use fchem_packs::rights::types::{
    Condition, CuratorId, Date, Grant, Purpose, PurposeScope, RightsBasis, RightsRecord,
    RightsRecordDraft, RightsSubject,
};
use fchem_packs::seal::{Partition, SealedCorpus};
use fs_blake3::hash_bytes;
use fs_evidence::ValidityDomain;
use fs_matdb::{
    ClaimSet, InterpolationPolicy, NormalizedPack, ObservationDataset, PropertyClaim, PropertyKey,
    PropertyValue, Provenance, UncertaintyModel,
};
use fs_qty::{Dims, QuantitySpec};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Instant;
use support::{
    Line, Rng, b3, b3_of, case_seed, emit, fchem_pack, json_str, master_seed, material, measured,
    plant_dir, request, scratch, simple_pack, tree, workspace,
};

const CASES_1000: u64 = 1_000;
const SEED_BD_556_01: u64 = 0x5eed_0556_0001;
const SEED_BD_556_02: u64 = 0x5eed_0556_0002;
const SEED_BD_556_03: u64 = 0x5eed_0556_0003;
const SEED_BD_556_04: u64 = 0x5eed_0556_0004;

fn full_four_ext_pack(id: &str, cov_val: u64) -> EmittedPack {
    let m = material(
        id,
        &format!("source {id}"),
        "CC-BY-4.0",
        &[support::Scalar::new("density", "1120", "kg/m3")],
    );
    let mut req = request(id, m, measured(7), LicenseTier::OpenRedistributable);
    req.extensions.push(Extension {
        name: "uncertainty_ext".to_owned(),
        schema: "fchem.uncertainty-ext.v1".to_owned(),
        bytes: format!("fchem.uncertainty-ext.v1\ncovariance\tg0\tg1\t{cov_val}\nmarginal\tg0\t5.0\n")
            .into_bytes(),
    });
    req.extensions.push(Extension {
        name: "protocol_ext".to_owned(),
        schema: "fchem.protocol-ext.v1".to_owned(),
        bytes: b"fchem.protocol-ext.v1\nprotocol_id\tPROT-DMA-01\nextraction_convention\tharmonic\ninstrument_axis\t1Hz\n".to_vec(),
    });
    // request() already provides provenance_ext and rights_ext.
    emit_pack(&req).expect("full 4-extension composite emits")
}

fn rewrite_part_and_composite(dir: &Path, part_name: &str, bytes: &[u8]) {
    let text = std::fs::read_to_string(dir.join(COMPOSITE_FILE)).expect("read COMPOSITE");
    let mut manifest = CompositeManifest::parse(&text).expect("parse COMPOSITE");
    let part = manifest
        .parts
        .iter_mut()
        .find(|p| p.name == part_name)
        .expect("part exists");
    part.digest = *fs_blake3::hash_bytes(bytes).as_bytes();
    let file_name = part.file.clone();
    std::fs::write(dir.join(&file_name), bytes).expect("write updated part");
    std::fs::write(dir.join(COMPOSITE_FILE), manifest.encode()).expect("write COMPOSITE");
}

#[test]
fn bd_556_01_manifest_part_digests_and_1000_seeded_extension_change_property() {
    let started = Instant::now();
    let base_pack = full_four_ext_pack("fchem-comp-bd556-01", 42);
    let root = scratch("bd556-01-unit").join("data/chemdb");
    place(&base_pack, &root).expect("place base composite");

    let pack_dir = root.join(base_pack.pack_id.as_str());
    let full = verify_composite_for_use(&pack_dir, PackUse::JointUncertaintyContrast)
        .expect("full 4-ext composite verifies");

    // 1. Manifest lists compiled pack and all four §32.11 extensions with schema, version, mandatory flag.
    assert!(full.manifest.part("compiled").is_some());
    for ext in ExtensionKind::ALL {
        let p = full
            .manifest
            .part(ext.part_name())
            .unwrap_or_else(|| panic!("manifest missing {}", ext.part_name()));
        assert!(p.mandatory, "{} must be mandatory", ext.part_name());
        assert!(!p.schema.is_empty() && p.schema.contains(".v1"), "schema+version: {}", p.schema);
        let on_disk = std::fs::read(pack_dir.join(&p.file)).expect("read emitted part");
        assert_eq!(
            p.digest,
            *fs_blake3::hash_bytes(&on_disk).as_bytes(),
            "manifest part digest must match emitted bytes for {}",
            p.name
        );
    }

    // Seal binds the manifest's composite_digest.
    let sealed_before = SealedCorpus::scan(&root, Partition::Root).expect("scan before");
    let entry_before = &sealed_before.packs[&base_pack.pack_id].entry;
    assert_eq!(entry_before.composite_digest, full.composite_digest);

    // 2. 1,000-case seeded property: any change to any extension (one covariance entry included)
    //    changes BOTH composite_digest AND CorpusSeal while pack.bin stays unchanged.
    let master = master_seed(SEED_BD_556_01);
    let mut ext_hits = [0u64; 4];
    for case in 0..CASES_1000 {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let ext_idx = rng.index(4);
        ext_hits[ext_idx] += 1;
        let ext_name = ExtensionKind::ALL[ext_idx].part_name();

        let case_root = scratch("bd556-01-prop").join("data/chemdb");
        place(&base_pack, &case_root).expect("place");
        let dir = case_root.join(base_pack.pack_id.as_str());
        let orig_part = full.manifest.part(ext_name).expect("part");
        let orig_bytes = std::fs::read(dir.join(&orig_part.file)).expect("read orig");

        let mutated: Vec<u8> = match ext_name {
            "rights_ext" => {
                let mut r = RightsExt::parse(std::str::from_utf8(&orig_bytes).unwrap()).unwrap();
                r.tier = LicenseTier::AttributedFactsBounded;
                r.encode().into_bytes()
            }
            "uncertainty_ext" => {
                // Mutate a single covariance entry.
                let s = std::str::from_utf8(&orig_bytes).unwrap();
                let new_val = 100 + (rng.next_u64() % 900_000);
                s.replace("\t42\n", &format!("\t{new_val}\n")).into_bytes()
            }
            _ => {
                let mut b = orig_bytes.clone();
                let tag = format!("\nextra_k\t{}\n", rng.next_u64());
                b.extend_from_slice(tag.as_bytes());
                b
            }
        };
        assert_ne!(mutated, orig_bytes, "seed={seed} case={case}: mutation no-op");
        rewrite_part_and_composite(&dir, ext_name, &mutated);

        let sealed_after = SealedCorpus::scan(&case_root, Partition::Root)
            .unwrap_or_else(|e| panic!("seed={seed} case={case} ext={ext_name}: scan failed: {e}"));
        let entry_after = &sealed_after.packs[&base_pack.pack_id].entry;
        assert_eq!(
            entry_after.content_hash, entry_before.content_hash,
            "seed={seed}: pack.bin bytes must stay identical"
        );
        assert_ne!(
            entry_after.composite_digest, entry_before.composite_digest,
            "seed={seed} case={case} ext={ext_name}: composite digest did not change"
        );
        assert_ne!(
            sealed_after.digest, sealed_before.digest,
            "seed={seed} case={case} ext={ext_name}: corpus seal did not change"
        );
    }
    assert!(ext_hits.iter().all(|&c| c > 0), "all 4 extensions exercised: {ext_hits:?}");

    let line = Line::check("BD-556.01", "composite-manifest-digest-1000", started)
        .seed(master)
        .input("composite_digest", b3_of(&full.composite_digest))
        .input("seal_digest", b3_of(&sealed_before.digest))
        .extra("cases", CASES_1000.to_string())
        .render();
    emit("bd556_01.jsonl", &[line]);
}

#[test]
fn bd_556_02_mandatory_extension_detection_per_ext_and_1000_seeded_property() {
    let started = Instant::now();
    let base_pack = full_four_ext_pack("fchem-comp-bd556-02", 77);
    let full_dir = scratch("bd556-02-full");
    for (name, bytes) in &base_pack.files {
        std::fs::write(full_dir.join(name), bytes).expect("write");
    }

    // 1. Unit test per extension: present -> full view; absent mandatory -> FCHEM-DATA-EXTENSION-MISSING;
    //    digest mismatch -> FCHEM-DATA-EXTENSION-MISSING.
    for ext in ExtensionKind::ALL {
        let u = ext.supported_uses()[0];
        let ok = verify_composite_for_use(&full_dir, u).expect("present yields full view");
        let part = ok.manifest.part(ext.part_name()).expect("part");

        // Absent mandatory extension.
        let absent_dir = scratch(&format!("bd556-02-abs-{}", ext.part_name()));
        for (name, bytes) in &base_pack.files {
            if name != &part.file {
                std::fs::write(absent_dir.join(name), bytes).expect("write");
            }
        }
        let err_abs = verify_composite_for_use(&absent_dir, u)
            .expect_err("absent mandatory extension must refuse");
        assert_eq!(err_abs.rule, Rule::ExtensionMissing);
        assert_eq!(err_abs.code(), Some("FCHEM-DATA-EXTENSION-MISSING"));

        // Digest mismatch on mandatory extension.
        let mis_dir = scratch(&format!("bd556-02-mis-{}", ext.part_name()));
        for (name, bytes) in &base_pack.files {
            let mut data = bytes.clone();
            if name == &part.file {
                data[0] ^= 0x01;
            }
            std::fs::write(mis_dir.join(name), &data).expect("write");
        }
        let err_mis = verify_composite_for_use(&mis_dir, u)
            .expect_err("mismatched mandatory extension must refuse");
        assert_eq!(err_mis.rule, Rule::ExtensionMissing);
        assert_eq!(err_mis.code(), Some("FCHEM-DATA-EXTENSION-MISSING"));
    }

    // 2. An absent optional extension refuses the uses it supports and no others.
    let opt_dir = scratch("bd556-02-optional");
    let raw_comp = std::str::from_utf8(&base_pack.files[COMPOSITE_FILE]).unwrap();
    let opt_comp = raw_comp.replace(
        "part\tprotocol_ext\tprotocol_ext.bin\tfchem.protocol-ext.v1\tmandatory\t",
        "part\tprotocol_ext\tprotocol_ext.bin\tfchem.protocol-ext.v1\toptional\t",
    );
    for (name, bytes) in &base_pack.files {
        if name == "protocol_ext.bin" {
            continue;
        }
        if name == COMPOSITE_FILE {
            std::fs::write(opt_dir.join(name), opt_comp.as_bytes()).expect("write opt COMPOSITE");
        } else {
            std::fs::write(opt_dir.join(name), bytes).expect("write");
        }
    }
    for u in PackUse::ALL {
        let got = verify_composite_for_use(&opt_dir, u);
        if u == PackUse::ProtocolConstrainedRead {
            let err = got.expect_err("a use of the absent optional extension must refuse");
            assert_eq!(err.code(), Some("FCHEM-DATA-EXTENSION-MISSING"));
        } else {
            got.unwrap_or_else(|e| panic!("{} does not need protocol_ext: {e}", u.as_str()));
        }
    }

    // 3. 1,000-case seeded property: removing or 1-byte tampering a random mandatory extension
    //    refuses FCHEM-DATA-EXTENSION-MISSING for EVERY use that extension supports.
    let master = master_seed(SEED_BD_556_02);
    let manifest = CompositeManifest::parse(raw_comp).unwrap();
    let mut mode_hits = [0u64; 2]; // [tamper, remove]
    for case in 0..CASES_1000 {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let ext = ExtensionKind::ALL[rng.index(4)];
        let remove = rng.chance(50);
        mode_hits[usize::from(remove)] += 1;
        let part = manifest.part(ext.part_name()).expect("part");
        let dir = scratch("bd556-02-prop");
        for (name, bytes) in &base_pack.files {
            if name == &part.file {
                if remove {
                    continue;
                }
                let mut tampered = bytes.clone();
                let at = rng.index(tampered.len());
                tampered[at] ^= 1 << rng.below(8);
                std::fs::write(dir.join(name), &tampered).expect("write tampered");
            } else {
                std::fs::write(dir.join(name), bytes).expect("write");
            }
        }
        for &u in ext.supported_uses() {
            let err = verify_composite_for_use(&dir, u).expect_err(&format!(
                "seed={seed} case={case} ext={} remove={remove} use={}: expected FCHEM-DATA-EXTENSION-MISSING",
                ext.part_name(),
                u.as_str()
            ));
            assert_eq!(
                err.rule,
                Rule::ExtensionMissing,
                "seed={seed} case={case} ext={} remove={remove} use={}: wrong rule {err}",
                ext.part_name(),
                u.as_str()
            );
            assert_eq!(
                err.code(),
                Some("FCHEM-DATA-EXTENSION-MISSING"),
                "seed={seed} case={case}: wrong refusal code"
            );
        }
    }
    assert!(
        mode_hits[0] > 0 && mode_hits[1] > 0,
        "both remove and 1-byte tamper exercised: {mode_hits:?}"
    );

    let line = Line::check("BD-556.02", "mandatory-extension-detection-1000", started)
        .seed(master)
        .input("composite", b3(&base_pack.files[COMPOSITE_FILE]))
        .extra("cases", CASES_1000.to_string())
        .extra("tamper_cases", mode_hits[0].to_string())
        .extra("remove_cases", mode_hits[1].to_string())
        .render();
    emit("bd556_02.jsonl", &[line]);
}

#[test]
fn bd_556_02_a_use_needs_its_extension_even_when_the_manifest_does_not_list_it() {
    // Only provenance_ext and rights_ext: COMPOSITE has no row for the other two.
    let pack = simple_pack(
        "fchem-comp-bd556-unlisted",
        "1120",
        LicenseTier::OpenRedistributable,
    );
    let dir = plant_dir(&scratch("bd556-02-unlisted"), &pack.files);
    let view = downgrade_pack_dir(&dir, &[], None).expect("a view of the pack as it is");
    for u in PackUse::ALL {
        let needs_unlisted = matches!(
            u,
            PackUse::JointUncertaintyContrast | PackUse::ProtocolConstrainedRead
        );
        let full = verify_composite_for_use(&dir, u).map(|_| ());
        for (reader, got) in [("full", full), ("downgraded", view.check_use(u))] {
            match got {
                Ok(()) => assert!(!needs_unlisted, "{reader} view served {}", u.as_str()),
                Err(e) => {
                    assert!(needs_unlisted, "{reader} view refused {}: {e}", u.as_str());
                    assert_eq!(e.code(), Some("FCHEM-DATA-EXTENSION-MISSING"));
                }
            }
        }
    }
}

#[test]
fn bd_556_03_to_schema_is_checked_against_the_matrix_and_reports_every_loss() {
    let pack = full_four_ext_pack("fchem-comp-bd556-to", 5);
    let dir = plant_dir(&scratch("bd556-03-to"), &pack.files);
    let to = |target: &str| downgrade_pack_dir(&dir, &[], Some(target));

    // The legacy manifest has no extension rows, so it loses all four without any --strip.
    let legacy = to("fchem.composite-manifest.v0-legacy").expect("a registered target");
    assert_eq!(
        legacy.stripped_extensions,
        [
            "protocol_ext",
            "provenance_ext",
            "rights_ext",
            "uncertainty_ext"
        ]
    );
    assert_eq!(legacy.loss_report.dropped.len(), 4);
    assert!(!legacy.loss_report.summary.contains("no extensions dropped"));
    for ext in ExtensionKind::ALL {
        assert!(!legacy.retained_parts.iter().any(|p| p == ext.part_name()));
        for &permission in ext.withdrawn_permissions() {
            assert_eq!(
                legacy.restrict_permissions(&[permission]),
                Vec::<String>::new()
            );
        }
    }
    for u in PackUse::ALL {
        assert!(
            legacy.check_use(u).is_err(),
            "legacy view served {}",
            u.as_str()
        );
    }

    // One extension at an older schema: it is no longer whole, and the others are.
    let marginal = to("fchem.uncertainty-ext.v0-marginal").expect("a registered target");
    assert_eq!(marginal.stripped_extensions, ["uncertainty_ext"]);
    assert_eq!(
        marginal.restrict_permissions(&["ContrastGrant", "AnchoredDelta"]),
        ["AnchoredDelta"]
    );
    assert!(
        marginal
            .check_use(PackUse::JointUncertaintyContrast)
            .is_err()
    );
    assert!(marginal.check_use(PackUse::ProtocolConstrainedRead).is_ok());

    // A lossless target loses nothing.
    let same = to("fchem.uncertainty-ext.v2").expect("a registered target");
    assert!(same.loss_report.dropped.is_empty());
    assert!(same.check_use(PackUse::JointUncertaintyContrast).is_ok());

    // A target the matrix does not list, or lists only for a part this pack has not.
    for unknown in [
        "fchem.composite-manifest.v0",
        "fchem.uncertainty-ext.v99-unknown",
        "",
    ] {
        let err = to(unknown).expect_err("an unregistered target must refuse");
        assert_eq!(
            err.code(),
            Some("FCHEM-DATA-EXTENSION-MISSING"),
            "{unknown}"
        );
    }
    let plain = simple_pack(
        "fchem-comp-bd556-to-plain",
        "1120",
        LicenseTier::OpenRedistributable,
    );
    let plain_dir = plant_dir(&scratch("bd556-03-to-plain"), &plain.files);
    let err = downgrade_pack_dir(&plain_dir, &[], Some("fchem.uncertainty-ext.v0-marginal"))
        .expect_err("the pack has no uncertainty_ext to migrate");
    assert_eq!(err.code(), Some("FCHEM-DATA-EXTENSION-MISSING"));

    let dir_arg = dir.to_str().expect("UTF-8 path");
    let (code, stdout, stderr) = fchem_pack(&[
        "downgrade",
        "--to-schema",
        "fchem.uncertainty-ext.v99-unknown",
        dir_arg,
    ]);
    assert_eq!((code, stdout.as_str()), (Some(1), ""), "{stderr}");
    let (code, stdout, stderr) = fchem_pack(&[
        "downgrade",
        "--to-schema",
        "fchem.composite-manifest.v0-legacy",
        dir_arg,
    ]);
    assert_eq!(code, Some(0), "{stderr}");
    assert_eq!(stdout, legacy.encode());
}

#[test]
fn bd_556_03_the_loss_report_is_never_written_into_a_pack_or_partition() {
    let pack = full_four_ext_pack("fchem-comp-bd556-out", 6);
    let base = scratch("bd556-03-out");
    let root = base.join("data/chemdb");
    place(&pack, &root).expect("place");
    SealedCorpus::scan(&root, Partition::Root)
        .and_then(|c| c.write_seal_file())
        .expect("seal");
    let pack_dir = root.join(pack.pack_id.as_str());
    let link = base.join("link-to-the-pack");
    std::os::unix::fs::symlink(&pack_dir, &link).expect("symlink");
    let before = tree(&root);

    for out in [
        pack_dir.clone(),
        pack_dir.join("reports"),
        root.clone(),
        root.join("reports/today"),
        link,
    ] {
        let (code, stdout, stderr) = fchem_pack(&[
            "downgrade",
            "--strip",
            "uncertainty_ext",
            "--out",
            out.to_str().expect("UTF-8 path"),
            pack_dir.to_str().expect("UTF-8 path"),
        ]);
        assert_eq!(
            (code, stdout.as_str()),
            (Some(1), ""),
            "{}: {stderr}",
            out.display()
        );
    }
    assert_eq!(tree(&root), before);
    assert!(!pack_dir.join("reports").exists() && !root.join("reports").exists());
    SealedCorpus::scan(&root, Partition::Root)
        .and_then(|c| c.check_seal_file())
        .expect("the partition still scans and matches its SEAL");
}

#[test]
fn bd_556_03_downgrade_loss_report_and_1000_seeded_grants_never_wider_property() {
    let started = Instant::now();
    let base_pack = full_four_ext_pack("fchem-comp-bd556-03", 123);
    let pack_dir = scratch("bd556-03-pack");
    for (name, bytes) in &base_pack.files {
        std::fs::write(pack_dir.join(name), bytes).expect("write");
    }

    let full_grants = [
        "SeedPrior",
        "RankGrant",
        "ContrastGrant",
        "JointUncertaintyConsumer",
        "AnchoredDelta",
        "ProtocolBoundThresholdGrant",
        "LineageAudit",
        "ER-E1",
        "ChemdbPlacement",
        "RedistributeDerived",
        "RightsBackedUse",
    ];

    // 1. Unit test: stripping covariance names covariance fields and withdrawn ContrastGrant +
    //    joint-uncertainty consumers, retains marginal half-widths, carries `Downgraded`, and
    //    never widens or mints grants (INV-CLM-03).
    let view = downgrade_pack_dir(&pack_dir, &["uncertainty_ext"], None)
        .expect("downgrade stripping uncertainty_ext succeeds");
    assert_eq!(view.marker, "Downgraded");
    assert_eq!(view.loss_report.dropped.len(), 1);
    let d0 = &view.loss_report.dropped[0];
    assert_eq!(d0.extension, "uncertainty_ext");
    for field in ["covariance_matrix", "parameter_covariances", "joint_correlation_blocks"] {
        assert!(d0.dropped_fields.iter().any(|f| f == field), "missing dropped field {field}");
    }
    for perm in ["ContrastGrant", "JointUncertaintyConsumer"] {
        assert!(d0.withdrawn_permissions.iter().any(|p| p == perm), "missing withdrawn {perm}");
    }
    assert!(
        d0.retained_summary.contains("marginal half-widths retained"),
        "expected retained summary: {}",
        d0.retained_summary
    );
    let restricted = view.restrict_permissions(&full_grants);
    assert!(!restricted.iter().any(|g| g == "ContrastGrant" || g == "JointUncertaintyConsumer"));
    let orig_set: BTreeSet<&str> = full_grants.iter().copied().collect();
    for g in &restricted {
        assert!(orig_set.contains(g.as_str()), "downgrade minted grant `{g}`");
    }
    let use_err = view
        .check_use(PackUse::JointUncertaintyContrast)
        .expect_err("stripped uncertainty_ext must refuse JointUncertaintyContrast");
    assert_eq!(use_err.code(), Some("FCHEM-DATA-EXTENSION-MISSING"));

    // 2. Real CLI `fchem-pack downgrade --strip uncertainty_ext --out <dir> <pack-dir>`.
    let out_dir = scratch("bd556-03-cli-out");
    let (code, stdout, stderr) = fchem_pack(&[
        "downgrade",
        "--strip",
        "uncertainty_ext",
        "--out",
        out_dir.to_str().unwrap(),
        pack_dir.to_str().unwrap(),
    ]);
    assert_eq!(code, Some(0), "fchem-pack downgrade failed: {stderr}");
    assert!(stdout.contains("marker\tDowngraded\n"), "{stdout}");
    assert!(stdout.contains("ContrastGrant"), "{stdout}");
    let disk_report = std::fs::read_to_string(out_dir.join("LOSS_REPORT")).expect("LOSS_REPORT");
    assert_eq!(disk_report, stdout);

    // 3. 1,000-case seeded property: over random composites, original grant subsets, and stripped
    //    extension subsets, downgraded grants are NEVER wider than original grants (INV-CLM-03).
    let master = master_seed(SEED_BD_556_03);
    for case in 0..CASES_1000 {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);

        let mut selected_grants: Vec<&str> = Vec::new();
        for &g in &full_grants {
            if rng.chance(60) {
                selected_grants.push(g);
            }
        }
        let mut strip_exts: Vec<&str> = Vec::new();
        for ext in ExtensionKind::ALL {
            if rng.chance(50) {
                strip_exts.push(ext.part_name());
            }
        }
        let target_schema = if rng.chance(25) {
            Some("fchem.composite-manifest.v0-legacy")
        } else {
            None
        };

        let dv = downgrade_pack_dir(&pack_dir, &strip_exts, target_schema)
            .unwrap_or_else(|e| panic!("seed={seed} case={case} strip={strip_exts:?}: {e}"));
        assert_eq!(
            dv.marker, "Downgraded",
            "seed={seed} case={case}: missing Downgraded marker"
        );
        let after = dv.restrict_permissions(&selected_grants);
        let before_set: BTreeSet<&str> = selected_grants.iter().copied().collect();
        let after_set: BTreeSet<&str> = after.iter().map(String::as_str).collect();
        assert!(
            after_set.is_subset(&before_set),
            "seed={seed} case={case} strip={strip_exts:?} before={selected_grants:?} after={after:?} report={:?}: downgraded grants wider than original",
            dv.loss_report
        );
        for &stripped in &strip_exts {
            let kind = ExtensionKind::parse(stripped).unwrap();
            for &withdrawn in kind.withdrawn_permissions() {
                assert!(
                    !after_set.contains(withdrawn),
                    "seed={seed} case={case} strip={strip_exts:?} before={selected_grants:?} after={after:?}: retained withdrawn `{withdrawn}`"
                );
            }
            for &u in kind.supported_uses() {
                let err = dv.check_use(u).expect_err(&format!(
                    "seed={seed} case={case} strip={strip_exts:?} use={}: must refuse",
                    u.as_str()
                ));
                assert_eq!(err.code(), Some("FCHEM-DATA-EXTENSION-MISSING"));
            }
        }
    }

    let line = Line::check("BD-556.03", "downgrade-grants-never-wider-1000", started)
        .seed(master)
        .input("composite", b3(&base_pack.files[COMPOSITE_FILE]))
        .input("loss_report", b3(disk_report.as_bytes()))
        .extra("cases", CASES_1000.to_string())
        .extra("grants_before", json_str(&full_grants.join(",")))
        .extra("grants_after", json_str(&restricted.join(",")))
        .render();
    emit("bd556_03.jsonl", &[line]);
}

#[test]
fn bd_556_04_pack_compat_matrix_and_1000_seeded_lossless_roundtrip_property() {
    let started = Instant::now();
    let matrix = CompatMatrix::load(&workspace().join(PACK_COMPAT_FILE))
        .expect("load registries/pack-compat.toml");
    assert_eq!(matrix.schema, "fchem.pack-compat.v1");

    let lossless_entries: Vec<_> = matrix
        .entries
        .iter()
        .filter(|e| e.mode == MigrationMode::Lossless)
        .collect();
    let lossy_entries: Vec<_> = matrix
        .entries
        .iter()
        .filter(|e| e.mode == MigrationMode::Lossy)
        .collect();
    assert_eq!(lossless_entries.len(), 4, "expected 4 lossless pairs");
    assert!(lossy_entries.len() >= 4, "expected >=4 lossy pairs");

    let pid = PackId::parse("fchem-compat-bd556-04").unwrap();
    let dummy_digest = [0x44u8; 32];

    // 1. Unit test: unlisted pair refuses FCHEM-DATA-EXTENSION-MISSING.
    let unlisted = matrix
        .migrate(
            &pid,
            dummy_digest,
            "fchem.uncertainty-ext.v1",
            "fchem.uncertainty-ext.v99-unknown",
            b"fchem.uncertainty-ext.v1\nmarginal\tg0\t1.0\n",
        )
        .expect_err("unlisted schema pair must refuse");
    assert_eq!(unlisted.rule, Rule::ExtensionMissing);
    assert_eq!(unlisted.code(), Some("FCHEM-DATA-EXTENSION-MISSING"));

    // 2. Unit test: every lossy entry runs one way with a non-empty LossReport and refuses reverse.
    for entry in &lossy_entries {
        let sample = match entry.to_schema.as_str() {
            "fchem.uncertainty-ext.v0-marginal" => {
                format!("{}\ncovariance\ta\tb\t12.5\nmarginal\ta\t1.0\n", entry.from_schema)
            }
            "fchem.protocol-ext.v0-untyped" => {
                format!("{}\nprotocol_id\tP1\nextraction_convention\tharmonic\ninstrument_axis\t1Hz\nvalue\t42\n", entry.from_schema)
            }
            "fchem.composite-manifest.v0-legacy" => {
                format!(
                    "{}\npack_id\t{pid}\npart\tcompiled\tpack.bin\tmaterial-tsv-v1\tmandatory\t00\n\
                     part\tuncertainty_ext\tuncertainty_ext.bin\tfchem.uncertainty-ext.v1\tmandatory\t11\n",
                    entry.from_schema
                )
            }
            _ => format!("{}\nkey\tval\n", entry.from_schema),
        };
        let out = matrix
            .migrate(&pid, dummy_digest, &entry.from_schema, &entry.to_schema, sample.as_bytes())
            .unwrap_or_else(|e| panic!("lossy {} -> {} failed: {e}", entry.from_schema, entry.to_schema));
        let lr = out
            .loss_report()
            .unwrap_or_else(|| panic!("lossy {} -> {} missing LossReport", entry.from_schema, entry.to_schema));
        assert!(!lr.dropped.is_empty());
        assert!(!lr.withdrawn_permissions().is_empty());

        let rev = matrix
            .migrate(&pid, dummy_digest, &entry.to_schema, &entry.from_schema, out.bytes())
            .expect_err("lossy migration must not run in reverse");
        assert_eq!(rev.rule, Rule::ExtensionMissing);
    }

    // 3. Metamorphic: 1,000 seeded payloads PER listed lossless pair (both directions: v1->v2->v1
    //    AND v2->v1->v2) round-trip byte-identically (§56.0 rule 3).
    let master = master_seed(SEED_BD_556_04);
    let mut total_roundtrips = 0u64;
    for (pair_idx, entry) in lossless_entries.iter().enumerate() {
        assert!(entry.bidirectional, "lossless pair must be bidirectional");
        for case in 0..CASES_1000 {
            let seed = case_seed(master ^ ((pair_idx as u64).wrapping_mul(0x9e37_79b9)), case);
            let mut rng = Rng::new(seed);
            let n_rows = 1 + rng.index(8);
            let mut body = String::new();
            for r in 0..n_rows {
                body.push_str(&format!(
                    "\nrow_{r}\t{}\t{}\t{}",
                    rng.next_u64() % 10_000,
                    rng.next_u64() % 100_000,
                    rng.next_u64() % 97
                ));
            }
            let fwd_in = format!("{}{body}\n", entry.from_schema).into_bytes();
            let mid = matrix
                .migrate(&pid, dummy_digest, &entry.from_schema, &entry.to_schema, &fwd_in)
                .unwrap_or_else(|e| {
                    panic!(
                        "seed={seed} pair={}->{} fwd failed: {e}",
                        entry.from_schema, entry.to_schema
                    )
                });
            assert!(mid.loss_report().is_none(), "seed={seed}: lossless emitted LossReport");
            let back = matrix
                .migrate(&pid, dummy_digest, &entry.to_schema, &entry.from_schema, mid.bytes())
                .unwrap_or_else(|e| {
                    panic!(
                        "seed={seed} pair={}->{} back failed: {e}",
                        entry.to_schema, entry.from_schema
                    )
                });
            assert_eq!(
                back.bytes(),
                fwd_in.as_slice(),
                "seed={seed} pair={}->{} round-trip mismatch: in={} out={}",
                entry.from_schema,
                entry.to_schema,
                b3(&fwd_in),
                b3(back.bytes())
            );

            // Reverse start (v2 -> v1 -> v2) must also round-trip byte-identically.
            let rev_in = format!("{}{body}\n", entry.to_schema).into_bytes();
            let rev_mid = matrix
                .migrate(&pid, dummy_digest, &entry.to_schema, &entry.from_schema, &rev_in)
                .expect("v2->v1");
            let rev_back = matrix
                .migrate(&pid, dummy_digest, &entry.from_schema, &entry.to_schema, rev_mid.bytes())
                .expect("v1->v2");
            assert_eq!(
                rev_back.bytes(),
                rev_in.as_slice(),
                "seed={seed} rev pair={}->{} round-trip mismatch: in={} out={}",
                entry.to_schema,
                entry.from_schema,
                b3(&rev_in),
                b3(rev_back.bytes())
            );
            total_roundtrips += 1;
        }
    }
    assert_eq!(total_roundtrips, 4 * CASES_1000);

    let line = Line::check("BD-556.04", "pack-compat-lossless-roundtrip-4000", started)
        .seed(master)
        .input("pack_compat_toml", b3_of(&matrix.digest))
        .extra("lossless_pairs", lossless_entries.len().to_string())
        .extra("cases_per_pair", CASES_1000.to_string())
        .extra("total_cases", total_roundtrips.to_string())
        .render();
    emit("bd556_04.jsonl", &[line]);
}

#[test]
fn bd_556_04_a_lossy_migration_drops_only_the_rows_it_names_and_refuses_others() {
    let matrix =
        CompatMatrix::load(&workspace().join(PACK_COMPAT_FILE)).expect("load the registry");
    assert_eq!(
        CompatMatrix::committed().expect("the built-in copy"),
        matrix
    );
    let pack = full_four_ext_pack("fchem-comp-bd556-rows", 7);
    let run = |from: &str, to: &str, payload: &[u8]| {
        matrix.migrate(&pack.pack_id, [0x44; 32], from, to, payload)
    };

    // Real parts: exactly the named rows go.
    let marginal = run(
        "fchem.uncertainty-ext.v1",
        "fchem.uncertainty-ext.v0-marginal",
        &pack.files["uncertainty_ext.bin"],
    )
    .expect("migrates");
    assert_eq!(
        marginal.bytes(),
        b"fchem.uncertainty-ext.v0-marginal\nmarginal\tg0\t5.0\n"
    );
    let composite = std::str::from_utf8(&pack.files[COMPOSITE_FILE]).expect("UTF-8");
    let want: String = composite
        .replace(
            "fchem.composite-manifest.v1",
            "fchem.composite-manifest.v0-legacy",
        )
        .lines()
        .filter(|l| {
            ExtensionKind::ALL
                .iter()
                .all(|e| !l.starts_with(&format!("part\t{}\t", e.part_name())))
        })
        .map(|l| format!("{l}\n"))
        .collect();
    let legacy = run(
        "fchem.composite-manifest.v1",
        "fchem.composite-manifest.v0-legacy",
        composite.as_bytes(),
    )
    .expect("migrates");
    assert_eq!(String::from_utf8_lossy(legacy.bytes()), want);

    // A row the entry names nowhere is a loss, or a leftover, that the report could not mention.
    for (from, to, row) in [
        (
            "fchem.uncertainty-ext.v1",
            "fchem.uncertainty-ext.v0-marginal",
            "correlation\ta\tb\t0.9",
        ),
        (
            "fchem.protocol-ext.v1",
            "fchem.protocol-ext.v0-untyped",
            "value_unit\tPa",
        ),
        (
            "fchem.composite-manifest.v1",
            "fchem.composite-manifest.v0-legacy",
            "part\tcalibration_ext\tcalibration_ext.bin\tfchem.calibration-ext.v1\tmandatory\t00",
        ),
        (
            "fchem.uncertainty-ext.v1",
            "fchem.uncertainty-ext.v0-marginal",
            "\nmarginal\ta\t1.0",
        ),
    ] {
        let err = run(from, to, format!("{from}\n{row}\n").as_bytes())
            .expect_err("an unnamed row must refuse");
        assert_eq!(err.rule, Rule::EmitGrammar, "{row:?}: {err}");
    }

    // The registry cannot declare a loss without its rows, or lose an extension and keep its permission.
    let text = std::fs::read_to_string(workspace().join(PACK_COMPAT_FILE)).expect("read");
    for hidden in [
        r#", "ChemdbPlacement""#,
        r#", "RightsBackedUse""#,
        r#", "ER-E1""#,
        r#""protocol_id", "extraction_convention", "instrument_axis""#,
    ] {
        let edited = text.replacen(hidden, "", 1);
        assert_ne!(edited, text, "{hidden} is not in the registry");
        let err = CompatMatrix::parse(&edited).expect_err("a hidden loss must refuse");
        assert_eq!(err.rule, Rule::EmitGrammar, "{hidden}: {err}");
    }
}

fn b3_hex_tag(tag: &str) -> String {
    let h = hash_bytes(tag.as_bytes());
    b3_of(&h.0)
}

fn bd556_05_rights(id: &str) -> RightsRecord {
    let mut grants = BTreeMap::new();
    for p in Purpose::ALL {
        grants.insert(
            p,
            Grant::new(true, PurposeScope::AnyUse, vec![Condition::Attribution]).unwrap(),
        );
    }
    RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source(id.to_owned()),
        grants,
        provisional: Vec::new(),
        basis: RightsBasis::Licence {
            spdx_or_ref: "CC-BY-4.0".to_owned(),
            text_hash: b3_hex_tag("CC-BY-4.0"),
        },
        jurisdiction: vec!["US".to_owned()],
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_hex_tag(id)],
        rationale: format!("BD-556.05 OPEN-DATA-91 fixture {id}"),
        signed_by: [
            CuratorId::new("curator-a").unwrap(),
            CuratorId::new("curator-b").unwrap(),
        ],
    })
    .expect("rights record")
}

fn bd556_05_chain() -> ProvenanceChain {
    let grp = DependenceGroupId::from_full_bytes(hash_bytes(b"bd556-05-grp").0);
    ProvenanceChain {
        root: OfferedChainRoot::Authenticated(ChainRoot::LabAcquisition {
            raw: RawPayloadRef(hash_bytes(b"bd556-05-raw").0),
            specimen: SpecimenRef::from_full_bytes(hash_bytes(b"bd556-05-sp").0),
        }),
        primary_event_groups: vec![grp],
        steps: vec![ChainStep {
            role: TransformRole::Acquisition,
            receipt: StepReceiptKind::IngestReceipt,
            measurement_model: Some(MeasurementModelRef(hash_bytes(b"bd556-05-mm").0)),
            uncertainty_stated: true,
            latent: None,
        }],
    }
}

fn bd556_05_material_pack(pid: &str) -> MaterialPack {
    let citation = format!("BD-556.05 fixture {pid}");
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
    claims
        .insert_claim(PropertyClaim {
            key: PropertyKey::new("melting_temperature", Dims([0, 0, 0, 1, 0, 0])),
            value: PropertyValue::Scalar {
                value: 301.15,
                dims: Dims([0, 0, 0, 1, 0, 0]),
            },
            validity: ValidityDomain::unconstrained().with_quantity(
                "temperature",
                QuantitySpec::dimensional(Dims([0, 0, 0, 1, 0, 0])),
                270.0,
                340.0,
            ),
            uncertainty: UncertaintyModel::Unstated,
            interpolation: InterpolationPolicy::ConstantWithinValidity,
            observations: vec![obs],
            provenance: prov,
        })
        .unwrap();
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

#[test]
fn bd_556_05_open_data_91_export_waits_while_local_use_proceeds() {
    let started = Instant::now();
    let pid = "fchem-open-data-91-bd556";
    let nl05_ext = Extension {
        name: "provenance_ext".to_owned(),
        schema: ProvenanceExt::SCHEMA.to_owned(),
        bytes: ProvenanceExt {
            chains: vec![Nl05Chain {
                claims: ClaimSelector::Every,
                root: Some(Nl05Root {
                    kind: RootKind::LabAcquisition,
                    record: [0x2b; 32],
                }),
                root_label: "BD-556.05 fixture".to_owned(),
                steps: Vec::new(),
            }],
        }
        .encode()
        .into_bytes(),
    };
    let unc_ext = Extension {
        name: "uncertainty_ext".to_owned(),
        schema: "fchem.uncertainty-ext.v1".to_owned(),
        bytes: b"fchem.uncertainty-ext.v1\ncovariance\ttm\tdh\t0.15\nmarginal\ttm\t0.5\n".to_vec(),
    };
    let prot_ext = Extension {
        name: "protocol_ext".to_owned(),
        schema: "fchem.protocol-ext.v1".to_owned(),
        bytes: b"fchem.protocol-ext.v1\nprotocol_id\tPROT-DSC-01\nextraction_convention\tonset\n"
            .to_vec(),
    };
    let origin = IngestCapability::issue_for_admission_fixtures()
        .measured(ObservationRef::from_full_bytes(hash_bytes(pid.as_bytes()).0));

    let rights = bd556_05_rights(pid);
    let mut unhomed = emit_agnostic(&AgnosticEmitRequest {
        pack_id: PackId::parse(pid).unwrap(),
        family: PackKind::MaterialTsvV1,
        payload: FamilyPayload::Material {
            pack: bd556_05_material_pack(pid),
            card_state: None,
            declared_size_bytes: None,
        },
        licence: RightsExt {
            tier: LicenseTier::OpenRedistributable,
            licence: "CC-BY-4.0".to_owned(),
            licence_map: None,
            resolution: "applied".to_owned(),
        },
        origin,
        role: PackRole::Observation,
        consumer: "fchem-protocol".to_owned(),
        rights_id: rights.id.clone(),
        provenance: Vec::new(),
        supersedes: None,
        extensions: vec![nl05_ext, unc_ext, prot_ext],
        required_axes: Vec::new(),
        present_axes: Vec::new(),
        input_selection: Some("sel-open-data-91".to_owned()),
        mandatory_extensions_upstream_homed: false,
    })
    .expect("unhomed composite emits");
    // Pin parity so OPEN-DATA-91 is the sole gate tested on UpstreamStaging.
    unhomed.parity = Parity::Pinned;

    let chain = bd556_05_chain();
    let ctx = DestinationPlacementContext {
        chain: &chain,
        rights: &rights,
        input_rights: &[],
        as_of: Date::new(2026, 12, 20).unwrap(),
        commercial: false,
        internal: true,
        freeze: None,
        is_inferred_record: false,
    };

    let ws = scratch("bd556-05-ws");
    let upstream = StorageDestination::UpstreamStaging {
        frankensim_rev: FRANKENSIM_REV.to_owned(),
    };

    // 1. Export (UpstreamStaging) waits under OPEN-DATA-91 -> refuses FCHEM-DATA-EXTENSION-MISSING
    //    and writes ZERO bytes under staging/upstream/.
    let export_err = place_to_destination(&unhomed, &ctx, &ws, &upstream)
        .expect_err("unhomed mandatory extensions must not stage for upstream export");
    assert_eq!(export_err.rule, Rule::ExtensionMissing);
    assert_eq!(export_err.code(), Some("FCHEM-DATA-EXTENSION-MISSING"));
    assert!(
        !ws.join("staging/upstream").exists(),
        "refused UpstreamStaging must write zero bytes"
    );

    // 2. Local placement (`data/chemdb`), sealing, and local composite reads PROCEED unimpeded.
    let local = place_to_destination(&unhomed, &ctx, &ws, &StorageDestination::Chemdb)
        .expect("local Chemdb placement must not be blocked by OPEN-DATA-91");
    assert!(local.written_dir.join(COMPOSITE_FILE).is_file());
    let sealed = SealedCorpus::scan(&ws.join("data/chemdb"), Partition::Root)
        .expect("local corpus sealing must succeed");
    assert!(sealed.packs.contains_key(&unhomed.pack_id));
    let full = verify_composite_for_use(&local.written_dir, PackUse::JointUncertaintyContrast)
        .expect("local composite verification must succeed");
    assert_eq!(
        full.composite_digest,
        sealed.packs[&unhomed.pack_id].entry.composite_digest
    );

    // 3. A legacy consumer reading it gets ONLY a declared Downgraded view with LossReport.
    let legacy = downgrade_pack_dir(
        &local.written_dir,
        &["uncertainty_ext", "protocol_ext"],
        Some("fchem.composite-manifest.v0-legacy"),
    )
    .expect("legacy consumer gets declared Downgraded view");
    assert_eq!(legacy.marker, "Downgraded");
    // The two asked for, and the two more that the legacy manifest cannot carry.
    assert_eq!(legacy.loss_report.dropped.len(), 4);
    assert!(legacy
        .check_use(PackUse::JointUncertaintyContrast)
        .is_err());

    // 4. Control: once upstream defines a home (`mandatory_extensions_upstream_homed = true`),
    //    UpstreamStaging succeeds under staging/upstream/<rev>/data/matdb/fchem-v1/.
    let mut homed = unhomed.clone();
    homed.mandatory_extensions_upstream_homed = true;
    let staged = place_to_destination(&homed, &ctx, &ws, &upstream)
        .expect("homed mandatory extensions stage cleanly");
    assert!(staged.written_dir.starts_with(ws.join("staging/upstream")));

    let line = Line::check("BD-556.05", "open-data-91-export-waits-local-proceeds", started)
        .input("composite", b3_of(&full.composite_digest))
        .input("local_seal", b3_of(&sealed.digest))
        .extra("export_refusal", json_str(export_err.code().unwrap()))
        .extra("legacy_marker", json_str(legacy.marker))
        .render();
    emit("bd556_05.jsonl", &[line]);
}
