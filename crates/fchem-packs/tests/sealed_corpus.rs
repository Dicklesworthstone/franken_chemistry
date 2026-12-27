//! BD-056.04 and BD-056.05: the committed `data/chemdb/SEAL` and `data/chemreg/SEAL`, the licence-receipt guard on the
//! seal write, the BD-052.04 seal properties rerun on the sealed corpus, and the seal record.
//!
//! Green proves: both committed seals are what a recompute from the tree gives (byte for byte) and `fchem-pack seal`
//! agrees; the committed `check-corpus-licenses` receipt verifies against this crate's mirror of the xtask corpus
//! digest on the real tree (so the two implementations agree); with a planted licence-check failure (a FAIL receipt,
//! a PASS receipt bound to other inputs, a malformed receipt) `fchem-pack seal --write` writes nothing and both
//! committed seals are unchanged, and with a PASS receipt bound to the inputs it writes both; over 256 seeded cases
//! starting from the sealed corpus, file order leaves both seals unchanged while a one-byte tamper, a re-tier or a
//! changed extension digest moves the corpus seal and a one-byte tamper of any registry file moves the registry seal
//! or refuses its scan, and the old SEAL then disagrees. The seal record's digests equal the tree's; a record with
//! any one digest altered is rejected naming that digest, and rewriting the record from the seal restores it.
//!
//! Green does NOT prove: the seal-recompute TARGET at a future corpus size (the sealed corpus is empty; the time is a
//! record, not a gate), the licence check's not-live slots ((9), (10), the CI record), or who wrote the bytes.

mod support;

use fchem_packs::Rule;
use fchem_packs::emit::{EmittedPack, Extension, emit as emit_pack, place};
use fchem_packs::import::census::CENSUS_FILE;
use fchem_packs::licence::LicenseTier;
use fchem_packs::pack::{COMPOSITE_FILE, CompositeManifest, RightsExt};
use fchem_packs::seal::receipt::{self, RECEIPT_SCHEMA};
use fchem_packs::seal::record::{self, RECEIPT_FILE, RECORD_FILE, RecordMeta};
use fchem_packs::seal::{Partition, SealedCorpus};
use fchem_registry::ChemregSeal;
use std::path::Path;
use std::time::{Duration, Instant};
use support::{
    CASES, Line, Rng, b3, b3_of, case_seed, emit, fchem_pack, json_str, master_seed, material,
    measured, random_scalars, request, scratch, workspace,
};

const RUNS: usize = 10;

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("mkdir");
    let mut entries: Vec<_> = std::fs::read_dir(from)
        .expect("list")
        .map(|e| e.expect("entry"))
        .collect();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for e in entries {
        let target = to.join(e.file_name());
        if e.file_type().expect("type").is_dir() {
            copy_tree(&e.path(), &target);
        } else {
            std::fs::copy(e.path(), &target).expect("copy");
        }
    }
}

/// A scratch workspace holding copies of the sealed corpus, the registry, the lock and the BD-056 delivery files.
fn sealed_copy(name: &str) -> std::path::PathBuf {
    let ws = scratch(name);
    let real = workspace();
    copy_tree(&real.join("data/chemdb"), &ws.join("data/chemdb"));
    copy_tree(&real.join("data/chemreg"), &ws.join("data/chemreg"));
    std::fs::copy(real.join("upstream.lock"), ws.join("upstream.lock")).expect("lock");
    copy_tree(
        &real.join("docs/delivery/BD-056"),
        &ws.join("docs/delivery/BD-056"),
    );
    ws
}

#[test]
fn receipt_lists_only_optional_slots_in_report_order() {
    let green = receipt_text("PASS", &[0x51; 32], 0);
    let with = |slots: &str| green.replace("9,10,ci-record", slots);
    for slots in [
        "-",
        "9",
        "10",
        "ci-record",
        "9,10",
        "9,ci-record",
        "10,ci-record",
        "9,10,ci-record",
    ] {
        let parsed = receipt::Receipt::parse(&with(slots)).expect("v1 optional slots");
        if slots == "-" {
            assert!(parsed.not_live.is_empty());
        } else {
            assert_eq!(parsed.not_live.join(","), slots);
        }
    }
    for slots in [
        "8",
        "unknown",
        "9,9",
        "10,9",
        "9,",
        "9,,10",
        " 9",
        "10 ",
        "-,ci-record",
    ] {
        assert_eq!(
            receipt::Receipt::parse(&with(slots)).unwrap_err().rule,
            Rule::LicenceReceipt,
            "{slots:?}"
        );
    }
}

