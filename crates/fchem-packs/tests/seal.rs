//! BD-052.04: pack ids (NL-02, append-only lineage), the CorpusSeal, and `fchem-pack seal`.
//!
//! Green does NOT prove: that the seal resists a writer who rewrites both the packs and the SEAL file (the seal is an
//! integrity digest, not a signature), or anything about the real data/chemdb corpus, which holds no packs at M0.

mod support;

use fchem_packs::Rule;
use fchem_packs::emit::material_tsv::{self, TsvFiles};
use fchem_packs::emit::{EmittedPack, Extension, emit, place};
use fchem_packs::licence::LicenseTier;
use fchem_packs::pack::{
    COMPOSITE_FILE, CompositeManifest, PackId, Part, RightsExt, check_lineage,
};
use fchem_packs::seal::{Partition, SealedCorpus, open_pack, seal_digest};
use std::path::Path;
use std::process::Command;
use std::time::Instant;
use support::{
    CASES, Line, Rng, b3, b3_of, case_seed, emit as emit_log, json_str, master_seed, material,
    measured, random_scalars, request, scratch,
};

#[test]
fn pack_ids_follow_nl_02_and_lineage() {
    let started = Instant::now();
    let refused = [
        "frankensim-glass-duran",
        "glass-duran",
        "fchem-",
        "fchem-glass",
        "fchem-Glass-duran",
        "fchem-glass-dur an",
        "fchem-glass-durän",
    ];
    for id in refused {
        assert_eq!(PackId::parse(id).expect_err(id).rule, Rule::PackId, "{id}");
    }
    let long = format!("fchem-glass-{}", "a".repeat(128 - "fchem-glass-".len()));
    assert_eq!(long.len(), 128);
    PackId::parse(&long).expect("128 bytes is allowed");
    assert_eq!(
        PackId::parse(&format!("{long}b"))
            .expect_err("129 bytes")
            .rule,
        Rule::PackId
    );

    let base = PackId::parse("fchem-glass-duran").expect("base");
    let r2 = PackId::parse("fchem-glass-duran-r2").expect("revision");
    assert_eq!(
        (r2.revision(), r2.base(), r2.family()),
        (Some(2), "fchem-glass-duran", "glass")
    );
    assert_eq!(
        check_lineage(&r2, None)
            .expect_err("revision without link")
            .rule,
        Rule::AppendOnly
    );
    assert_eq!(
        check_lineage(&base, Some(&r2))
            .expect_err("link without revision")
            .rule,
        Rule::AppendOnly
    );
    let other = PackId::parse("fchem-glass-pyrex").expect("other");
    assert_eq!(
        check_lineage(&r2, Some(&other))
            .expect_err("other base")
            .rule,
        Rule::AppendOnly
    );
    let r3 = PackId::parse("fchem-glass-duran-r3").expect("r3");
    assert_eq!(
        check_lineage(&r2, Some(&r3))
            .expect_err("later revision")
            .rule,
        Rule::AppendOnly
    );
    check_lineage(&r2, Some(&base)).expect("honest supersede");
    check_lineage(&r3, Some(&r2)).expect("honest supersede");
    check_lineage(&base, None).expect("first revision");

    // place() is append-only: the same id twice refuses.
    let ws = scratch("seal-append-only");
    let pack = support::simple_pack(
        "fchem-glass-duran",
        "2230",
        LicenseTier::OpenRedistributable,
    );
    place(&pack, &ws.join("data/chemdb")).expect("first placement");
    assert_eq!(
        place(&pack, &ws.join("data/chemdb"))
            .expect_err("overwrite")
            .rule,
        Rule::AppendOnly
    );
    let line = Line::check("BD-052.04", "seal/pack-id", started)
        .input("ids", b3(refused.join("\n").as_bytes()))
        .render();
    emit_log("bd052_04_pack_id.jsonl", &[line]);
}

