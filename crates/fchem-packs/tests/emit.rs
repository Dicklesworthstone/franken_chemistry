//! BD-052.08: one `material-tsv-v1` emit and its `NormalizedPack` round trip, byte-identical; destination-invariant
//! bytes (INV-DATA-06); a named consumer (INV-DATA-07); nothing written into FrankenSim's tree (NL-03).
//!
//! Green does NOT prove: that FrankenSim's own xtask compiles these TSVs to the same bytes (G-DATA-05; BD-181), or
//! that packs using records outside the M0 subset (curves, joint statistics, semantic quantity kinds) emit: they are
//! refused with FCHEM-DATA-EMIT-FAMILY-LIMIT.

mod support;

use fchem_packs::Rule;
use fchem_packs::emit::material_tsv::{self, TsvFiles};
use fchem_packs::emit::{CARD_FILE, emit, place};
use fchem_packs::import::{self, SEED_TG_PACKS};
use fchem_packs::licence::LicenseTier;
use fchem_registry::{Chemistry, FormulationId, MaterialState, PhaseTag, ProcessRouteId};
use std::path::PathBuf;
use std::time::Instant;
use support::{
    CASES, Line, Rng, b3, case_seed, emit as emit_log, master_seed, material, measured,
    random_scalars, request, scratch, tree, workspace,
};

/// Property: for seeded fixture packs, TSV → NormalizedPack → TSV is byte-identical, and so is the compiled pack.
#[test]
fn emit_normalized_pack_emit_is_byte_identical() {
    let started = Instant::now();
    let master = master_seed(0x5eed_0052_0008);
    for case in 0..CASES {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let id = format!("fchem-rt-p{case}");
        let m = material(
            &id,
            "round-trip source",
            "CC-BY-4.0",
            &random_scalars(&mut rng),
        );
        let first = material_tsv::write(&m).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        let read = material_tsv::read(&first).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        let second = material_tsv::write(&read).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        assert_eq!(first, second, "seed {seed}");
        let again = material_tsv::read(&second).expect("re-read");
        assert_eq!(read.pack.to_bytes(), again.pack.to_bytes(), "seed {seed}");
        // The compiled bytes decode back to the same pack.
        let bytes = read.pack.to_bytes();
        let decoded =
            fs_matdb::NormalizedPack::from_bytes_verified(read.pack.content_hash(), &bytes)
                .expect("decode");
        assert_eq!(decoded, read.pack, "seed {seed}");
    }
    let line = Line::check("BD-052.08", "emit/round-trip-property", started)
        .seed(master)
        .extra("cases", CASES.to_string())
        .render();
    emit_log("bd052_08_property.jsonl", &[line]);
}

fn frankensim() -> PathBuf {
    let home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cargo")));
    import::locate_frankensim(
        &workspace(),
        std::env::var_os("FCHEM_FRANKENSIM_ROOT").map(PathBuf::from),
        home,
    )
    .expect("pinned FrankenSim checkout")
}

/// The finite M0 fixture set: the four seed Tg packs read under the default, re-emitted and re-read.
#[test]
fn seed_packs_round_trip_and_emit_identically_to_every_destination() {
    let started = Instant::now();
    let fs = frankensim();
    let mut lines = Vec::new();
    for (i, (id, ..)) in SEED_TG_PACKS.iter().enumerate() {
        let seed = import::read_seed_pack(&fs, id).expect(id);
        let first = material_tsv::write(&seed.material).expect("write");
        let second =
            material_tsv::write(&material_tsv::read(&first).expect("read")).expect("write again");
        assert_eq!(first, second, "{id}");
        // Emit under an fchem id with a material-card pack, place into two destinations, compare every byte.
        let fchem_id = format!("fchem-seed-tg{i}");
        let mut m = seed.material.clone();
        m.header.pack_id = fchem_id.clone();
        let m = material_tsv::read(&material_tsv::write(&m).expect("rename"))
            .expect("renamed pack reads");
        let mut req = request(&fchem_id, m, measured(9), LicenseTier::OpenRedistributable);
        req.card_state = Some(MaterialState::new(
            Chemistry::Formulation(FormulationId::from_full_bytes([i as u8 + 1; 32])),
            PhaseTag::parse("cured-network").expect("vocabulary tag"),
            ProcessRouteId::from_full_bytes([0x42; 32]),
        ));
        let pack = emit(&req).expect("emit");
        assert!(
            pack.files.contains_key(CARD_FILE),
            "FSMCDPK emitted with a material state"
        );
        let card = fs_matdb::NormalizedMaterialCardPack::from_bytes(&pack.files[CARD_FILE])
            .expect("card decodes");
        assert_eq!(card.pack_id(), fchem_id);
        let again = emit(&req).expect("emit twice");
        assert_eq!(again, pack, "{id}: emit is a function of the request");
        let (a, b) = (
            scratch("emit-dest-a").join("data/chemdb"),
            scratch("emit-dest-b").join("x/y/data/chemdb"),
        );
        let da = place(&pack, &a).expect("place a");
        let db = place(&pack, &b).expect("place b");
        assert_eq!(
            tree(&da),
            tree(&db),
            "{id}: bytes depend on the destination"
        );
        assert_eq!(
            tree(&da),
            pack.files,
            "{id}: placed bytes are the emitted bytes"
        );
        lines.push(
            Line::check("BD-052.08", format!("emit/seed/{id}"), started)
                .input("tsv", b3(&first.files["properties.tsv"]))
                .input("compiled", b3(&pack.files["pack.bin"]))
                .input("composite", b3(&pack.files["COMPOSITE"]))
                .input("card", b3(&pack.files[CARD_FILE]))
                .render(),
        );
    }
    emit_log("bd052_08_seed.jsonl", &lines);
}

