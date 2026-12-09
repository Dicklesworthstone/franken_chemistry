//! BD-056.01 and BD-056.02: `upstream.lock`, the import without a fork, INV-DATA-05, and NL-03 at the seal.
//!
//! Green proves: the committed `upstream.lock` is the lock the pinned checkout gives (byte for byte), every consumed
//! pack's compiled content hash and source digests equal the import's, and a rerun at the same rev gives identical
//! hashes; every `data/chemreg` re-key record names a locked `UpstreamPackRef`. Planted, each refuses: a content hash
//! or source digest that differs from the import (256 seeded single-byte flips), a lock at another rev, a lock the
//! pinned compile would run without a pinned binary, a non-canonical lock, an upstream pack copied into
//! `data/chemdb` (by name, by source bytes, by compiled bytes, in any partition), an import that writes into the
//! FrankenSim tree, and an emitter target inside FrankenSim's tree. Honest: the import leaves FrankenSim's
//! `data/matdb/` tree digest unchanged, the committed census binds that digest, local staging passes, and the NL-03
//! lint over the sealed corpus has no finding.
//!
//! Green does NOT prove: parity with FrankenSim's xtask compiler (BD-181 / ADR-127 pinned the binary and six §32.5
//! siblings in `upstream.lock`, while every seed-v1 Tg pack remains `parity-unverified` and G-DATA-05 stays red until
//! M1 BD-127), or `check-substrate`'s path guard (tested in `xtask/tests/g_sub_04.rs`).

mod support;

use fchem_packs::Rule;
use fchem_packs::import::lock::{
    self, LOCK_FILE, LockChange, Lockfile, XtaskPin, matdb_tree, tree_digest,
};
use fchem_packs::import::{self, Parity, SEED_TG_PACKS};
use fchem_packs::licence::LicenseTier;
use fchem_packs::lint;
use fchem_registry::record::rekey::load_dir;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Instant;
use support::{
    CASES, Line, Rng, b3, b3_of, case_seed, emit, fchem_pack, json_str, master_seed, plant_dir,
    scratch, simple_pack, workspace,
};

fn frankensim() -> PathBuf {
    let home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cargo")));
    let explicit = std::env::var_os("FCHEM_FRANKENSIM_ROOT").map(PathBuf::from);
    // Fails, never skips: the pinned checkout is a build input of this crate.
    import::locate_frankensim(&workspace(), explicit, home)
        .expect("pinned FrankenSim checkout with data/matdb/seed-v1")
}

fn committed() -> (String, Lockfile) {
    let text = std::fs::read_to_string(workspace().join(LOCK_FILE)).expect("upstream.lock");
    let lock = Lockfile::parse(&text).unwrap_or_else(|e| panic!("upstream.lock parses: {e}"));
    (text, lock)
}

fn ws_arg(path: &Path) -> &str {
    path.to_str().expect("utf-8 path")
}

/// Expected refused with `rule`; the message names the stage, the expected and the observed outcome (§56.0 rule 3).
fn expect_rule<T: std::fmt::Debug>(
    stage: &str,
    rule: Rule,
    got: fchem_packs::Result<T>,
) -> fchem_packs::Refusal {
    match got {
        Err(r) if r.rule == rule => r,
        other => panic!(
            "stage {stage}: expected a {} refusal, observed {other:?}",
            rule.name()
        ),
    }
}

