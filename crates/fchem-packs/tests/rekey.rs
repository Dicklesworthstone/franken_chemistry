//! BD-055.04: re-key on read, the injective map, the byte-identical inverse and idempotence (§8.5, §30.6, INV-ID-03,
//! INV-ID-07; ADR-019).
//!
//! Green proves: the five committed `rekey.v1` records are exactly §30.6's (typed in `rekey_oracle`, bound to the
//! packs as read); re-key on read gives five claims, each carrying exactly its record's added axes and source label,
//! none dropped or zero, on the legacy target, with zero anchors; for each record the inverse gives back the original
//! `properties.tsv` row bytes (checked against an independent scan of the pinned file, at §30.6's line) and the
//! upstream claim id, and the compiled value is §30.6's; the source pack bytes equal the BLAKE3 pins before and after;
//! a record naming the wrong compiled spelling, the wrong source spelling, an unread pack, two rows, a pack whose
//! compiled key names two claims, or one row twice, refuses; and over 1,000 seeded random record sets on synthetic
//! packs the map is accepted exactly when the test's own image oracle finds it injective, its inverse recovers every
//! row, and re-applying it to its own output changes nothing.
//! Step 3 runs the built no-laundering checks over the view: every offer to write the five re-keyed rows as a pack (three
//! roles, three origins, five destinations) refuses with the rule an independent oracle predicts (NL-03 for the
//! FrankenSim tree, INV-DATA-05 for the `data/chemdb` partitions, NL-01 for a non-`Measured` origin, NL-02 for an
//! upstream pack id); a full `emit` of a re-keyed pack's material as an observation refuses NL-01; the upstream files
//! placed in a corpus partition do not scan (the scan refuses them on layout, no `COMPOSITE`, before any sidecar
//! check) and the BD-053 harness's NL-08 check finds their `fchem.sidecar.v1` missing; and the checks pass where they
//! should (a synthetic `fchem-*` view offered outside every corpus partition), so the refusals are not vacuous.
//! Green does NOT prove: that the whole BD-053 harness (NL-04, the NL-05 lineage walk) runs over the view (a re-key
//! view is not a pack; `check_offer` keeps its own checks); that a `Measured` origin is unobtainable in production
//! (fchem-claim's ingest capability has no production issuer until BD-151; the test reaches one only through the
//! `admission-fixtures` door); that the compiled hash is FrankenSim's own (OPEN-DATA-10, `parity-unverified`,
//! G-DATA-05 red); or anything about the Tg values themselves.

mod rekey_oracle;
mod support;

use fchem_packs::Rule;
use fchem_packs::emit::material_tsv::TsvFiles;
use fchem_packs::emit::{emit, material_tsv};
use fchem_packs::import::SEED_DIR;
use fchem_packs::import::rekey::{Image, KeyedRow, Rekeyer, SourcePack, UpstreamPackRef};
use fchem_packs::import::{FRANKENSIM_REV, SEED_TG_PACKS};
use fchem_packs::licence::LicenseTier;
use fchem_packs::lint::{Defect, Registry, RuleId, Subject};
use fchem_packs::pack::PackRole;
use fchem_packs::seal::{Partition, SealedCorpus};
use fchem_registry::{AddedAxis, KeyRegistry, LEGACY_TG, MethodFamily, Rekey, RekeyFields};
use rekey_oracle::{ROWS, committed_records, pack_file, scan_row, seed_packs};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;
use support::{
    Line, Rng, Scalar, b3, calibrated, case_seed, computed, json_str, master_seed, measured,
    request, scratch, tsv, workspace,
};

const BEAD: &str = "BD-055.04";
const RECORD_SETS: u64 = 1_000;

fn line(stage: &str, started: Instant) -> Line {
    Line::check(BEAD, stage, started)
}

