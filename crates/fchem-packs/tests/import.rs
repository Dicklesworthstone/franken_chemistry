//! BD-052.07: the upstream arms. Under the OPEN-DATA-10 default the four seed-v1 Tg packs are read from the pinned
//! FrankenSim checkout through this crate's reader, flagged `parity-unverified`, and G-DATA-05 reports red. The pinned
//! compile arm's refusals (binary BLAKE3 before execution, content-hash mismatch, INV-DATA-05) are planted here.
//!
//! Green does NOT prove: parity with FrankenSim's xtask compiler (no pinned binary exists: BD-181), or anything about
//! seed-v1 packs other than the four. The stand-in binary test exercises the exec-and-verify plumbing with a shell
//! script that copies bytes this reader produced; it is not a FrankenSim compile and is not evidence of parity.

mod support;

use fchem_packs::Rule;
use fchem_packs::import::{
    self, LockedPack, Parity, SEED_TG_PACKS, UpstreamLock, cache_path, compile_upstream,
    g_data_05_green, read_seed_pack, verify_compiled,
};
use fchem_packs::licence::map::LicenceMap;
use std::path::PathBuf;
use std::time::Instant;
use support::{Line, b3, b3_of, emit, json_str, scratch, workspace};

fn frankensim() -> PathBuf {
    let home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cargo")));
    let explicit = std::env::var_os("FCHEM_FRANKENSIM_ROOT").map(PathBuf::from);
    // Fails, never skips: the pinned checkout is a build input of this crate (fs-matdb comes from it).
    import::locate_frankensim(&workspace(), explicit, home)
        .expect("pinned FrankenSim checkout with data/matdb/seed-v1")
}

#[test]
fn seed_packs_are_parity_unverified_and_g_data_05_is_red() {
    let started = Instant::now();
    let fs = frankensim();
    let map =
        LicenceMap::load(&workspace().join("data/chemreg/licence-map.toml")).expect("licence map");
    let mut parities = Vec::new();
    let mut lines = Vec::new();
    for (id, manifest_pin, source_pin) in SEED_TG_PACKS {
        let p = read_seed_pack(&fs, id).expect(id);
        assert_eq!(p.parity, Parity::Unverified);
        assert_eq!(fs_blake3::ContentHash(p.manifest_b3).to_hex(), manifest_pin);
        assert_eq!(fs_blake3::ContentHash(p.source_b3).to_hex(), source_pin);
        assert_eq!(p.material.header.pack_id, id);
        let claims = p.material.pack.claims().claims_ordered().count();
        assert!(claims >= 1, "{id}");
        // Every claim carries a glass-transition or companion value in coherent SI; Tg packs hold a K value.
        assert!(
            p.material
                .pack
                .claims()
                .claims_ordered()
                .any(|(_, c)| c.key.name().contains("glass")),
            "{id} has no glass-transition claim"
        );
        let tier = map.resolve(&p.material.header.licence).tier;
        parities.push(p.parity);
        lines.push(
            Line::check("BD-052.07", format!("import/parity/{id}"), started)
                .input("manifest", format!("b3:{manifest_pin}"))
                .input("source", format!("b3:{source_pin}"))
                .input("compiled", b3(&p.material.pack.to_bytes()))
                .extra("parity", json_str(p.parity.as_str()))
                .extra("claims", claims.to_string())
                .extra("tier", json_str(&tier.to_string()))
                .render(),
        );
    }
    assert!(
        !g_data_05_green(&parities),
        "G-DATA-05 must be red under the default"
    );
    assert!(
        g_data_05_green(&[Parity::Pinned]),
        "honest control: pinned parity is green"
    );
    assert!(!g_data_05_green(&[]), "no packs is not green");
    lines.push(
        Line::check("BD-052.07", "import/g-data-05", started)
            .input(
                "packs",
                b3(SEED_TG_PACKS.map(|p| p.0).join("\n").as_bytes()),
            )
            .outcome_fail_closed()
            .extra("g_data_05", json_str("red"))
            .render(),
    );
    emit("bd052_07_parity.jsonl", &lines);
}

