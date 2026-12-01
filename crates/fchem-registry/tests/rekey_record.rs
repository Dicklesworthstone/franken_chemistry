//! BD-055.02: the `rekey.v1` record type, a content-addressed `data/chemreg` record owned by `fchem-registry`.
//!
//! Green proves: a record carries every §30.6 field (the `UpstreamPackRef` triple, the claim id, both key spellings,
//! the target key, a `method_family` of the five, the added `*_known` axes, the source label and `anchor_eligible`);
//! a text record missing any field, or with a `method_family` outside the five, is rejected, and so is canonical
//! bytes naming a sixth family; a target key outside the key registry is rejected; a record with both spellings, the
//! legacy target and `dma_convention_known [0,0]` validates; added axes must be spelled as §30.6 spells them; the
//! content address is stable across re-encodes; and over 1,000 seeded random valid records, encode → decode → encode
//! and text → parse → text are byte-identical and changing any one field changes the address.
//! Green does NOT prove: that a record matches any upstream pack (BD-055.04 binds records to the packs read), that
//! the five committed records are right (BD-055.03), or that BLAKE3 has no collisions.

mod support;

use fchem_elements::codec::{self, Encoder, Id};
use fchem_registry::record::rekey::{APPROXIMATE_AXIS, RekeyKind};
use fchem_registry::{
    AddedAxis, Error, KeyRegistry, LEGACY_TG, LEGACY_TG_COMPILED, MethodFamily, PackRef, Rekey,
    RekeyFields,
};
use std::time::Instant;
use support::{LogLine, Rng, b3, case_seed, json_str, master_seed};

const BEAD: &str = "BD-055.02";
const CASES: u64 = 1_000;
const REV: &str = "dca8bbb841e4f1303660983800cd6b8f6343fa16";

fn line(stage: &str, started: Instant) -> LogLine {
    LogLine::check(BEAD, format!("rekey/type/{stage}"), started)
}

/// The record shape of §30.6 row 2: both spellings, the legacy target, `method_family = dma`,
/// `dma_convention_known [0,0]`.
fn row_2_shape() -> RekeyFields {
    RekeyFields {
        pack: PackRef::new(REV, "henkel-loctite-ea9466-seven-day-film-2025", [7; 32])
            .expect("pack ref"),
        claim_id: "glass-transition".to_owned(),
        source_key: LEGACY_TG.to_owned(),
        compiled_key: LEGACY_TG_COMPILED.to_owned(),
        target_key: LEGACY_TG.to_owned(),
        method_family: MethodFamily::Dma,
        added_axes: vec![AddedAxis::unknown("dma_convention_known").expect("axis")],
        source_label: None,
        anchor_eligible: false,
    }
}

fn rejected<T: std::fmt::Debug>(result: Result<T, Error>, why: &str) {
    match result {
        Err(Error::Rejected { .. }) => {}
        other => panic!("{why}: expected a rejection, got {other:?}"),
    }
}

#[test]
fn rekey_unit_missing_field_is_refused_and_the_address_is_stable() {
    let started = Instant::now();
    let record = Rekey::new(row_2_shape()).expect("valid record");
    let text = record.to_text();
    // Text form: removing any one field line is a rejection naming it.
    let field_lines: Vec<&str> = text.lines().skip(1).collect();
    assert_eq!(field_lines.len(), 11, "every §30.6 field is a line");
    for drop in 0..field_lines.len() {
        let name = field_lines[drop].split('\t').next().expect("field name");
        let without: String = std::iter::once(text.lines().next().expect("schema"))
            .chain(
                field_lines
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| *i != drop)
                    .map(|(_, l)| *l),
            )
            .map(|l| format!("{l}\n"))
            .collect();
        match Rekey::parse_text(&without) {
            Err(Error::Rejected { reason }) => assert!(
                reason.contains("missing") || reason.contains(name),
                "dropping {name}: {reason}"
            ),
            other => panic!("dropping {name} was not rejected: {other:?}"),
        }
    }
    // An empty value is a missing field too.
    rejected(
        Rekey::parse_text(&text.replace("claim_id\tglass-transition", "claim_id\t")),
        "blank claim id",
    );
    rejected(
        Rekey::parse_text(&text.replace(
            "compiled_key\tglass-transition-temperature",
            "compiled_key\t",
        )),
        "blank compiled spelling",
    );
    // Canonical bytes: a truncated encoding refuses with the shared codec's code.
    let bytes = codec::encode(&record);
    let truncated = codec::decode::<Rekey>(&bytes[..bytes.len() - 1]);
    assert!(truncated.is_err(), "truncated bytes decoded");
    // The address is stable across re-encodes and the text round trip.
    let decoded: Rekey = codec::decode(&bytes).expect("decodes");
    assert_eq!(decoded, record);
    assert_eq!(codec::encode(&decoded), bytes);
    let reparsed = Rekey::parse_text(&text).expect("parses");
    assert_eq!(reparsed, record);
    assert_eq!(reparsed.id(), record.id());
    assert_eq!(Id::<RekeyKind>::of(&decoded), record.id());
    assert_eq!(
        record.file_name(),
        format!("{}.tsv", record.id().pack_safe())
    );
    // Non-canonical text is rejected, so one record has one file.
    rejected(Rekey::parse_text(&text.replace("\n", "\r\n")), "CRLF");
    rejected(
        Rekey::parse_text(text.trim_end_matches('\n')),
        "missing trailing newline",
    );
    let render = line("missing-field-and-address", started)
        .input("record", b3(&bytes))
        .extra("address", json_str(&record.id().display()))
        .render();
    support::emit("bd055_02_address.jsonl", &[render]);
}