#[test]
fn rekey_unit_inverse_reproduces_each_row_and_claim_id() {
    let started = Instant::now();
    let keys = KeyRegistry::tg();
    let packs = seed_packs();
    let records = committed_records(&packs);
    let rekeyer =
        Rekeyer::new(records, &keys).expect("the five records are a valid, injective set");
    let view = rekeyer.read(&packs).expect("all five rows re-key");
    assert_eq!(view.claims().len(), 5, "all five seed-v1 Tg rows re-key");
    assert_eq!(view.anchors_created(), 0, "zero anchors");
    let mut lines = Vec::new();
    for row in &ROWS {
        let claim = view
            .claims()
            .iter()
            .find(|c| c.pack().pack_id() == row.pack_id && c.claim_id() == row.claim_id)
            .unwrap_or_else(|| panic!("row {} not re-keyed", row.row));
        let (preimage, back) = rekeyer
            .inverse_row(&claim.image(), &packs)
            .unwrap_or_else(|e| panic!("row {}: {e}", row.row));
        assert_eq!(preimage.claim_id, row.claim_id, "row {}: claim id", row.row);
        assert_eq!(
            preimage.original_key, row.source_key,
            "row {}: original key",
            row.row
        );
        assert_eq!(&preimage.pack, claim.pack(), "row {}: pack", row.row);
        let source = pack_file(row.pack_id, "properties.tsv");
        let independent = scan_row(&source, row.claim_id);
        assert_eq!(independent[0].0, row.line, "row {}: §30.6 line", row.row);
        assert_eq!(
            back.lines(),
            &independent[..],
            "row {} ({}/{}): inverse bytes differ from properties.tsv",
            row.row,
            row.pack_id,
            row.claim_id
        );
        assert_eq!(back.scalar_line().0, row.line);
        assert_eq!(
            claim.value_bits(),
            row.value_k.to_bits(),
            "row {}: value",
            row.row
        );
        let joined = |lines: &[(usize, Vec<u8>)]| -> Vec<u8> {
            lines
                .iter()
                .flat_map(|(_, l)| l.iter().copied().chain(*b"\n"))
                .collect()
        };
        lines.push(
            line("rekey/apply", started)
                .input("manifest", b3(&pack_file(row.pack_id, "manifest.tsv")))
                .input("source", b3(&source))
                .input("claim_id", b3(row.claim_id.as_bytes()))
                .input("record", b3(claim.record().to_text().as_bytes()))
                .extra("row", row.row.to_string())
                .extra("pack_id", json_str(row.pack_id))
                .extra("claim_id", json_str(row.claim_id))
                .extra("row_b3", json_str(&b3(&joined(&independent))))
                .extra("inverse_b3", json_str(&b3(&joined(back.lines()))))
                .render(),
        );
    }
    support::emit("bd055_04_apply.jsonl", &lines);
}