/// The G-DATA-05 line records a gate that is red by design: PENDING, not PASS.
trait FailClosed {
    fn outcome_fail_closed(self) -> Self;
}

impl FailClosed for Line {
    fn outcome_fail_closed(mut self) -> Self {
        self.outcome = "PENDING";
        self
    }
}

#[test]
fn tampered_seed_source_is_refused() {
    let fs = frankensim();
    let (id, ..) = SEED_TG_PACKS[3];
    let fake = scratch("import-tamper");
    let dir = fake.join(import::SEED_DIR).join(id);
    std::fs::create_dir_all(&dir).expect("mkdir");
    let src = fs.join(import::SEED_DIR).join(id);
    std::fs::copy(src.join("manifest.tsv"), dir.join("manifest.tsv")).expect("copy");
    let mut source = std::fs::read(src.join("properties.tsv")).expect("read");
    source.extend_from_slice(b"\n");
    std::fs::write(dir.join("properties.tsv"), source).expect("write");
    assert_eq!(
        read_seed_pack(&fake, id).expect_err("tampered").rule,
        Rule::UpstreamHash
    );
    assert_eq!(
        read_seed_pack(&fs, "fsri-memory-foam-pad-unconditioned-2022")
            .expect_err("not a Tg pack")
            .rule,
        Rule::EmitFamilyLimit
    );
}

fn lock_for(binary: &[u8], pack_id: &str, content_hash: [u8; 32]) -> UpstreamLock {
    UpstreamLock {
        frankensim_rev: import::FRANKENSIM_REV.to_owned(),
        xtask_binary: *fs_blake3::hash_bytes(binary).as_bytes(),
        packs: vec![LockedPack {
            pack_id: pack_id.to_owned(),
            content_hash,
        }],
    }
}

#[test]
fn planted_compiled_hash_mismatch_refuses() {
    let started = Instant::now();
    let p = read_seed_pack(&frankensim(), SEED_TG_PACKS[0].0).expect("seed pack");
    let bytes = p.material.pack.to_bytes();
    let honest = *p.material.pack.content_hash().as_bytes();
    let locked = LockedPack {
        pack_id: SEED_TG_PACKS[0].0.to_owned(),
        content_hash: honest,
    };
    verify_compiled(&locked, &bytes).expect("honest control");
    let mut wrong = honest;
    wrong[0] ^= 1;
    let refusal = verify_compiled(
        &LockedPack {
            content_hash: wrong,
            ..locked.clone()
        },
        &bytes,
    )
    .expect_err("mismatch");
    assert_eq!(refusal.rule, Rule::UpstreamHash);
    let mut garbled = bytes.clone();
    let mid = garbled.len() / 2;
    garbled[mid] ^= 0xff;
    assert_eq!(
        verify_compiled(&locked, &garbled)
            .expect_err("garbled")
            .rule,
        Rule::UpstreamHash
    );
    // The lock text round-trips and refuses non-canonical text.
    let lock = lock_for(b"x", SEED_TG_PACKS[0].0, honest);
    assert_eq!(UpstreamLock::parse(&lock.encode()).expect("lock"), lock);
    assert!(UpstreamLock::parse(&lock.encode().replace("b3:", "B3:")).is_err());
    let line = Line::check("BD-052.07", "import/planted-hash-mismatch", started)
        .input("compiled", b3(&bytes))
        .input("locked", b3_of(&wrong))
        .refused(&refusal)
        .render();
    emit("bd052_07_hash.jsonl", &[line]);
}