/// A seeded corpus of 2–4 measured packs, T-OPEN or T-FACTS, each with an uncertainty extension.
fn corpus(rng: &mut Rng, tag: u64) -> Vec<EmittedPack> {
    let n = 2 + rng.index(3);
    (0..n)
        .map(|i| {
            let id = format!("fchem-seal-c{tag}-p{i}");
            let m = material(
                &id,
                &format!("source document {tag}/{i}"),
                "CC-BY-4.0",
                &random_scalars(rng),
            );
            let tier = if rng.chance(50) {
                LicenseTier::OpenRedistributable
            } else {
                LicenseTier::AttributedFactsBounded
            };
            let mut req = request(&id, m, measured(3), tier);
            req.extensions.push(Extension {
                name: "uncertainty_ext".to_owned(),
                schema: "fchem.uncertainty-ext.v1".to_owned(),
                bytes: format!(
                    "fchem.uncertainty-ext.v1\ncovariance\tc0\tc0\t{}\n",
                    1 + rng.below(1000)
                )
                .into_bytes(),
            });
            emit(&req).expect("corpus pack emits")
        })
        .collect()
}

/// Write packs into `chemdb` in the given pack order, each pack's files in a shuffled order.
fn write_shuffled(rng: &mut Rng, chemdb: &Path, packs: &[&EmittedPack]) {
    for pack in packs {
        let dir = chemdb.join(pack.pack_id.as_str());
        std::fs::create_dir_all(&dir).expect("mkdir");
        let mut files: Vec<_> = pack.files.iter().collect();
        rng.shuffle(&mut files);
        for (name, bytes) in files {
            std::fs::write(dir.join(name), bytes).expect("write");
        }
    }
}

#[test]
fn seal_is_independent_of_file_order() {
    let started = Instant::now();
    let master = master_seed(0x5eed_0052_0004);
    for case in 0..CASES {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let packs = corpus(&mut rng, case);
        let mut order: Vec<&EmittedPack> = packs.iter().collect();
        let (a, b) = (scratch("seal-order-a"), scratch("seal-order-b"));
        write_shuffled(&mut rng, &a, &order);
        rng.shuffle(&mut order);
        write_shuffled(&mut rng, &b, &order);
        let sa =
            SealedCorpus::scan(&a, Partition::Root).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        let sb =
            SealedCorpus::scan(&b, Partition::Root).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        assert_eq!(sa.digest, sb.digest, "seed {seed}");
        assert_eq!(sa.seal_text(), sb.seal_text(), "seed {seed}");
        // The digest function itself is order-free over its entries.
        let mut entries: Vec<_> = sa.packs.values().map(|p| p.entry.clone()).collect();
        rng.shuffle(&mut entries);
        assert_eq!(seal_digest(&entries), sa.digest, "seed {seed}");
    }
    let line = Line::check("BD-052.04", "seal/file-order-property", started)
        .seed(master)
        .extra("cases", CASES.to_string())
        .render();
    emit_log("bd052_04_order.jsonl", &[line]);
}

/// Rewrite one part file and its digest in COMPOSITE (a consistent re-emission), returning nothing.
fn rewrite_part(dir: &Path, part: &str, bytes: &[u8]) {
    let text = std::fs::read_to_string(dir.join(COMPOSITE_FILE)).expect("COMPOSITE");
    let mut composite = CompositeManifest::parse(&text).expect("parse COMPOSITE");
    let p = composite
        .parts
        .iter_mut()
        .find(|p| p.name == part)
        .expect("part");
    p.digest = *fs_blake3::hash_bytes(bytes).as_bytes();
    std::fs::write(dir.join(&p.file), bytes).expect("write part");
    std::fs::write(dir.join(COMPOSITE_FILE), composite.encode()).expect("write COMPOSITE");
}