#[test]
fn rekey_unit_each_claim_carries_exactly_its_records_axes_and_label() {
    let started = Instant::now();
    let keys = KeyRegistry::tg();
    let packs = seed_packs();
    let before: Vec<(String, String)> = packs
        .iter()
        .map(|p| (b3(p.manifest_bytes()), b3(p.source_bytes())))
        .collect();
    let view = Rekeyer::new(committed_records(&packs), &keys)
        .expect("valid")
        .read(&packs)
        .expect("reads");
    for row in &ROWS {
        let claim = view
            .claims()
            .iter()
            .find(|c| c.pack().pack_id() == row.pack_id && c.claim_id() == row.claim_id)
            .expect("re-keyed");
        let got: Vec<(&str, u8, u8, Option<&str>)> = claim
            .added_axes()
            .iter()
            .map(|a| (a.name(), a.bounds().0, a.bounds().1, a.caveat()))
            .collect();
        assert_eq!(got, row.axes, "row {}: added axes", row.row);
        assert!(
            claim
                .added_axes()
                .iter()
                .all(|a| a.is_unknown_context() || a.bounds() == (1, 1)),
            "row {}: an axis is neither [0,0] unknown context nor [1,1] approximate",
            row.row
        );
        assert_eq!(
            claim.source_label(),
            row.source_label,
            "row {}: label",
            row.row
        );
        assert_eq!(claim.target_key(), LEGACY_TG, "row {}: target", row.row);
        assert_eq!(claim.source_key(), row.source_key);
        assert_eq!(claim.compiled_key(), row.compiled_key);
        assert_eq!(claim.method_family(), row.family);
        assert!(!claim.anchor_eligible(), "row {}: anchor", row.row);
    }
    // INV-ID-07, NL-03: the source bytes are the pinned bytes before and after the re-key.
    let after: Vec<(String, String)> = packs
        .iter()
        .map(|p| (b3(p.manifest_bytes()), b3(p.source_bytes())))
        .collect();
    assert_eq!(before, after);
    for ((pack, digests), (id, manifest_pin, source_pin)) in
        packs.iter().zip(&after).zip(SEED_TG_PACKS)
    {
        assert_eq!(pack.reference().pack_id(), id);
        assert_eq!(
            digests,
            &(format!("b3:{manifest_pin}"), format!("b3:{source_pin}")),
            "{id}"
        );
        assert_eq!(
            b3(&pack_file(id, "properties.tsv")),
            format!("b3:{source_pin}"),
            "{id}: the checkout"
        );
    }
    let render = line("rekey/apply/axes", started)
        .input("packs", b3(format!("{after:?}").as_bytes()))
        .extra("rows", "5".to_owned())
        .extra("anchors_created", view.anchors_created().to_string())
        .extra(
            "bd053_lint",
            json_str("a re-key view is not a pack: check_offer runs NL-03, INV-DATA-05, NL-01, NL-02; view kept outside every emit path"),
        )
        .render();
    support::emit("bd055_04_axes.jsonl", &[render]);
}

/// A record over a synthetic or seed row with the given fields (legacy target unless set).
fn record(pack: &UpstreamPackRef, claim_id: &str, source: &str, compiled: &str) -> RekeyFields {
    RekeyFields {
        pack: pack.to_record().expect("pack ref"),
        claim_id: claim_id.to_owned(),
        source_key: source.to_owned(),
        compiled_key: compiled.to_owned(),
        target_key: LEGACY_TG.to_owned(),
        method_family: MethodFamily::Dsc,
        added_axes: vec![AddedAxis::unknown("heating_rate_known").expect("axis")],
        source_label: Some(source.to_owned()),
        anchor_eligible: false,
    }
}

fn refused_with(
    result: Result<impl std::fmt::Debug, fchem_packs::Refusal>,
    rule: Rule,
    needle: &str,
    case: &str,
) -> fchem_packs::Refusal {
    let refusal = result.err().unwrap_or_else(|| panic!("{case}: accepted"));
    assert_eq!(refusal.rule, rule, "{case}: {refusal}");
    assert!(refusal.reason.contains(needle), "{case}: {refusal}");
    refusal
}