#[test]
fn rekey_unit_unregistered_target_key_is_refused() {
    let started = Instant::now();
    let keys = KeyRegistry::tg();
    for target in [
        "tg_dsc_mid_point",
        "glass_transition_temp",
        LEGACY_TG_COMPILED,
    ] {
        let mut fields = row_2_shape();
        fields.target_key = target.to_owned();
        let record = Rekey::new(fields).expect("structurally valid");
        rejected(record.validate(&keys), target);
    }
    let render = line("unregistered-target", started)
        .input(
            "registry",
            b3(format!("{:?}", keys.entries().collect::<Vec<_>>()).as_bytes()),
        )
        .render();
    support::emit("bd055_02_target.jsonl", &[render]);
}

#[test]
fn rekey_unit_legacy_record_validates_and_a_sixth_method_family_is_refused() {
    let started = Instant::now();
    let keys = KeyRegistry::tg();
    let record = Rekey::new(row_2_shape()).expect("valid");
    assert_eq!(record.source_key(), LEGACY_TG);
    assert_eq!(record.compiled_key(), LEGACY_TG_COMPILED);
    assert_eq!(record.validate(&keys).expect("validates").name(), LEGACY_TG);
    // Text form with a family outside the five.
    for family in ["xrd", "DMA", "", "dma "] {
        rejected(
            Rekey::parse_text(
                &record
                    .to_text()
                    .replace("method_family\tdma", &format!("method_family\t{family}")),
            ),
            family,
        );
    }
    // Canonical bytes naming a sixth family: written field by field exactly as the codec would, but with "xrd".
    let mut encoder = Encoder::new();
    encoder.str_field("org.franken-chemistry.rekey.v1");
    encoder.str_field(REV);
    encoder.str_field("henkel-loctite-ea9466-seven-day-film-2025");
    let mut hash = Encoder::new();
    hash.raw(&[7; 32]);
    encoder.raw(&(32u64).to_le_bytes());
    encoder.raw(&hash.finish());
    for s in [
        "glass-transition",
        LEGACY_TG,
        LEGACY_TG_COMPILED,
        LEGACY_TG,
        "xrd",
    ] {
        encoder.str_field(s);
    }
    encoder.field(&record.added_axes().to_vec());
    encoder.field(&None::<String>);
    encoder.field(&false);
    let sixth = encoder.finish();
    let honest_bytes = codec::encode(&record);
    assert_eq!(
        sixth.len(),
        honest_bytes.len(),
        "the planted bytes differ from the honest ones only in the family"
    );
    let err = codec::decode::<Rekey>(&sixth).expect_err("a sixth family decoded");
    assert!(err.reason.contains("method_family"), "{}", err.reason);
    let honest_back: Rekey = codec::decode(&honest_bytes).expect("honest control decodes");
    assert_eq!(honest_back, record);
    // Added axes are spelled as §30.6 spells them.
    for (name, lo, hi, caveat) in [
        ("dma_convention_known", 1, 1, None),
        ("dma_convention", 0, 0, None),
        ("heating_rate_known", 0, 0, Some("why")),
        (APPROXIMATE_AXIS, 1, 1, None),
        (APPROXIMATE_AXIS, 0, 0, Some("source_rounded")),
        ("Heating_Rate_known", 0, 0, None),
    ] {
        rejected(AddedAxis::new(name, lo, hi, caveat), name);
    }
    assert!(AddedAxis::approximate("source_rounded").is_ok());
    // No added axis, or one named twice, is rejected.
    let mut none = row_2_shape();
    none.added_axes.clear();
    rejected(Rekey::new(none), "no added axis");
    let mut twice = row_2_shape();
    twice
        .added_axes
        .push(AddedAxis::unknown("dma_convention_known").expect("axis"));
    rejected(Rekey::new(twice), "axis twice");
    // anchor_eligible on the legacy key or a method-unstated row is rejected; a method key must match its family.
    let mut anchor = row_2_shape();
    anchor.anchor_eligible = true;
    rejected(
        Rekey::new(anchor).expect("shape").validate(&keys),
        "anchor on legacy",
    );
    let mut mismatch = row_2_shape();
    mismatch.target_key = "tg_dsc_midpoint".to_owned();
    rejected(
        Rekey::new(mismatch).expect("shape").validate(&keys),
        "dma row to a dsc key",
    );
    let render = line("legacy-validates-and-sixth-family", started)
        .input("record", b3(&honest_bytes))
        .input("planted", b3(&sixth))
        .render();
    support::emit("bd055_02_family.jsonl", &[render]);
}