#[test]
fn upstream_lock_matches_the_import_and_a_rerun_gives_identical_hashes() {
    let started = Instant::now();
    let fs = frankensim();
    let (text, locked) = committed();
    assert_eq!(locked.frankensim_rev, import::FRANKENSIM_REV);
    assert!(
        matches!(locked.xtask, XtaskPin::Pinned(_)),
        "BD-181 pins the built FrankenSim xtask binary BLAKE3 in upstream.lock"
    );
    assert_eq!(
        locked.clones.len(),
        6,
        "BD-181 records all six §32.5 sibling clones with reasons and §41.5 hashes"
    );
    let _v1 = locked
        .pinned()
        .expect("a pinned lock yields a valid v1 UpstreamLock");
    let mut ids: Vec<&str> = SEED_TG_PACKS.iter().map(|p| p.0).collect();
    ids.sort_unstable();
    let listed: Vec<&str> = locked.packs.iter().map(|p| p.pack_id.as_str()).collect();
    assert_eq!(listed, ids, "upstream.lock lists every consumed pack");
    let fresh = lock::default_lock(&fs, locked.notes.clone())
        .expect("the lock regenerates")
        .with_pin(locked.xtask, locked.clones.clone())
        .expect("pinned lock canonical");
    assert_eq!(
        fresh.encode(),
        text,
        "stage upstream-lock: expected the committed lock, observed a different regeneration"
    );
    let first = lock::import_default(&locked, &fs).expect("the import matches the lock");
    let second = lock::import_default(&locked, &fs).expect("the rerun matches the lock");
    assert_eq!(
        first, second,
        "a rerun at the same rev gives identical hashes"
    );
    let records = load_dir(&workspace().join("data/chemreg/rekey")).expect("rekey records");
    lock::check_record_refs(&locked, &records)
        .expect("every record names a locked UpstreamPackRef");
    let named: BTreeSet<_> = records
        .iter()
        .map(|r| fchem_packs::import::rekey::UpstreamPackRef::from_record(r.pack()))
        .collect();
    let refs: BTreeSet<_> = locked.refs().into_iter().collect();
    assert_eq!(named, refs, "the records name exactly the locked packs");
    let (code, out, err) = fchem_pack(&["upstream-lock", "--root", ws_arg(&workspace())]);
    assert_eq!(code, Some(0), "fchem-pack upstream-lock: {out}{err}");
    let mut lines = Vec::new();
    for r in &first {
        assert_eq!(r.imported, r.locked, "{}", r.pack_id);
        assert_eq!(r.parity, Parity::Unverified, "{}", r.pack_id);
        assert!(
            out.contains(&format!(
                "pack\t{}\tlocked {}\timported {}\tparity-unverified\n",
                r.pack_id,
                b3_of(&r.locked),
                b3_of(&r.imported)
            )),
            "{out}"
        );
        let mut line = Line::check("BD-056.01", "import-upstream", started)
            .input("pack_id", b3(r.pack_id.as_bytes()))
            .input("locked", b3_of(&r.locked))
            .input("imported", b3_of(&r.imported))
            .extra("pack_id", json_str(&r.pack_id))
            .extra("parity", json_str(r.parity.as_str()));
        for s in &r.sources {
            line = line.input(&s.file, b3_of(&s.blake3));
        }
        lines.push(line.render());
    }
    lines.push(
        Line::check("BD-056.01", "import-upstream/lock", started)
            .input("upstream_lock", b3(text.as_bytes()))
            .extra("packs", first.len().to_string())
            .extra("g_data_05", json_str("red"))
            .render(),
    );
    emit("bd056_01_import.jsonl", &lines);
}