#[test]
fn emit_without_consumer_or_into_frankensim_is_refused() {
    let started = Instant::now();
    let m = material(
        "fchem-x-consumer",
        "src",
        "CC-BY-4.0",
        &[support::Scalar::new("density", "1000", "kg/m3")],
    );
    let mut req = request(
        "fchem-x-consumer",
        m,
        measured(1),
        LicenseTier::OpenRedistributable,
    );
    req.consumer = "  ".to_owned();
    let no_consumer = emit(&req).expect_err("no consumer");
    assert_eq!(no_consumer.rule, Rule::ConsumerMissing);
    req.consumer = "fs-matdb material card".to_owned();
    let pack = emit(&req).expect("honest control");
    let ws = scratch("emit-nl03");
    let mut lines = Vec::new();
    for target in [
        "frankensim/data/matdb",
        "deps/frankensim-35f74e1/dca8bbb/data/matdb/seed-v1",
        "vendor/data/matdb",
    ] {
        let refusal = place(&pack, &ws.join(target)).expect_err(target);
        assert_eq!(refusal.rule, Rule::FrankensimTree, "{target}");
        assert!(tree(&ws).is_empty(), "{target}: something was written");
        lines.push(
            Line::check("BD-052.08", format!("emit/nl-03/{target}"), started)
                .input("composite", b3(&pack.files["COMPOSITE"]))
                .refused(&refusal)
                .render(),
        );
    }
    lines.push(
        Line::check("BD-052.08", "emit/consumer-missing", started)
            .input("request", b3(req.material.header.pack_id.as_bytes()))
            .refused(&no_consumer)
            .render(),
    );
    emit_log("bd052_08_refusals.jsonl", &lines);
}

#[test]
fn records_outside_the_m0_subset_refuse_with_family_limit() {
    let t = support::tsv(
        "fchem-x-curve",
        "src",
        "CC-BY-4.0",
        &[support::Scalar::new("density", "1000", "kg/m3")],
    );
    let mut files = t.files.clone();
    let mut src = String::from_utf8(files["properties.tsv"].clone()).expect("utf8");
    src.push_str("curve\tc9\to0\tdensity\ttemperature\tK\tkg/m3\tlinear\t1:2\n");
    files.insert("properties.tsv".to_owned(), src.into_bytes());
    let refusal = material_tsv::read(&TsvFiles { files }).expect_err("curve record");
    assert_eq!(refusal.code(), Some("FCHEM-DATA-EMIT-FAMILY-LIMIT"));
    let mut files = t.files.clone();
    let bad = String::from_utf8(files["properties.tsv"].clone())
        .expect("utf8")
        .replace("1000\tkg/m3", "1000\tfurlong");
    files.insert("properties.tsv".to_owned(), bad.into_bytes());
    assert_eq!(
        material_tsv::read(&TsvFiles { files })
            .expect_err("unit")
            .code(),
        Some("FCHEM-DATA-EMIT-GRAMMAR")
    );
}