#[test]
fn tamper_retier_and_covariance_change_each_change_the_seal() {
    let started = Instant::now();
    let master = master_seed(0x5eed_0052_0005);
    let mut seen = [0u64; 3];
    for case in 0..CASES {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let packs = corpus(&mut rng, case);
        let chemdb = scratch("seal-tamper").join("data/chemdb");
        for p in &packs {
            place(p, &chemdb).expect("place");
        }
        let before = SealedCorpus::scan(&chemdb, Partition::Root).expect("scan");
        before.write_seal_file().expect("SEAL");
        let victim = &packs[rng.index(packs.len())];
        let dir = chemdb.join(victim.pack_id.as_str());
        let kind = rng.index(3);
        seen[kind] += 1;
        match kind {
            0 => {
                // One-byte tamper of a random part: detected on its own, and when COMPOSITE is rewritten to match,
                // the seal moves and the SEAL file no longer agrees.
                let names: Vec<&String> = victim
                    .files
                    .keys()
                    .filter(|n| *n != COMPOSITE_FILE)
                    .collect();
                let name = names[rng.index(names.len())];
                let mut bytes = victim.files[name].clone();
                let at = rng.index(bytes.len());
                bytes[at] ^= 1 << rng.below(8);
                std::fs::write(dir.join(name), &bytes).expect("tamper");
                let refusal = SealedCorpus::scan(&chemdb, Partition::Root).expect_err("raw tamper");
                assert!(
                    matches!(refusal.rule, Rule::CorpusLayout | Rule::ExtensionMissing),
                    "seed {seed}: {refusal}"
                );
                if name != "pack.bin" {
                    let composite = CompositeManifest::parse(
                        std::str::from_utf8(&victim.files[COMPOSITE_FILE]).expect("utf8"),
                    )
                    .expect("composite");
                    let part = composite
                        .parts
                        .iter()
                        .find(|p| &p.file == name)
                        .expect("listed")
                        .name
                        .clone();
                    rewrite_part(&dir, &part, &bytes);
                    if let Ok(after) = SealedCorpus::scan(&chemdb, Partition::Root) {
                        assert_ne!(after.digest, before.digest, "seed {seed}: tamper of {name}");
                        assert!(after.check_seal_file().is_err(), "seed {seed}");
                    }
                }
            }
            1 => {
                // Re-tier with every pack byte unchanged: only rights_ext moves.
                let text = std::str::from_utf8(&victim.files["rights_ext.tsv"]).expect("utf8");
                let mut rights = RightsExt::parse(text).expect("rights");
                rights.tier = if rights.tier == LicenseTier::OpenRedistributable {
                    LicenseTier::AttributedFactsBounded
                } else {
                    LicenseTier::OpenRedistributable
                };
                rewrite_part(&dir, "rights_ext", rights.encode().as_bytes());
                let after =
                    SealedCorpus::scan(&chemdb, Partition::Root).expect("re-tiered corpus scans");
                assert_eq!(
                    after.packs[&victim.pack_id].entry.content_hash,
                    before.packs[&victim.pack_id].entry.content_hash
                );
                assert_ne!(after.digest, before.digest, "seed {seed}: re-tier");
                assert!(after.check_seal_file().is_err(), "seed {seed}");
            }
            _ => {
                // Covariance-only change: compiled bytes identical, uncertainty extension differs.
                let ext = &victim.files["uncertainty_ext.bin"];
                let changed = String::from_utf8(ext.clone())
                    .expect("utf8")
                    .replace("\tc0\tc0\t", "\tc0\tc0\t9");
                rewrite_part(&dir, "uncertainty_ext", changed.as_bytes());
                let after =
                    SealedCorpus::scan(&chemdb, Partition::Root).expect("covariance change scans");
                assert_eq!(
                    after.packs[&victim.pack_id].entry.content_hash,
                    before.packs[&victim.pack_id].entry.content_hash
                );
                assert_ne!(after.digest, before.digest, "seed {seed}: covariance");
            }
        }
    }
    assert!(seen.iter().all(|&n| n > 0), "every arm ran: {seen:?}");
    let line = Line::check(
        "BD-052.04",
        "seal/tamper-retier-covariance-property",
        started,
    )
    .seed(master)
    .extra("cases", CASES.to_string())
    .extra("arms", format!("[{},{},{}]", seen[0], seen[1], seen[2]))
    .render();
    emit_log("bd052_04_tamper.jsonl", &[line]);
}