fn receipt_text(verdict: &str, corpus: &[u8; 32], findings: u64) -> String {
    format!(
        "{RECEIPT_SCHEMA}\nverdict\t{verdict}\ncorpus\t{}\nfindings\t{findings}\nnot_live\t9,10,ci-record\n",
        b3_of(corpus)
    )
}

fn root_arg(ws: &Path) -> &str {
    ws.to_str().expect("utf-8 path")
}

fn seals(ws: &Path) -> (Vec<u8>, Vec<u8>) {
    (
        std::fs::read(ws.join("data/chemdb/SEAL")).expect("chemdb SEAL"),
        std::fs::read(ws.join("data/chemreg/SEAL")).expect("chemreg SEAL"),
    )
}

#[test]
fn committed_seals_recompute_from_the_tree() {
    let started = Instant::now();
    let ws = workspace();
    let (chemdb_seal, chemreg_seal) = seals(&ws);
    let mut chemdb_times = Vec::new();
    let mut chemreg_times = Vec::new();
    let mut digests = None;
    for _ in 0..=RUNS {
        let t = Instant::now();
        let corpus =
            SealedCorpus::scan(&ws.join("data/chemdb"), Partition::Root).expect("scan data/chemdb");
        chemdb_times.push(t.elapsed());
        let t = Instant::now();
        let registry = ChemregSeal::scan(&ws.join("data/chemreg")).expect("scan data/chemreg");
        chemreg_times.push(t.elapsed());
        assert_eq!(
            corpus.seal_text().as_bytes(),
            chemdb_seal.as_slice(),
            "stage seal/chemdb/recompute: expected the committed data/chemdb/SEAL, observed another recompute"
        );
        assert_eq!(
            registry.seal_text().as_bytes(),
            chemreg_seal.as_slice(),
            "stage seal/chemreg/recompute: expected the committed data/chemreg/SEAL, observed another recompute"
        );
        let now = (corpus.digest, registry.digest);
        assert_eq!(
            *digests.get_or_insert(now),
            now,
            "the seals are stable across recomputes"
        );
    }
    // The first run is the warm-up.
    chemdb_times.remove(0);
    chemreg_times.remove(0);
    let (code, out, err) = fchem_pack(&["seal", "--root", root_arg(&ws)]);
    assert_eq!(code, Some(0), "fchem-pack seal: {out}{err}");
    assert!(out.contains("data/chemdb: 4 packs, SEAL agrees\n"), "{out}");
    // BD-557.04: the models and inferred partitions exist, empty, each with its own SEAL.
    for empty in ["data/chemdb/models", "data/inferred"] {
        assert!(
            out.contains(&format!("{empty}: 0 packs, SEAL agrees\n")),
            "{out}"
        );
    }
    // The share-alike partition is absent: no SEAL is checked, and none is claimed to agree.
    assert!(
        out.contains("data/chemdb/sharealike: absent, no SEAL to check\n"),
        "{out}"
    );
    assert!(
        out.contains("data/chemreg: 5 records, 63 files, SEAL agrees"),
        "{out}"
    );
    let (chemdb_digest, chemreg_digest) = digests.expect("ran");
    let mut lines = Vec::new();
    for (corpus, times, seal, digest) in [
        ("chemdb", &mut chemdb_times, &chemdb_seal, chemdb_digest),
        ("chemreg", &mut chemreg_times, &chemreg_seal, chemreg_digest),
    ] {
        times.sort();
        let max = times[times.len() - 1];
        lines.push(
            Line::check("BD-056.04", format!("seal/{corpus}/recompute"), started)
                .input("seal", b3(seal))
                .extra("seal_digest", json_str(&b3_of(&digest)))
                .extra("runs", RUNS.to_string())
                .extra("median_us", times[RUNS / 2].as_micros().to_string())
                .extra("max_us", max.as_micros().to_string())
                .extra("target_s", "1".to_owned())
                .extra("within_target", (max <= Duration::from_secs(1)).to_string())
                .render(),
        );
    }
    emit("bd056_04_recompute.jsonl", &lines);
}