#[test]
fn rekey_unit_planted_spelling_drift_unread_pack_and_double_match_refuse() {
    let started = Instant::now();
    let keys = KeyRegistry::tg();
    let packs = seed_packs();
    let honest = committed_records(&packs);
    let row_1 = &ROWS[0];
    let duran = rekey_oracle::pack_ref(&packs, row_1.pack_id).clone();
    let mut lines = Vec::new();
    let mut log = |case: &str, refusal: &fchem_packs::Refusal, input: &[u8]| {
        lines.push(
            line(&format!("rekey/apply/planted/{case}"), started)
                .input("record", b3(input))
                .refused(refusal)
                .render(),
        );
    };
    // Compiled-spelling drift: the record says the manifest compiles the key as itself; the v3 manifest says not.
    let drift = Rekey::new(record(
        &duran,
        row_1.claim_id,
        row_1.source_key,
        row_1.source_key,
    ))
    .expect("shape");
    let r = refused_with(
        Rekeyer::new(vec![drift.clone()], &keys)
            .expect("valid")
            .read(&packs),
        Rule::Rekey,
        "spelling drift",
        "drift",
    );
    log("compiled-drift", &r, drift.to_text().as_bytes());
    // Source-spelling mismatch: matched by its compiled spelling, but properties.tsv spells the key otherwise.
    let swapped = Rekey::new(record(
        &duran,
        row_1.claim_id,
        row_1.compiled_key,
        row_1.source_key,
    ))
    .expect("shape");
    let r = refused_with(
        Rekeyer::new(vec![swapped.clone()], &keys)
            .expect("valid")
            .read(&packs),
        Rule::Rekey,
        "source spelling",
        "swapped",
    );
    log("source-spelling", &r, swapped.to_text().as_bytes());
    // A record bound to other compiled bytes (one hash bit flipped) matches no row read.
    let mut flipped = honest[0].to_fields();
    let mut hash = *flipped.pack.compiled_content_hash();
    hash[0] ^= 1;
    flipped.pack =
        fchem_registry::PackRef::new(FRANKENSIM_REV, flipped.pack.pack_id(), hash).expect("pack");
    let flipped = Rekey::new(flipped).expect("shape");
    let r = refused_with(
        Rekeyer::new(vec![flipped.clone()], &keys)
            .expect("valid")
            .read(&packs),
        Rule::Rekey,
        "matches no row",
        "hash",
    );
    log("unread-pack", &r, flipped.to_text().as_bytes());
    // The pack read twice: one record matches two rows.
    let twice = [packs[0].clone(), packs[0].clone()];
    let r = refused_with(
        Rekeyer::new(honest[..1].to_vec(), &keys)
            .expect("valid")
            .read(&twice),
        Rule::Rekey,
        "matches two rows",
        "twice",
    );
    log("two-rows", &r, honest[0].to_text().as_bytes());
    // Two records on one row.
    let mut second = honest[0].to_fields();
    second
        .added_axes
        .push(AddedAxis::unknown("dsc_convention_known").expect("axis"));
    let second = Rekey::new(second).expect("shape");
    let r = refused_with(
        Rekeyer::new(vec![honest[0].clone(), second.clone()], &keys),
        Rule::Rekey,
        "both re-key",
        "one row twice",
    );
    log("one-row-twice", &r, second.to_text().as_bytes());
    // A compiled key naming two claims of the pack cannot be linked to one.
    let files = tsv(
        "fchem-synthetic-twin",
        "BD-055.04 planted twin",
        "CC-BY-4.0",
        &[
            Scalar::new("tg_twin", "300", "K"),
            Scalar::new("tg_twin", "310", "K"),
        ],
    );
    let twin = SourcePack::from_tsv(FRANKENSIM_REV, files).expect("reads");
    let twin_record =
        Rekey::new(record(twin.reference(), "c0", "tg_twin", "tg_twin")).expect("shape");
    let r = refused_with(
        Rekeyer::new(vec![twin_record.clone()], &keys)
            .expect("valid")
            .read(std::slice::from_ref(&twin)),
        Rule::Rekey,
        "2 claims",
        "twin",
    );
    log("two-compiled-claims", &r, twin_record.to_text().as_bytes());
    // A pack ref with a malformed rev is not a record field; an image no record maps to does not invert.
    let bad_rev = UpstreamPackRef::of("dca8bbb", twin.compiled());
    let r = refused_with(
        bad_rev.to_record(),
        Rule::Rekey,
        "is not 40 lowercase hex digits",
        "short rev",
    );
    log("malformed-rev", &r, bad_rev.frankensim_rev().as_bytes());
    let rekeyer = Rekeyer::new(honest.clone(), &keys).expect("valid");
    let stray = Image {
        target_key: LEGACY_TG.to_owned(),
        added_axes: Vec::new(),
        source_label: None,
    };
    assert!(rekeyer.invert(&stray).is_none());
    let r = refused_with(
        rekeyer.inverse_row(&stray, &packs),
        Rule::Rekey,
        "no record maps",
        "stray image",
    );
    log("stray-image", &r, format!("{stray:?}").as_bytes());
    let r = refused_with(
        rekeyer.inverse_row(&Image::of(&honest[0]), &[]),
        Rule::Rekey,
        "was not read",
        "inverse without pack",
    );
    log("inverse-unread-pack", &r, honest[0].to_text().as_bytes());
    // An invalid record (anchor on the legacy key) never applies.
    let mut anchored = honest[2].to_fields();
    anchored.anchor_eligible = true;
    let anchored = Rekey::new(anchored).expect("shape");
    let r = refused_with(
        Rekeyer::new(vec![anchored.clone()], &keys),
        Rule::Rekey,
        "anchor",
        "anchor",
    );
    log("anchor", &r, anchored.to_text().as_bytes());
    // Honest control: the five records read.
    assert_eq!(rekeyer.read(&packs).expect("honest").claims().len(), 5);
    support::emit("bd055_04_planted.jsonl", &lines);
}