const AXIS_POOL: [&str; 8] = [
    "heating_rate_known",
    "dsc_convention_known",
    "dma_convention_known",
    "test_method_known",
    "source_test_temperature_known",
    "cooling_rate_known",
    "frequency_known",
    "load_known",
];

/// One seeded valid record: random pack ref, claim id, spellings, any of the five families with a target that
/// accepts it, a random axis set, and `anchor_eligible` only where validation admits it.
fn random_record(rng: &mut Rng, keys: &KeyRegistry) -> Rekey {
    let mut rev = String::new();
    for _ in 0..40 {
        rev.push(char::from(b"0123456789abcdef"[rng.below(16) as usize]));
    }
    let pack = PackRef::new(&rev, &rng.ident(40), rng.bytes32()).expect("pack");
    let family = MethodFamily::ALL[rng.below(5) as usize];
    let targets: Vec<&str> = keys
        .entries()
        .filter(|k| k.method() == MethodFamily::Unstated || k.method() == family)
        .map(|k| k.name())
        .collect();
    let target = targets[rng.below(targets.len() as u64) as usize].to_owned();
    let mut axes = Vec::new();
    for axis in AXIS_POOL {
        if rng.below(3) == 0 {
            axes.push(AddedAxis::unknown(axis).expect("axis"));
        }
    }
    if axes.is_empty() || rng.below(4) == 0 {
        axes.push(AddedAxis::approximate(&rng.ident(12)).expect("approx"));
    }
    let source = rng.ident(30);
    let compiled = if rng.below(2) == 0 {
        source.replace('_', "-")
    } else {
        source.clone()
    };
    let anchor_eligible = target == "tg_dsc_midpoint" && rng.below(2) == 0;
    let record = Rekey::new(RekeyFields {
        pack,
        claim_id: rng.ident(30),
        source_key: source.clone(),
        compiled_key: compiled,
        target_key: target,
        method_family: family,
        added_axes: axes,
        source_label: (rng.below(2) == 0).then_some(source),
        anchor_eligible,
    })
    .expect("generated record is structurally valid");
    record.validate(keys).expect("generated record validates");
    record
}

#[test]
fn rekey_property_encode_decode_encode_is_byte_identical() {
    let started = Instant::now();
    let keys = KeyRegistry::tg();
    let master = master_seed(0x0055_0002);
    let mut families = [0u64; 5];
    for case in 0..CASES {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let record = random_record(&mut rng, &keys);
        let bytes = codec::encode(&record);
        let back: Rekey = codec::decode(&bytes)
            .unwrap_or_else(|e| panic!("seed {seed}: {e}\n{}", record.to_text()));
        assert_eq!(
            codec::encode(&back),
            bytes,
            "seed {seed}: encode -> decode -> encode differs\n{}",
            record.to_text()
        );
        let text = record.to_text();
        let parsed =
            Rekey::parse_text(&text).unwrap_or_else(|e| panic!("seed {seed}: {e:?}\n{text}"));
        assert_eq!(parsed.to_text(), text, "seed {seed}: text round trip");
        assert_eq!(parsed.id(), record.id(), "seed {seed}: address");
        // Field sensitivity: flipping anchor_eligible where it stays structurally valid changes the address.
        let mut flipped = record.to_fields();
        flipped.anchor_eligible = !flipped.anchor_eligible;
        assert_ne!(
            Rekey::new(flipped).expect("shape").id(),
            record.id(),
            "seed {seed}: anchor_eligible not in the address"
        );
        let mut relabelled = record.to_fields();
        relabelled.claim_id.push('x');
        assert_ne!(
            Rekey::new(relabelled).expect("shape").id(),
            record.id(),
            "seed {seed}: claim id not in the address"
        );
        families[MethodFamily::ALL
            .iter()
            .position(|f| *f == record.method_family())
            .expect("one of five")] += 1;
    }
    assert!(
        families.iter().all(|n| *n > 0),
        "every family drawn: {families:?}"
    );
    let render = line("property/round-trip", started)
        .input("seed", format!("seed:{master}"))
        .extra("cases", CASES.to_string())
        .extra("families", format!("{families:?}"))
        .render();
    support::emit("bd055_02_property.jsonl", &[render]);
}