#[test]
fn planted_licence_check_failure_writes_no_seal() {
    let started = Instant::now();
    let mut lines = Vec::new();
    // The committed receipt (a real xtask run) verifies against this crate's corpus digest on the real tree.
    let real = workspace();
    let committed = std::fs::read_to_string(real.join(RECEIPT_FILE)).expect("committed receipt");
    let parsed =
        receipt::verify(&committed, &real).expect("the committed receipt binds the sealed inputs");
    assert!(
        parsed.not_live.is_empty(),
        "all 13/13 check-corpus-licenses slots (including checks 9, 10, and ci-record) are now live; got {:?}",
        parsed.not_live
    );
    lines.push(
        Line::check("BD-056.04", "seal/licence-receipt/committed", started)
            .input("receipt", b3(committed.as_bytes()))
            .input("corpus", b3_of(&parsed.corpus))
            .extra("not_live", json_str(&parsed.not_live.join(",")))
            .render(),
    );
    // A sealed workspace copy; then the corpus changes (a new pack) and a seal write is attempted.
    let ws = sealed_copy("bd056-receipt");
    let before = seals(&ws);
    let id = "fchem-bd056-appended";
    let m = material(
        id,
        "appended source",
        "CC-BY-4.0",
        &[support::Scalar::new("density", "1200", "kg/m3")],
    );
    place(
        &emit_pack(&request(
            id,
            m,
            measured(5),
            LicenseTier::OpenRedistributable,
        ))
        .expect("emit"),
        &ws.join("data/chemdb"),
    )
    .expect("place");
    let stale_corpus = receipt::corpus_digest(&real).expect("old digest");
    let now = receipt::corpus_digest(&ws).expect("new digest");
    assert_ne!(
        stale_corpus, now,
        "the appended pack is a licence-check input"
    );
    let planted = [
        ("fail-verdict", receipt_text("FAIL", &now, 1)),
        ("pass-with-findings", receipt_text("PASS", &now, 9)),
        (
            "conflicting-verdicts",
            receipt_text("PASS", &now, 0).replace("verdict\tPASS", "verdict\tFAIL\nverdict\tPASS"),
        ),
        (
            "missing-findings",
            receipt_text("PASS", &now, 0).replace("findings\t0\n", ""),
        ),
        (
            "missing-slots",
            receipt_text("PASS", &now, 0).replace("not_live\t9,10,ci-record", "not_live\t"),
        ),
        (
            "mandatory-slot",
            receipt_text("PASS", &now, 0).replace("9,10,ci-record", "8"),
        ),
        (
            "duplicate-slot",
            receipt_text("PASS", &now, 0).replace("9,10,ci-record", "9,9"),
        ),
        ("stale-corpus", receipt_text("PASS", &stale_corpus, 0)),
        (
            "malformed",
            "fchem.corpus-licences-receipt.v1\nverdict PASS\n".to_owned(),
        ),
        (
            "wrong-schema",
            receipt_text("PASS", &now, 0).replace("receipt.v1", "receipt.v0"),
        ),
    ];
    for (stage, text) in &planted {
        let path = ws.join(format!("planted-{stage}.receipt"));
        std::fs::write(&path, text).expect("write receipt");
        let (code, out, err) = fchem_pack(&[
            "seal",
            "--write",
            "--root",
            root_arg(&ws),
            "--receipt",
            root_arg(&path),
        ]);
        assert_eq!(
            code,
            Some(1),
            "stage seal/licence-receipt/{stage}: expected exit 1 and no seal written, observed {code:?}: {out}{err}"
        );
        assert!(err.contains("§33.6 licence receipt"), "{err}");
        assert_eq!(
            seals(&ws),
            before,
            "stage seal/licence-receipt/{stage}: a committed seal changed"
        );
        let refusal = receipt::verify(text, &ws).expect_err("the library refuses it too");
        assert_eq!(refusal.rule, Rule::LicenceReceipt);
        lines.push(
            Line::check(
                "BD-056.04",
                format!("seal/licence-receipt/{stage}"),
                started,
            )
            .input("receipt", b3(text.as_bytes()))
            .input("chemdb_seal", b3(&before.0))
            .input("chemreg_seal", b3(&before.1))
            .refused(&refusal)
            .extra("exit", "1".to_owned())
            .render(),
        );
    }
    let (code, _, err) = fchem_pack(&["seal", "--root", root_arg(&ws), "--receipt", "x"]);
    assert_eq!(code, Some(1), "--receipt without --write: {err}");
    // Honest: a PASS receipt bound to the new inputs writes both seals, which then agree.
    let path = ws.join("honest.receipt");
    std::fs::write(&path, receipt_text("PASS", &now, 0)).expect("write receipt");
    let (code, out, err) = fchem_pack(&[
        "seal",
        "--write",
        "--root",
        root_arg(&ws),
        "--receipt",
        root_arg(&path),
    ]);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(out.contains("data/chemdb: 5 packs, wrote"), "{out}");
    let after = seals(&ws);
    assert_ne!(after.0, before.0, "the appended pack moves the chemdb seal");
    assert_eq!(after.1, before.1, "the registry did not change");
    let (code, out, err) = fchem_pack(&["seal", "--root", root_arg(&ws)]);
    assert_eq!(code, Some(0), "{out}{err}");
    lines.push(
        Line::check("BD-056.04", "seal/licence-receipt/honest", started)
            .input("receipt", b3(receipt_text("PASS", &now, 0).as_bytes()))
            .input("chemdb_seal", b3(&after.0))
            .render(),
    );
    emit("bd056_04_receipt.jsonl", &lines);
}