#[test]
fn planted_lock_mismatches_refuse() {
    let started = Instant::now();
    let fs = frankensim();
    let (text, locked) = committed();
    let mut lines = Vec::new();
    // 256 seeded single-byte flips of a content hash or a source digest: each import refuses, naming the pack.
    let master = master_seed(0x5eed_0056_0001);
    let mut arms = [0u64; 2];
    for case in 0..CASES {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let mut planted = locked.clone();
        let p = rng.index(planted.packs.len());
        let at = rng.index(32);
        let bit = 1u8 << rng.below(8);
        let arm = rng.index(2);
        arms[arm] += 1;
        if arm == 0 {
            planted.packs[p].content_hash[at] ^= bit;
        } else {
            let s = rng.index(planted.packs[p].sources.len());
            planted.packs[p].sources[s].blake3[at] ^= bit;
        }
        let reparsed =
            Lockfile::parse(&planted.encode()).expect("a flipped digest is still canonical");
        let refusal = expect_rule(
            &format!("import-upstream/planted-mismatch seed {seed}"),
            Rule::UpstreamHash,
            lock::import_default(&reparsed, &fs),
        );
        assert!(
            refusal.reason.contains(&planted.packs[p].pack_id),
            "seed {seed}: the refusal names the pack: {refusal}"
        );
        assert!(
            lock::diff(&locked, &reparsed).iter().any(|c| matches!(
                c,
                LockChange::Rehashed { .. } | LockChange::Resourced { .. }
            )),
            "seed {seed}: the rev-bump diff sees the change"
        );
    }
    assert!(arms.iter().all(|&n| n > 0), "both arms ran: {arms:?}");
    lines.push(
        Line::check(
            "BD-056.01",
            "import-upstream/planted-mismatch-property",
            started,
        )
        .seed(master)
        .input("upstream_lock", b3(text.as_bytes()))
        .extra("cases", CASES.to_string())
        .extra("arms", format!("[{},{}]", arms[0], arms[1]))
        .extra("expected", json_str("refused"))
        .extra("uncatalogued_rule", json_str(Rule::UpstreamHash.name()))
        .render(),
    );
    // Another rev: refused before any pack is read; the diff reports the bump.
    let mut bumped = locked.clone();
    bumped.frankensim_rev = "0123456789abcdef0123456789abcdef01234567".to_owned();
    let refusal = expect_rule(
        "import-upstream/other-rev",
        Rule::UpstreamHash,
        lock::import_default(&bumped, &fs),
    );
    assert!(lock::diff(&locked, &bumped).contains(&LockChange::Rev {
        old: locked.frankensim_rev.clone(),
        new: bumped.frankensim_rev.clone()
    }));
    lines.push(
        Line::check("BD-056.01", "import-upstream/other-rev", started)
            .input("upstream_lock", b3(bumped.encode().as_bytes()))
            .refused(&refusal)
            .render(),
    );
    // The pinned compile never runs on a lock without a pinned binary.
    let unbuilt = locked
        .clone()
        .with_pin(XtaskPin::Unbuilt, Vec::new())
        .expect("unbuilt lock canonical");
    let unbuilt_text = unbuilt.encode();
    let refusal = expect_rule(
        "import-upstream/unpinned",
        Rule::UpstreamBinary,
        unbuilt.pinned(),
    );
    lines.push(
        Line::check("BD-056.01", "import-upstream/unpinned-binary", started)
            .input("upstream_lock", b3(unbuilt_text.as_bytes()))
            .refused(&refusal)
            .render(),
    );
    // The default direct-read importer never accepts a parity-pinned pack even when xtask_binary is pinned.
    let mut pinned_pack_lock = locked.clone();
    pinned_pack_lock.packs[0].parity = Parity::Pinned;
    let refusal = expect_rule(
        "import-upstream/parity-pinned-on-default-importer",
        Rule::UpstreamBinary,
        lock::import_default(&pinned_pack_lock, &fs),
    );
    lines.push(
        Line::check("BD-056.01", "import-upstream/parity-pinned-default", started)
            .input("upstream_lock", b3(pinned_pack_lock.encode().as_bytes()))
            .refused(&refusal)
            .render(),
    );
    // `fchem-pack upstream-lock --print` preserves the pinned binary and all 6 clone lines byte-for-byte.
    let (code, printed, err) = fchem_pack(&["upstream-lock", "--print", "--root", ws_arg(&workspace())]);
    assert_eq!(code, Some(0), "upstream-lock --print: {printed}{err}");
    assert_eq!(
        printed, text,
        "upstream-lock --print must preserve pinned xtask_binary, clone rows, and notes byte-for-byte"
    );
    // Non-canonical or dishonest lock text.
    let pinned_parity = unbuilt_text.replacen("\tparity-unverified\n", "\tparity-pinned\n", 1);
    let fchem_pack_line = text.replacen(
        "pack\tglass-borosilicate",
        "pack\tfchem-glass-borosilicate",
        1,
    );
    let reordered = {
        let mut l = locked.clone();
        l.packs.swap(0, 1);
        l.encode()
    };
    let clones_reordered = {
        let mut l = locked.clone();
        l.clones.swap(0, 1);
        l.encode()
    };
    let clone_missing_reason = {
        let mut l = locked.clone();
        l.clones[0].reason.clear();
        l.encode()
    };
    let clone_bad_rev = {
        let mut l = locked.clone();
        l.clones[0].rev = "not-a-40-hex-rev".to_owned();
        l.encode()
    };
    let clone_after_pack = {
        let clone_line = text
            .lines()
            .find(|l| l.starts_with("clone\t"))
            .expect("clone line");
        format!("{text}{clone_line}\n")
    };
    for (stage, planted) in [
        ("trailing-blank-line", format!("{text}\n")),
        ("parity-pinned-without-binary", pinned_parity),
        ("fchem-pack-consumed-upstream", fchem_pack_line),
        ("packs-out-of-order", reordered),
        ("clones-out-of-order", clones_reordered),
        ("clone-missing-reason", clone_missing_reason),
        ("clone-bad-rev", clone_bad_rev),
        ("clone-after-pack", clone_after_pack),
        (
            "no-source-digests",
            text.lines()
                .filter(|l| !l.starts_with("source\t"))
                .map(|l| format!("{l}\n"))
                .collect(),
        ),
    ] {
        let refusal = expect_rule(
            &format!("upstream-lock/{stage}"),
            Rule::UpstreamHash,
            Lockfile::parse(&planted),
        );
        lines.push(
            Line::check("BD-056.01", format!("upstream-lock/{stage}"), started)
                .input("planted", b3(planted.as_bytes()))
                .refused(&refusal)
                .render(),
        );
    }
    // The binary refuses a planted lock in a workspace and exits 1.
    let ws = scratch("bd056-planted-lock");
    let mut flipped = locked.clone();
    flipped.packs[0].content_hash[0] ^= 1;
    std::fs::write(ws.join(LOCK_FILE), flipped.encode()).expect("write planted lock");
    let (code, out, err) = fchem_pack(&["upstream-lock", "--root", ws_arg(&ws)]);
    assert_eq!(
        code,
        Some(1),
        "stage upstream-lock/cli-planted: expected exit 1, observed {code:?}: {out}{err}"
    );
    assert!(err.contains(&flipped.packs[0].pack_id), "{err}");
    lines.push(
        Line::check("BD-056.01", "import-upstream/cli-planted", started)
            .input("planted", b3(flipped.encode().as_bytes()))
            .extra("exit", "1".to_owned())
            .extra("uncatalogued_rule", json_str(Rule::UpstreamHash.name()))
            .render(),
    );
    emit("bd056_01_planted.jsonl", &lines);
}