#[test]
fn deleted_extension_and_stray_file_refuse() {
    let ws = scratch("seal-layout");
    let chemdb = ws.join("data/chemdb");
    let mut rng = Rng::new(7);
    let packs = corpus(&mut rng, 9_999);
    for p in &packs {
        place(p, &chemdb).expect("place");
    }
    // A stray file in a pack directory, and one at the partition root.
    let dir = chemdb.join(packs[0].pack_id.as_str());
    std::fs::write(dir.join("notes.txt"), b"x").expect("stray");
    assert_eq!(
        SealedCorpus::scan(&chemdb, Partition::Root)
            .expect_err("stray")
            .rule,
        Rule::CorpusLayout
    );
    std::fs::rename(dir.join("notes.txt"), ws.join("notes.txt")).expect("move stray out");
    // A missing mandatory extension: moved out of the pack, never deleted.
    std::fs::rename(
        dir.join("uncertainty_ext.bin"),
        ws.join("uncertainty_ext.bin"),
    )
    .expect("move ext out");
    let refusal = SealedCorpus::scan(&chemdb, Partition::Root).expect_err("missing extension");
    assert_eq!(
        refusal.code(),
        Some("FCHEM-DATA-EXTENSION-MISSING"),
        "{refusal}"
    );
    std::fs::rename(
        ws.join("uncertainty_ext.bin"),
        dir.join("uncertainty_ext.bin"),
    )
    .expect("restore");
    SealedCorpus::scan(&chemdb, Partition::Root).expect("restored corpus scans");
    // A T-SHAREALIKE pack in the root partition.
    let share = support::simple_pack("fchem-share-fixture", "1", LicenseTier::ShareAlikeIsolated);
    place(&share, &chemdb).expect("place share-alike");
    assert_eq!(
        SealedCorpus::scan(&chemdb, Partition::Root)
            .expect_err("share-alike in root")
            .rule,
        Rule::CoPack
    );
}

#[test]
fn fchem_pack_seal_writes_checks_and_resolves() {
    let started = Instant::now();
    let ws = scratch("seal-bin");
    let chemdb = ws.join("data/chemdb");
    let mut rng = Rng::new(11);
    let packs = corpus(&mut rng, 4_242);
    for p in &packs {
        place(p, &chemdb).expect("place");
    }
    let bin = env!("CARGO_BIN_EXE_fchem-pack");
    let run = |args: &[&str]| {
        let out = Command::new(bin)
            .args(args)
            .output()
            .expect("run fchem-pack");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };
    let root = ws.to_str().expect("utf-8 path");
    let (code, _, err) = run(&["seal", "--root", root]);
    assert_eq!(
        code,
        Some(1),
        "no SEAL yet for a non-empty partition: {err}"
    );
    let (code, out, err) = run(&["seal", "--root", root, "--write"]);
    assert_eq!(code, Some(0), "{out}{err}");
    let (code, out, err) = run(&["seal", "--root", root]);
    assert_eq!(code, Some(0), "{out}{err}");
    let seal = std::fs::read(chemdb.join("SEAL")).expect("SEAL written");
    let expected = SealedCorpus::scan(&chemdb, Partition::Root)
        .expect("scan")
        .seal_text();
    assert_eq!(seal, expected.as_bytes());
    let id = packs[0].pack_id.as_str();
    let (code, out, _) = run(&["resolve", "--root", root, id]);
    assert_eq!(code, Some(0));
    assert!(out.starts_with(&format!("{id}\t")), "{out}");
    let (code, _, err) = run(&["resolve", "--root", root, "fchem-seal-not-there"]);
    assert_eq!(code, Some(1), "{err}");
    // A stale SEAL (one pack byte rewritten consistently) is refused by the check.
    let dir = chemdb.join(id);
    let ext = std::fs::read(dir.join("uncertainty_ext.bin")).expect("ext");
    let mut changed = ext.clone();
    changed.push(b'\n');
    rewrite_part(&dir, "uncertainty_ext", &changed);
    let (code, _, err) = run(&["seal", "--root", root]);
    assert_eq!(code, Some(1), "stale SEAL accepted: {err}");
    let (code, _, _) = run(&["frobnicate"]);
    assert_eq!(code, Some(2));
    let line = Line::check("BD-052.04", "seal/fchem-pack-bin", started)
        .input("seal", b3(&seal))
        .extra("packs", packs.len().to_string())
        .extra(
            "seal_digest",
            json_str(&b3_of(
                &SealedCorpus::scan(&chemdb, Partition::Root)
                    .map(|c| c.digest)
                    .unwrap_or([0; 32]),
            )),
        )
        .render();
    emit_log("bd052_04_bin.jsonl", &[line]);
}