/// 2–4 seeded packs, each with an uncertainty extension (the BD-052.04 generator).
fn appended(rng: &mut Rng, tag: u64) -> Vec<EmittedPack> {
    let n = 2 + rng.index(3);
    (0..n)
        .map(|i| {
            let id = format!("fchem-bd056-c{tag}-p{i}");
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
            emit_pack(&req).expect("pack emits")
        })
        .collect()
}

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

/// Copy the registry with its files written in a seeded order.
fn copy_registry_shuffled(rng: &mut Rng, to: &Path) {
    let from = workspace().join("data/chemreg");
    let mut files: Vec<(std::path::PathBuf, Vec<u8>)> = Vec::new();
    fn walk(base: &Path, dir: &Path, out: &mut Vec<(std::path::PathBuf, Vec<u8>)>) {
        for e in std::fs::read_dir(dir).expect("list") {
            let e = e.expect("entry");
            if e.file_type().expect("type").is_dir() {
                walk(base, &e.path(), out);
            } else {
                let rel = e.path().strip_prefix(base).expect("rel").to_path_buf();
                out.push((rel, std::fs::read(e.path()).expect("read")));
            }
        }
    }
    walk(&from, &from, &mut files);
    rng.shuffle(&mut files);
    for (rel, bytes) in files {
        let path = to.join(rel);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        std::fs::write(path, bytes).expect("write");
    }
}