#[test]
fn inv_data_05_an_upstream_pack_copied_into_chemdb_refuses() {
    let started = Instant::now();
    let fs = frankensim();
    let (_, locked) = committed();
    let imported = lock::import_default(&locked, &fs).expect("import");
    let mut lines = Vec::new();
    // Honest: the sealed workspace corpus holds no copy; an honest fchem pack beside the SEAL is no copy either.
    let files = lock::check_no_upstream_copy(&workspace().join("data/chemdb"), &locked, &imported)
        .expect("data/chemdb holds no upstream pack");
    lines.push(
        Line::check("BD-056.01", "inv-data-05/workspace", started)
            .input("upstream_lock", b3(locked.encode().as_bytes()))
            .extra("files", files.to_string())
            .render(),
    );
    let honest = scratch("bd056-inv-data-05-honest").join("data/chemdb");
    let pack = simple_pack(
        "fchem-bd056-honest",
        "1000",
        LicenseTier::OpenRedistributable,
    );
    plant_dir(&honest.join("fchem-bd056-honest"), &pack.files);
    lock::check_no_upstream_copy(&honest, &locked, &imported)
        .expect("an honest fchem pack is no copy");
    // Planted: by directory name, by source bytes under another name, by compiled bytes in another partition.
    let id = &locked.packs[0].pack_id;
    let seed = fs.join(import::SEED_DIR).join(id);
    let manifest = std::fs::read(seed.join("manifest.tsv")).expect("seed manifest");
    let source = std::fs::read(seed.join("properties.tsv")).expect("seed source");
    let compiled = import::read_seed_pack(&fs, id)
        .expect("seed pack")
        .material
        .pack
        .to_bytes();
    let cases: [(&str, &str, &str, &[u8]); 3] = [
        ("by-name", id.as_str(), "manifest.tsv", &manifest),
        (
            "by-source-bytes",
            "fchem-renamed-copy",
            "properties.tsv",
            &source,
        ),
        (
            "by-compiled-bytes",
            "models/fchem-compiled-copy",
            "pack.bin",
            &compiled,
        ),
    ];
    for (stage, dir, file, bytes) in cases {
        let chemdb = scratch(&format!("bd056-inv-data-05-{stage}")).join("data/chemdb");
        std::fs::create_dir_all(chemdb.join(dir)).expect("mkdir");
        std::fs::write(chemdb.join(dir).join(file), bytes).expect("plant copy");
        let refusal = expect_rule(
            &format!("inv-data-05/{stage}"),
            Rule::ChemdbCopy,
            lock::check_no_upstream_copy(&chemdb, &locked, &imported),
        );
        lines.push(
            Line::check("BD-056.01", format!("inv-data-05/{stage}"), started)
                .input("planted", b3(bytes))
                .refused(&refusal)
                .render(),
        );
    }
    // The record path never copies: a record naming an unlocked hash is refused.
    let mut records = load_dir(&workspace().join("data/chemreg/rekey")).expect("records");
    let first = records.remove(0);
    let mut other = locked.clone();
    other.packs.retain(|p| p.pack_id != first.pack().pack_id());
    let refusal = expect_rule(
        "inv-data-05/unlocked-record",
        Rule::UpstreamHash,
        lock::check_record_refs(&other, std::slice::from_ref(&first)),
    );
    lines.push(
        Line::check("BD-056.01", "inv-data-05/unlocked-record", started)
            .input("record", b3(first.to_text().as_bytes()))
            .refused(&refusal)
            .render(),
    );
    emit("bd056_01_inv_data_05.jsonl", &lines);
}