/// `(name, lower, upper, caveat)`.
type OracleAxis = (String, u8, u8, Option<String>);
/// `(target key, sorted axes, source label)`.
type OracleImage = (String, Vec<OracleAxis>, Option<String>);

/// The image of a record, computed by the test independently of the crate.
fn oracle_image(r: &Rekey) -> OracleImage {
    let mut axes: Vec<OracleAxis> = r
        .added_axes()
        .iter()
        .map(|a| {
            (
                a.name().to_owned(),
                a.bounds().0,
                a.bounds().1,
                a.caveat().map(str::to_owned),
            )
        })
        .collect();
    axes.sort();
    (
        r.target_key().to_owned(),
        axes,
        r.source_label().map(str::to_owned),
    )
}

const PROPERTY_POOL: [&str; 6] = [
    "glass_transition_temperature",
    "tg_onset_value",
    "softening_point",
    "glass_transition_temperature_about",
    "violin_rosin_glass_transition_temperature",
    "resin_tg",
];

const AXIS_POOL: [&str; 3] = [
    "heating_rate_known",
    "dsc_convention_known",
    "test_method_known",
];

/// One seeded case: 1–3 synthetic packs of 1–5 distinct-key scalars, and a record on each row with probability 3/4.
fn random_case(rng: &mut Rng, keys: &KeyRegistry) -> (Vec<SourcePack>, Vec<Rekey>) {
    let mut packs = Vec::new();
    for p in 0..1 + rng.below(3) {
        let mut pool: Vec<&str> = PROPERTY_POOL.to_vec();
        rng.shuffle(&mut pool);
        let n = 1 + rng.index(5);
        let scalars: Vec<Scalar> = pool[..n]
            .iter()
            .map(|k| Scalar::new(k, &format!("{}", 250 + rng.below(200)), "K"))
            .collect();
        let files: TsvFiles = tsv(
            &format!("fchem-synthetic-p{p}"),
            "BD-055.04 synthetic",
            "CC-BY-4.0",
            &scalars,
        );
        packs.push(SourcePack::from_tsv(FRANKENSIM_REV, files).expect("synthetic pack reads"));
    }
    let targets: Vec<(&str, MethodFamily)> =
        keys.entries().map(|k| (k.name(), k.method())).collect();
    let mut records = Vec::new();
    for pack in &packs {
        for row in pack.rows() {
            if !rng.chance(75) {
                continue;
            }
            let (target, method) = targets[rng.index(targets.len())];
            let family = if method == MethodFamily::Unstated {
                MethodFamily::ALL[rng.index(5)]
            } else {
                method
            };
            let mut axes: Vec<AddedAxis> = AXIS_POOL
                .iter()
                .filter(|_| rng.chance(50))
                .map(|a| AddedAxis::unknown(a).expect("axis"))
                .collect();
            if axes.is_empty() {
                axes.push(AddedAxis::unknown(AXIS_POOL[rng.index(3)]).expect("axis"));
            }
            if rng.chance(20) {
                axes.push(AddedAxis::approximate("source_rounded").expect("axis"));
            }
            records.push(
                Rekey::new(RekeyFields {
                    pack: pack.reference().to_record().expect("pack"),
                    claim_id: row.claim_id().to_owned(),
                    source_key: row.key().to_owned(),
                    compiled_key: pack.compiled_key(row.key()),
                    target_key: target.to_owned(),
                    method_family: family,
                    added_axes: axes,
                    source_label: rng.chance(50).then(|| row.key().to_owned()),
                    anchor_eligible: false,
                })
                .expect("generated record"),
            );
        }
    }
    (packs, records)
}