#[test]
fn sealed_corpus_seal_properties_hold() {
    let started = Instant::now();
    let master = master_seed(0x5eed_0056_0004);
    let committed_chemreg = ChemregSeal::scan(&workspace().join("data/chemreg"))
        .expect("registry")
        .digest;
    let mut arms = [0u64; 4];
    for case in 0..CASES {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let packs = appended(&mut rng, case);
        let mut order: Vec<&EmittedPack> = packs.iter().collect();
        // File order: two workspaces from the sealed corpus, packs and registry files written in different orders.
        let (a, b) = (sealed_copy("bd056-prop-a"), scratch("bd056-prop-b"));
        copy_tree(&workspace().join("data/chemdb"), &b.join("data/chemdb"));
        copy_registry_shuffled(&mut rng, &b.join("data/chemreg"));
        write_shuffled(&mut rng, &a.join("data/chemdb"), &order);
        rng.shuffle(&mut order);
        write_shuffled(&mut rng, &b.join("data/chemdb"), &order);
        let sa = SealedCorpus::scan(&a.join("data/chemdb"), Partition::Root)
            .unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        let sb = SealedCorpus::scan(&b.join("data/chemdb"), Partition::Root)
            .unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        assert_eq!(
            sa.seal_text(),
            sb.seal_text(),
            "seed {seed}: file order moved the corpus seal"
        );
        let ra = ChemregSeal::scan(&a.join("data/chemreg"))
            .unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        let rb = ChemregSeal::scan(&b.join("data/chemreg"))
            .unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        assert_eq!(ra.digest, committed_chemreg, "seed {seed}");
        assert_eq!(
            rb.seal_text(),
            ra.seal_text(),
            "seed {seed}: file order moved the registry seal"
        );
        sa.write_seal_file().expect("seal the appended corpus");
        ra.write_seal_file().expect("seal the registry");
        // One mutation, left with the old SEAL: the seal moves (or the scan refuses) and the old SEAL disagrees.
        let chemdb = a.join("data/chemdb");
        let victim = &packs[rng.index(packs.len())];
        let dir = chemdb.join(victim.pack_id.as_str());
        let kind = rng.index(4);
        arms[kind] += 1;
        match kind {
            0 => {
                let names: Vec<&String> = victim
                    .files
                    .keys()
                    .filter(|n| *n != COMPOSITE_FILE && *n != "pack.bin")
                    .collect();
                let name = names[rng.index(names.len())];
                let mut bytes = victim.files[name].clone();
                let at = rng.index(bytes.len());
                bytes[at] ^= 1 << rng.below(8);
                std::fs::write(dir.join(name), &bytes).expect("tamper");
                assert!(
                    SealedCorpus::scan(&chemdb, Partition::Root).is_err(),
                    "seed {seed}: a raw tamper scanned"
                );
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
                    assert_ne!(after.digest, sa.digest, "seed {seed}: tamper of {name}");
                    assert!(
                        after.check_seal_file().is_err(),
                        "seed {seed}: the old SEAL agreed after a tamper"
                    );
                }
            }
            1 => {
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
                assert_ne!(after.digest, sa.digest, "seed {seed}: re-tier");
                assert!(
                    after.check_seal_file().is_err(),
                    "seed {seed}: the old SEAL agreed after a re-tier"
                );
            }
            2 => {
                let ext = &victim.files["uncertainty_ext.bin"];
                let changed = String::from_utf8(ext.clone())
                    .expect("utf8")
                    .replace("\tc0\tc0\t", "\tc0\tc0\t9");
                rewrite_part(&dir, "uncertainty_ext", changed.as_bytes());
                let after =
                    SealedCorpus::scan(&chemdb, Partition::Root).expect("extension change scans");
                assert_ne!(after.digest, sa.digest, "seed {seed}: extension digest");
                assert!(
                    after.check_seal_file().is_err(),
                    "seed {seed}: the old SEAL agreed after an extension change"
                );
            }
            _ => {
                let registry = a.join("data/chemreg");
                let file = &ra.files[rng.index(ra.files.len())];
                let path = registry.join(&file.path);
                let mut bytes = std::fs::read(&path).expect("registry file");
                let at = rng.index(bytes.len());
                bytes[at] ^= 1 << rng.below(8);
                std::fs::write(&path, &bytes).expect("tamper registry");
                if let Ok(after) = ChemregSeal::scan(&registry) {
                    assert_ne!(
                        after.digest, ra.digest,
                        "seed {seed}: tamper of {}",
                        file.path
                    );
                    assert!(
                        after.check_seal_file().is_err(),
                        "seed {seed}: the old registry SEAL agreed"
                    );
                }
            }
        }
    }
    assert!(arms.iter().all(|&n| n > 0), "every arm ran: {arms:?}");
    let line = Line::check("BD-056.04", "seal/sealed-corpus/property", started)
        .seed(master)
        .input(
            "chemdb_seal",
            b3(&std::fs::read(workspace().join("data/chemdb/SEAL")).expect("SEAL")),
        )
        .input(
            "chemreg_seal",
            b3(&std::fs::read(workspace().join("data/chemreg/SEAL")).expect("SEAL")),
        )
        .extra("cases", CASES.to_string())
        .extra(
            "arms",
            format!("[{},{},{},{}]", arms[0], arms[1], arms[2], arms[3]),
        )
        .render();
    emit("bd056_04_property.jsonl", &[line]);
}