#[test]
fn tampered_properties_tsv_with_recomputed_composite_refuses_scan() {
    let pack = support::simple_pack(
        "fchem-seal-source-check",
        "1000",
        LicenseTier::OpenRedistributable,
    );
    let clean = std::str::from_utf8(&pack.files["properties.tsv"]).expect("utf8");
    let obs_line = clean
        .lines()
        .find(|l| l.starts_with("observation\tobs-1\t"))
        .expect("emitted observation line");
    let scalar_line = clean
        .lines()
        .find(|l| l.starts_with("scalar\tclaim-1\t"))
        .expect("emitted scalar line");
    assert!(obs_line.contains("\tspecimen 0\t"), "{obs_line}");
    assert!(scalar_line.contains("\t1000.0\t"), "{scalar_line}");

    // Clean control scans and seals cleanly.
    let control_chemdb = scratch("seal-source-clean").join("data/chemdb");
    place(&pack, &control_chemdb).expect("place clean control");
    let control =
        SealedCorpus::scan(&control_chemdb, Partition::Root).expect("clean control scans");
    control.write_seal_file().expect("clean control seals");
    control
        .check_seal_file()
        .expect("clean control seal checks");

    // 1. Duplicate observation ID (two different specimens under obs-1).
    let dup_obs = clean.replacen(
        obs_line,
        &format!(
            "{obs_line}\n{}",
            obs_line.replace("\tspecimen 0\t", "\tspecimen 1\t")
        ),
        1,
    );
    // 2. Duplicate scalar ID (two claims under claim-1).
    let dup_scalar = clean.replacen(
        scalar_line,
        &format!(
            "{scalar_line}\n{}",
            scalar_line.replace("\t1000.0\t", "\t1001.0\t")
        ),
        1,
    );
    // 3. Syntactically valid material-tsv-v1 specimen substitution with unchanged pack.bin.
    let valid_sub = clean.replace("\tspecimen 0\t", "\tspecimen 1\t");
    let mut sub_files = TsvFiles::default();
    sub_files.files.insert(
        "manifest.tsv".to_owned(),
        pack.files["manifest.tsv"].clone(),
    );
    sub_files
        .files
        .insert("properties.tsv".to_owned(), valid_sub.as_bytes().to_vec());
    material_tsv::read(&sub_files).expect("specimen substitution is valid material-tsv-v1");

    for (label, tampered) in [
        ("duplicate-observation-id", dup_obs),
        ("duplicate-scalar-id", dup_scalar),
        ("valid-specimen-substitution", valid_sub),
    ] {
        assert_ne!(tampered, clean, "{label}: properties.tsv unchanged");
        let chemdb = scratch("seal-source-tampered").join("data/chemdb");
        place(&pack, &chemdb).expect("place");
        let dir = chemdb.join(pack.pack_id.as_str());
        rewrite_part(&dir, "source", tampered.as_bytes());
        assert_eq!(
            std::fs::read(dir.join("pack.bin")).expect("read pack.bin"),
            pack.files["pack.bin"],
            "{label}: pack.bin must remain unchanged"
        );
        let refusal = SealedCorpus::scan(&chemdb, Partition::Root).expect_err(label);
        assert_eq!(refusal.rule, Rule::CorpusLayout, "{label}: {refusal}");
    }
}

#[test]
fn composite_source_role_aliased_to_other_file_refuses_open_and_scan() {
    let pack = support::simple_pack(
        "fchem-seal-source-alias",
        "1000",
        LicenseTier::OpenRedistributable,
    );

    let control_chemdb = scratch("seal-source-alias-clean").join("data/chemdb");
    place(&pack, &control_chemdb).expect("place clean control");
    open_pack(&control_chemdb.join(pack.pack_id.as_str())).expect("clean pack opens");
    SealedCorpus::scan(&control_chemdb, Partition::Root).expect("clean corpus scans");

    let chemdb = scratch("seal-source-alias-bad").join("data/chemdb");
    place(&pack, &chemdb).expect("place");
    let dir = chemdb.join(pack.pack_id.as_str());
    // Write identical valid source bytes under another filename so only the role-filename binding differs.
    let decoy = &pack.files["properties.tsv"];
    std::fs::write(dir.join("decoy.tsv"), decoy).expect("write decoy");

    let text = std::fs::read_to_string(dir.join(COMPOSITE_FILE)).expect("COMPOSITE");
    let mut composite = CompositeManifest::parse(&text).expect("parse COMPOSITE");
    let props_digest = composite.part("source").expect("source part").digest;
    let source = composite
        .parts
        .iter_mut()
        .find(|p| p.name == "source")
        .expect("source part");
    source.file = "decoy.tsv".to_owned();
    source.digest = props_digest;
    composite.parts.push(Part {
        name: "extra".to_owned(),
        file: "properties.tsv".to_owned(),
        schema: "material-tsv-v1".to_owned(),
        mandatory: false,
        digest: props_digest,
    });
    composite.parts.sort_by(|a, b| a.name.cmp(&b.name));
    std::fs::write(dir.join(COMPOSITE_FILE), composite.encode()).expect("write COMPOSITE");

    for err in [
        open_pack(&dir).expect_err("source role alias must refuse open_pack"),
        SealedCorpus::scan(&chemdb, Partition::Root).expect_err("source role alias must refuse"),
    ] {
        assert_eq!(err.rule, Rule::CorpusLayout, "{err}");
        assert!(
            err.reason.contains("invalid material source")
                && err.reason.contains("declared source file missing"),
            "{err}"
        );
    }
}