#[test]
fn nl03_import_leaves_matdb_unchanged_and_a_frankensim_target_refuses() {
    let started = Instant::now();
    let fs = frankensim();
    let (_, locked) = committed();
    let mut lines = Vec::new();
    // Honest: the tree digest before and after the import is equal, and equals the committed census's.
    let tree = matdb_tree(&fs);
    let (imported, digest) = lock::guarded(&tree, || lock::import_default(&locked, &fs))
        .expect("the import leaves data/matdb unchanged");
    assert_eq!(imported.len(), locked.packs.len());
    assert_eq!(tree_digest(&tree).expect("rehash"), digest);
    let census =
        std::fs::read_to_string(workspace().join(import::census::CENSUS_FILE)).expect("census");
    assert!(
        census.contains(&format!("matdb_tree = \"{}\"\n", b3_of(&digest.digest))),
        "stage nl-03/import: the committed census binds another matdb tree than the pinned checkout's"
    );
    lines.push(
        Line::check("BD-056.02", "nl-03/import-tree-unchanged", started)
            .input("matdb_tree", b3_of(&digest.digest))
            .extra("files", digest.files.to_string())
            .render(),
    );
    // Planted: an import that writes under a (scratch) FrankenSim data/matdb tree is refused.
    let fake = scratch("bd056-nl03-fake-frankensim").join("frankensim/data/matdb");
    std::fs::create_dir_all(fake.join("seed-v1/x")).expect("mkdir");
    std::fs::write(
        fake.join("seed-v1/x/manifest.tsv"),
        b"frankensim.matdb-manifest.v3\n",
    )
    .expect("seed");
    let refusal = expect_rule(
        "nl-03/import-writes-tree",
        Rule::FrankensimTree,
        lock::guarded(&fake, || {
            std::fs::write(fake.join("seed-v1/fchem-staged.tsv"), b"planted")
                .map_err(|e| fchem_packs::Refusal::new(Rule::Io, e.to_string(), "scratch"))
        }),
    );
    lines.push(
        Line::check("BD-056.02", "nl-03/import-writes-tree", started)
            .input("planted", b3(b"planted"))
            .refused(&refusal)
            .render(),
    );
    // Planted: an emitter target inside FrankenSim's tree; honest: local staging.
    let target = fs.join("data/matdb/seed-v1/fchem-bd056-staged");
    let refusal = expect_rule(
        "nl-03/frankensim-target",
        Rule::FrankensimTree,
        lint::check_not_frankensim(&target),
    );
    lines.push(
        Line::check("BD-056.02", "nl-03/frankensim-target", started)
            .input("target", b3(b"data/matdb/seed-v1/fchem-bd056-staged"))
            .refused(&refusal)
            .render(),
    );
    let staging = scratch("bd056-local-staging");
    lint::check_not_frankensim(&staging).expect("local staging is not FrankenSim's tree");
    // The NL-03 lint over the sealed corpus: no finding.
    let (code, out, err) =
        fchem_pack(&["lint", "--rules", "NL-03", "--root", ws_arg(&workspace())]);
    assert_eq!(code, Some(0), "stage nl-03/fchem-pack-lint: {out}{err}");
    assert!(out.contains("findings=0"), "{out}");
    lines.push(
        Line::check("BD-056.02", "nl-03/fchem-pack-lint", started)
            .input(
                "seal",
                b3(&std::fs::read(workspace().join("data/chemdb/SEAL")).expect("SEAL")),
            )
            .extra("output", json_str(out.trim_end()))
            .render(),
    );
    // check-substrate (BD-019) is landed and tested in xtask/tests/g_sub_04.rs; fchem-packs itself does not invoke it.
    let mut unavailable = Line::check("BD-056.02", "nl-03/check-substrate", started)
        .input("matdb_tree", b3_of(&digest.digest))
        .extra(
            "reason",
            json_str("BD-019 check-substrate is landed and tested in xtask/tests/g_sub_04.rs (not invoked directly by fchem-packs)"),
        );
    unavailable.outcome = "Unavailable";
    lines.push(unavailable.render());
    emit("bd056_02_nl03.jsonl", &lines);
}