#[test]
fn seal_record_digests_match_the_tree_and_a_planted_digest_is_rejected() {
    let started = Instant::now();
    let ws = workspace();
    let text = std::fs::read_to_string(ws.join(RECORD_FILE)).expect("seal record");
    let n = record::check(&text, &ws, CENSUS_FILE)
        .unwrap_or_else(|e| panic!("stage seal-record/check: {e}"));
    let digests = record::digests(&ws, CENSUS_FILE).expect("digests");
    assert_eq!(n, digests.len());
    let mut lines = vec![
        Line::check("BD-056.05", "seal-record/check", started)
            .input("record", b3(text.as_bytes()))
            .extra("digests", n.to_string())
            .render(),
    ];
    // Rewritten from the seal with the record's own date and rev, the record is byte-identical.
    let field = |name: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(&format!("{name} = \"")))
            .and_then(|v| v.strip_suffix('"'))
            .expect("field")
            .to_owned()
    };
    let meta = RecordMeta {
        date: field("date"),
        git_rev: field("computed_at_git_rev"),
    };
    assert_eq!(
        record::build(&ws, CENSUS_FILE, &meta).expect("build"),
        text,
        "the record is the seal's"
    );
    // Planted: each digest altered in turn is rejected, naming it.
    for (name, value) in &digests {
        let mut altered = value.clone();
        let last = altered.pop().expect("hex");
        altered.push(if last == '0' { '1' } else { '0' });
        let key = name.rsplit('.').next().expect("key");
        let (section, _) = name.split_once('.').expect("section.key");
        let mut in_section = false;
        let planted: String = text
            .lines()
            .map(|l| {
                if l.starts_with('[') {
                    in_section = l == format!("[{section}]");
                }
                if in_section && l == format!("{key} = \"{value}\"") {
                    format!("{key} = \"{altered}\"\n")
                } else {
                    format!("{l}\n")
                }
            })
            .collect();
        assert_ne!(planted, text, "{name} is in the record");
        let refusal = record::check(&planted, &ws, CENSUS_FILE).expect_err("an altered digest");
        assert_eq!(
            refusal.rule,
            Rule::SealRecord,
            "stage seal-record/planted/{name}: {refusal}"
        );
        assert!(
            refusal.reason.contains(name) && refusal.reason.contains(&altered),
            "stage seal-record/planted/{name}: the rejection names the digest: {refusal}"
        );
        lines.push(
            Line::check("BD-056.05", format!("seal-record/planted/{name}"), started)
                .input("planted", b3(planted.as_bytes()))
                .refused(&refusal)
                .render(),
        );
    }
    // The binary: the committed record agrees; a planted record in a copy is rejected, then rewritten from the seal.
    let (code, out, err) = fchem_pack(&["seal-record", "--root", root_arg(&ws)]);
    assert_eq!(code, Some(0), "fchem-pack seal-record: {out}{err}");
    let copy = sealed_copy("bd056-record");
    let planted = text.replace(&digests["chemreg.seal"], &digests["chemdb.seal"]);
    std::fs::write(copy.join(RECORD_FILE), &planted).expect("plant record");
    let (code, out, err) = fchem_pack(&["seal-record", "--root", root_arg(&copy)]);
    assert_eq!(
        code,
        Some(1),
        "stage seal-record/cli-planted: expected exit 1, observed {code:?}: {out}{err}"
    );
    assert!(err.contains("chemreg.seal"), "{err}");
    let (code, out, err) = fchem_pack(&[
        "seal-record",
        "--root",
        root_arg(&copy),
        "--write",
        "--date",
        &meta.date,
    ]);
    assert_eq!(code, Some(0), "{out}{err}");
    let (code, out, err) = fchem_pack(&["seal-record", "--root", root_arg(&copy)]);
    assert_eq!(code, Some(0), "the rewritten record agrees: {out}{err}");
    lines.push(
        Line::check("BD-056.05", "seal-record/rewritten-from-the-seal", started)
            .input(
                "record",
                b3(&std::fs::read(copy.join(RECORD_FILE)).expect("rewritten")),
            )
            .render(),
    );
    emit("bd056_05_record.jsonl", &lines);
}