#[test]
fn pinned_binary_mismatch_refuses_before_execution_and_chemdb_is_refused() {
    let started = Instant::now();
    let ws = scratch("import-binary");
    let marker = ws.join("EXECUTED");
    let script = format!("#!/bin/sh\ntouch '{}'\nexit 0\n", marker.display());
    let binary = ws.join("xtask");
    std::fs::write(&binary, &script).expect("write stand-in");
    make_executable(&binary);
    let manifest = frankensim()
        .join(import::SEED_DIR)
        .join(SEED_TG_PACKS[0].0)
        .join("manifest.tsv");
    let lock = lock_for(b"some other binary", SEED_TG_PACKS[0].0, [0; 32]);
    let refusal = compile_upstream(
        &lock,
        &binary,
        &manifest,
        &ws.join("cache"),
        SEED_TG_PACKS[0].0,
    )
    .expect_err("pin");
    assert_eq!(refusal.rule, Rule::UpstreamBinary);
    assert!(!marker.exists(), "the unpinned binary ran");
    // INV-DATA-05: a cache root inside data/chemdb is refused, also before execution.
    let lock = lock_for(script.as_bytes(), SEED_TG_PACKS[0].0, [0; 32]);
    let refusal2 = compile_upstream(
        &lock,
        &binary,
        &manifest,
        &ws.join("data/chemdb"),
        SEED_TG_PACKS[0].0,
    )
    .expect_err("chemdb");
    assert_eq!(refusal2.rule, Rule::ChemdbCopy);
    assert!(!marker.exists());
    // Relative paths refuse.
    let rel = compile_upstream(
        &lock,
        &binary,
        std::path::Path::new("manifest.tsv"),
        &ws.join("cache"),
        SEED_TG_PACKS[0].0,
    );
    assert_eq!(rel.expect_err("relative").rule, Rule::Io);
    let line = Line::check("BD-052.07", "import/pinned-binary", started)
        .input("binary", b3(script.as_bytes()))
        .refused(&refusal)
        .render();
    emit("bd052_07_binary.jsonl", &[line]);
}

#[cfg(unix)]
fn make_executable(path: &std::path::Path) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).expect("chmod");
}

#[cfg(not(unix))]
fn make_executable(_: &std::path::Path) {}

/// Plumbing only (see the module note): a stand-in binary with a matching pin writes bytes to the `--out` path it is
/// given; the import verifies them against the lock and lands them under cache/upstream/<rev>/<pack_id>/.
#[cfg(unix)]
#[test]
fn stand_in_binary_exercises_exec_and_verify_plumbing() {
    let ws = scratch("import-plumbing");
    let p = read_seed_pack(&frankensim(), SEED_TG_PACKS[2].0).expect("seed pack");
    let bytes_file = ws.join("prepared.bin");
    std::fs::write(&bytes_file, p.material.pack.to_bytes()).expect("prepared");
    // `$5` is the --out path (argv: matdb-pack --manifest <m> --out <o>).
    let script = format!(
        "#!/bin/sh\n[ \"$1\" = matdb-pack ] || exit 9\ncp '{}' \"$5\"\n",
        bytes_file.display()
    );
    let binary = ws.join("xtask");
    std::fs::write(&binary, &script).expect("write");
    make_executable(&binary);
    let manifest = frankensim()
        .join(import::SEED_DIR)
        .join(SEED_TG_PACKS[2].0)
        .join("manifest.tsv");
    let honest = *p.material.pack.content_hash().as_bytes();
    let lock = lock_for(script.as_bytes(), SEED_TG_PACKS[2].0, honest);
    let pack = compile_upstream(
        &lock,
        &binary,
        &manifest,
        &ws.join("cache"),
        SEED_TG_PACKS[2].0,
    )
    .expect("plumbing");
    assert_eq!(pack, p.material.pack);
    assert!(
        cache_path(
            &ws.join("cache"),
            import::FRANKENSIM_REV,
            SEED_TG_PACKS[2].0
        )
        .is_file()
    );
    let mut wrong = honest;
    wrong[31] ^= 1;
    let lock = lock_for(script.as_bytes(), SEED_TG_PACKS[2].0, wrong);
    let refusal = compile_upstream(
        &lock,
        &binary,
        &manifest,
        &ws.join("cache2"),
        SEED_TG_PACKS[2].0,
    )
    .expect_err("mismatch");
    assert_eq!(refusal.rule, Rule::UpstreamHash);
}