/// Injectivity and idempotence over one record set (the generator's or the five), returning the case's verdict:
/// `Ok(true)` injective and lossless, `Ok(false)` refused as non-injective, as the oracle predicts.
fn check_set(packs: &[SourcePack], records: Vec<Rekey>, keys: &KeyRegistry, case: &str) -> bool {
    let mut images = BTreeMap::new();
    let mut collision = None;
    for r in &records {
        if let Some(other) = images.insert(oracle_image(r), r.claim_id().to_owned()) {
            collision = Some((other, r.claim_id().to_owned()));
        }
    }
    let before: Vec<Vec<u8>> = packs.iter().map(|p| p.source_bytes().to_vec()).collect();
    let rekeyer = match Rekeyer::new(records.clone(), keys) {
        Err(e) => {
            assert!(
                collision.is_some() && e.rule == Rule::Rekey && e.reason.contains("not injective"),
                "{case}: refused, but the oracle finds the map injective: {e}"
            );
            return false;
        }
        Ok(r) => {
            assert!(
                collision.is_none(),
                "{case}: accepted a map with colliding rows {collision:?}"
            );
            r
        }
    };
    let view = rekeyer
        .read(packs)
        .unwrap_or_else(|e| panic!("{case}: {e}"));
    assert_eq!(
        view.claims().len(),
        records.len(),
        "{case}: every record re-keys its row"
    );
    assert_eq!(view.anchors_created(), 0, "{case}");
    for claim in view.claims() {
        let (pre, back) = rekeyer
            .inverse_row(&claim.image(), packs)
            .unwrap_or_else(|e| panic!("{case}: {e}"));
        assert_eq!(pre.claim_id, claim.claim_id(), "{case}");
        let pack = packs
            .iter()
            .find(|p| p.reference() == &pre.pack)
            .expect("pack");
        assert_eq!(
            back.lines(),
            &scan_row(pack.source_bytes(), &pre.claim_id)[..],
            "{case}: inverse bytes of {}",
            pre.claim_id
        );
    }
    // Idempotence over every row of every pack, named or not.
    let rows: Vec<KeyedRow> = packs
        .iter()
        .flat_map(|p| p.rows().iter().map(|r| KeyedRow::source(p.reference(), r)))
        .collect();
    let once = rekeyer.apply_rows(&rows);
    let twice = rekeyer.apply_rows(&once);
    assert_eq!(
        once, twice,
        "{case}: re-applying the re-key changed its output"
    );
    let named: BTreeSet<(String, String)> = records
        .iter()
        .map(|r| (r.pack().pack_id().to_owned(), r.claim_id().to_owned()))
        .collect();
    for (src, out) in rows.iter().zip(&once) {
        if named.contains(&(src.pack.pack_id().to_owned(), src.claim_id.clone())) {
            let r = rekeyer
                .lookup(&src.pack, &src.claim_id, &src.key)
                .expect("named");
            assert_eq!(
                (&out.key, &out.axes[..], out.source_label.as_deref()),
                (&r.target_key().to_owned(), r.added_axes(), r.source_label()),
                "{case}"
            );
        } else {
            assert_eq!(src, out, "{case}: an unnamed row changed");
        }
    }
    let after: Vec<Vec<u8>> = packs.iter().map(|p| p.source_bytes().to_vec()).collect();
    assert_eq!(before, after, "{case}: source bytes changed");
    true
}