#[test]
fn composite_extension_role_sharing_compiled_filename_refuses_open_and_scan() {
    let pack = support::simple_pack(
        "fchem-seal-ext-alias",
        "1000",
        LicenseTier::OpenRedistributable,
    );
    let pack_bin_digest = *fs_blake3::hash_bytes(&pack.files["pack.bin"]).as_bytes();

    let control_chemdb = scratch("seal-ext-alias-clean").join("data/chemdb");
    place(&pack, &control_chemdb).expect("place clean control");
    open_pack(&control_chemdb.join(pack.pack_id.as_str())).expect("clean pack opens");
    SealedCorpus::scan(&control_chemdb, Partition::Root).expect("clean corpus scans");

    // 1. Existing provenance_ext role repointed to pack.bin (original file moved out, never deleted).
    let ws_prov = scratch("seal-ext-alias-prov");
    let chemdb_prov = ws_prov.join("data/chemdb");
    place(&pack, &chemdb_prov).expect("place");
    let dir_prov = chemdb_prov.join(pack.pack_id.as_str());
    std::fs::rename(
        dir_prov.join("provenance_ext.bin"),
        ws_prov.join("provenance_ext.bin"),
    )
    .expect("move provenance_ext out");
    let text = std::fs::read_to_string(dir_prov.join(COMPOSITE_FILE)).expect("COMPOSITE");
    let mut composite = CompositeManifest::parse(&text).expect("parse COMPOSITE");
    let prov = composite
        .parts
        .iter_mut()
        .find(|p| p.name == "provenance_ext")
        .expect("provenance_ext part");
    prov.file = "pack.bin".to_owned();
    prov.digest = pack_bin_digest;
    std::fs::write(dir_prov.join(COMPOSITE_FILE), composite.encode()).expect("write COMPOSITE");

    for err in [
        open_pack(&dir_prov).expect_err("provenance_ext on pack.bin must refuse open"),
        SealedCorpus::scan(&chemdb_prov, Partition::Root)
            .expect_err("provenance_ext on pack.bin must refuse scan"),
    ] {
        assert_eq!(err.rule, Rule::CorpusLayout, "{err}");
        assert!(err.reason.contains("multiple roles for pack.bin"), "{err}");
    }

    // 2. Additional uncertainty_ext role sharing pack.bin with compiled.
    let chemdb_unc = scratch("seal-ext-alias-unc").join("data/chemdb");
    place(&pack, &chemdb_unc).expect("place");
    let dir_unc = chemdb_unc.join(pack.pack_id.as_str());
    let text = std::fs::read_to_string(dir_unc.join(COMPOSITE_FILE)).expect("COMPOSITE");
    let mut composite = CompositeManifest::parse(&text).expect("parse COMPOSITE");
    composite.parts.push(Part {
        name: "uncertainty_ext".to_owned(),
        file: "pack.bin".to_owned(),
        schema: "fchem.uncertainty-ext.v1".to_owned(),
        mandatory: true,
        digest: pack_bin_digest,
    });
    composite.parts.sort_by(|a, b| a.name.cmp(&b.name));
    std::fs::write(dir_unc.join(COMPOSITE_FILE), composite.encode()).expect("write COMPOSITE");

    for err in [
        open_pack(&dir_unc).expect_err("uncertainty_ext on pack.bin must refuse open"),
        SealedCorpus::scan(&chemdb_unc, Partition::Root)
            .expect_err("uncertainty_ext on pack.bin must refuse scan"),
    ] {
        assert_eq!(err.rule, Rule::CorpusLayout, "{err}");
        assert!(err.reason.contains("multiple roles for pack.bin"), "{err}");
    }
}