#[test]
fn rekey_property_injectivity_idempotence_and_unchanged_source_over_seeded_record_sets() {
    let started = Instant::now();
    let keys = KeyRegistry::tg();
    let packs = seed_packs();
    let five = committed_records(&packs);
    assert!(
        check_set(&packs, five, &keys, "the five records"),
        "the five records are injective"
    );
    let master = master_seed(0x0055_0004);
    let (mut injective, mut collided) = (0u64, 0u64);
    for case in 0..RECORD_SETS {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let (packs, records) = random_case(&mut rng, &keys);
        if check_set(&packs, records, &keys, &format!("seed {seed}")) {
            injective += 1;
        } else {
            collided += 1;
        }
    }
    assert!(
        injective > 0 && collided > 0,
        "both branches drawn: {injective} injective, {collided} collided"
    );
    let render = line("rekey/apply/property", started)
        .seed(master)
        .extra("record_sets", RECORD_SETS.to_string())
        .extra("injective", injective.to_string())
        .extra("refused_non_injective", collided.to_string())
        .render();
    support::emit("bd055_04_property.jsonl", &[render]);
}

#[test]
fn rekey_unit_built_no_laundering_checks_refuse_every_offer_of_the_view_as_a_pack() {
    let started = Instant::now();
    let keys = KeyRegistry::tg();
    let packs = seed_packs();
    let view = Rekeyer::new(committed_records(&packs), &keys)
        .expect("valid")
        .read(&packs)
        .expect("reads");
    let fs = rekey_oracle::frankensim();
    let ws = workspace();
    let id = ROWS[0].pack_id;
    let targets = [
        ("chemdb", ws.join("data/chemdb").join(id)),
        ("chemdb-models", ws.join("data/chemdb/models").join(id)),
        (
            "chemdb-sharealike",
            ws.join("data/chemdb/sharealike").join(id),
        ),
        ("frankensim", fs.join(SEED_DIR).join(id)),
        (
            "cache",
            ws.join("cache/upstream").join(FRANKENSIM_REV).join(id),
        ),
    ];
    let roles = [
        PackRole::Observation,
        PackRole::Reference,
        PackRole::CalibratedModel,
    ];
    let origins = [
        ("computed", computed(1)),
        ("calibrated", calibrated(2)),
        ("measured", measured(3)),
    ];
    let mut lines = Vec::new();
    let mut offers = 0;
    for (place, target) in &targets {
        for role in roles {
            for (class, origin) in &origins {
                // The oracle: the first of NL-03, INV-DATA-05, NL-01, NL-02 that the offer breaks.
                let expected = match (*place, role, *class) {
                    ("frankensim", ..) => Rule::FrankensimTree,
                    ("chemdb" | "chemdb-models" | "chemdb-sharealike", ..) => Rule::ChemdbCopy,
                    (_, PackRole::CalibratedModel, "calibrated") => Rule::PackId,
                    (_, PackRole::CalibratedModel, _) => Rule::RoleDestination,
                    (_, _, "measured") => Rule::PackId,
                    _ => Rule::RoleDestination,
                };
                let refusal = view
                    .check_offer(role, origin, target)
                    .err()
                    .unwrap_or_else(|| panic!("offer {place}/{}/{class} passed", role.as_str()));
                assert_eq!(
                    refusal.rule,
                    expected,
                    "offer {place}/{}/{class}: {refusal}",
                    role.as_str()
                );
                offers += 1;
                lines.push(
                    line(
                        &format!("rekey/lint/{place}/{}/{class}", role.as_str()),
                        started,
                    )
                    .input(
                        "records",
                        b3(format!(
                            "{:?}",
                            view.claims()
                                .iter()
                                .map(|c| c.record().id().display())
                                .collect::<Vec<_>>()
                        )
                        .as_bytes()),
                    )
                    .refused(&refusal)
                    .render(),
                );
            }
        }
    }
    assert_eq!(offers, 45);
    // A full emit of a re-keyed pack's material as an observation, under a fresh fchem id, with a model origin: NL-01.
    let files = material_tsv::read_dir(&fs.join(SEED_DIR).join(id)).expect("pinned files");
    let mut material = material_tsv::read(&files).expect("reads");
    material.header.pack_id = "fchem-glass-rekey-duran".to_owned();
    let attempt = request(
        "fchem-glass-rekey-duran",
        material,
        computed(4),
        LicenseTier::OpenRedistributable,
    );
    let refusal = emit(&attempt).expect_err("a re-keyed pack emitted as an observation");
    assert_eq!(
        refusal.code(),
        Some("FCHEM-DATA-ROLE-DESTINATION"),
        "{refusal}"
    );
    lines.push(
        line("rekey/lint/emit-observation", started)
            .input("source", b3(&pack_file(id, "properties.tsv")))
            .refused(&refusal)
            .render(),
    );
    // The upstream files placed in a corpus partition are not a pack. The corpus scan refuses them on layout (no
    // COMPOSITE) before it reads any part, so it never reaches a sidecar check; NL-08 itself is shown by the BD-053
    // harness, whose NL-08 check finds no fchem.sidecar.v1 on the same directory.
    let corpus = scratch("rekey-nl08").join("data/chemdb");
    let dir = corpus.join("fchem-glass-rekey-duran");
    std::fs::create_dir_all(&dir).expect("mkdir");
    for (name, bytes) in &files.files {
        std::fs::write(dir.join(name), bytes).expect("write");
    }
    let refusal = SealedCorpus::scan(&corpus, Partition::Root)
        .expect_err("sidecar-less upstream files scanned as a pack");
    assert_eq!(refusal.rule, Rule::CorpusLayout, "{refusal}");
    assert!(refusal.reason.contains("has no COMPOSITE"), "{refusal}");
    lines.push(
        line("rekey/lint/corpus-scan", started)
            .input("source", b3(&pack_file(id, "properties.tsv")))
            .refused(&refusal)
            .extra("rule", json_str(refusal.rule.name()))
            .render(),
    );
    let subject = Subject::from_dir(&dir)
        .expect("reads the directory")
        .with_target(dir.clone());
    let report = Registry::standard().run(&subject);
    let nl08 = report
        .for_rule(RuleId::Nl08)
        .find(|f| f.defect == Defect::SidecarMissing)
        .unwrap_or_else(|| panic!("NL-08 found no missing sidecar: {report:?}"));
    assert_eq!(nl08.refusal.rule, Rule::Sidecar, "{}", nl08.refusal);
    lines.push(
        line("rekey/lint/nl-08", started)
            .input("source", b3(&pack_file(id, "properties.tsv")))
            .refused(&nl08.refusal)
            .extra("rule", json_str(nl08.refusal.rule.name()))
            .extra("defect", json_str(nl08.defect.as_str()))
            .render(),
    );
    // Honest controls: each check passes where it should. A synthetic view whose upstream id is an fchem id, offered with
    // a Measured origin outside every corpus partition, passes (no observation row: nothing outside data/chemdb is
    // sealed); the same offer in data/chemdb refuses INV-DATA-05.
    let synthetic = SourcePack::from_tsv(
        FRANKENSIM_REV,
        tsv(
            "fchem-synthetic-honest",
            "BD-055.04 honest control",
            "CC-BY-4.0",
            &[Scalar::new("resin_tg", "320", "K")],
        ),
    )
    .expect("reads");
    let honest_view = Rekeyer::new(
        vec![
            Rekey::new(record(synthetic.reference(), "c0", "resin_tg", "resin_tg")).expect("shape"),
        ],
        &keys,
    )
    .expect("valid")
    .read(std::slice::from_ref(&synthetic))
    .expect("reads");
    let outside = ws
        .join("cache/upstream")
        .join(FRANKENSIM_REV)
        .join("fchem-synthetic-honest");
    honest_view
        .check_offer(PackRole::Observation, &measured(5), &outside)
        .expect("every built check passes outside the corpus");
    assert_eq!(
        honest_view
            .check_offer(
                PackRole::Observation,
                &measured(5),
                &ws.join("data/chemdb/fchem-synthetic-honest")
            )
            .expect_err("chemdb")
            .rule,
        Rule::ChemdbCopy
    );
    lines.push(
        line("rekey/lint/honest-control", started)
            .input("source", b3(synthetic.source_bytes()))
            .render(),
    );
    support::emit("bd055_04_lint.jsonl", &lines);
}
