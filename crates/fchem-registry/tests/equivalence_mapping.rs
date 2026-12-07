//! BD-552.02: attributed, canonical migration records and disjoint identity/authority boundaries.
mod support;

use fchem_elements::codec::{self, Canonical, Decoder, Encoder};
use fchem_registry::equivalence_mapping::{
    EquivalenceMapping, MAX_MAPPING_CLASSES_PER_SIDE, MappingVariant,
};
use fchem_registry::{
    EquivalenceClass, EquivalencePurpose, Normalization, NormalizationId, RecordStore,
};
use std::collections::BTreeMap;
use std::time::Instant;
use support::{LogLine, Rng, case_seed, master_seed};

fn normalizer(name: &str, version: u32) -> Normalization {
    Normalization::new(NormalizationId::new(name).unwrap(), version).unwrap()
}

fn class(version: u32, form: &[u8]) -> EquivalenceClass {
    EquivalenceClass::declared(
        normalizer("test.migration", version),
        EquivalencePurpose::ParentStructureRetrieval,
        form.to_vec(),
    )
    .unwrap()
}

fn mapping(
    variant: MappingVariant,
    old: Vec<EquivalenceClass>,
    new: Vec<EquivalenceClass>,
) -> EquivalenceMapping {
    EquivalenceMapping::new(
        variant,
        old,
        new,
        "author-a",
        "reviewer-b",
        "Correct the recorded normalizer relation.",
    )
    .unwrap()
}

fn raw_mapping(
    tag: u8,
    old: &[EquivalenceClass],
    new: &[EquivalenceClass],
    author: &str,
) -> Vec<u8> {
    let mut encoder = Encoder::new();
    encoder.str_field("org.franken-chemistry.equivmap.v1");
    encoder.field(&tag);
    encoder.canonical_seq(old);
    encoder.canonical_seq(new);
    encoder.str_field(author);
    encoder.str_field("reviewer-b");
    encoder.str_field("Recorded migration rationale.");
    encoder.finish()
}

#[test]
fn four_variants_round_trip_with_full_class_preimages_and_attribution() {
    let old = [class(1, b"a"), class(1, b"b")];
    let new = [class(2, b"a"), class(2, b"b")];
    for (variant, before, after) in [
        (
            MappingVariant::OneToOne,
            old[..1].to_vec(),
            new[..1].to_vec(),
        ),
        (MappingVariant::Split, old[..1].to_vec(), new.to_vec()),
        (MappingVariant::Merge, old.to_vec(), new[..1].to_vec()),
        (MappingVariant::Unresolved, old.to_vec(), new.to_vec()),
    ] {
        let migration = mapping(variant, before, after);
        assert_eq!(migration.variant(), variant);
        assert_eq!(
            migration.old_normalization(),
            &normalizer("test.migration", 1)
        );
        assert_eq!(
            migration.new_normalization(),
            &normalizer("test.migration", 2)
        );
        assert_eq!(
            migration.purpose(),
            &EquivalencePurpose::ParentStructureRetrieval
        );
        assert_eq!(migration.author(), "author-a");
        assert_eq!(migration.reviewer(), "reviewer-b");
        assert!(!migration.rationale().is_empty());
        assert!(migration.id().display().starts_with("fchem:equivmap:"));
        let encoded = codec::encode(&migration);
        let decoded: EquivalenceMapping = codec::decode(&encoded).unwrap();
        assert_eq!(decoded, migration);
        assert_eq!(codec::encode(&decoded), encoded);
        let mut store = RecordStore::new();
        store.insert(&migration).unwrap();
        assert_eq!(
            store.get::<EquivalenceMapping>(&migration.id()).unwrap(),
            Some(migration)
        );
    }
}

#[test]
fn missing_attribution_invalid_cardinality_and_mixed_contexts_refuse() {
    let old = class(1, b"a");
    let new = class(2, b"a");
    for (author, reviewer, rationale) in [
        ("", "r", "why"),
        ("a", "   ", "why"),
        ("a", "r", ""),
        ("a\n", "r", "why"),
    ] {
        assert!(
            EquivalenceMapping::new(
                MappingVariant::OneToOne,
                vec![old.clone()],
                vec![new.clone()],
                author,
                reviewer,
                rationale
            )
            .is_err()
        );
    }
    for (variant, before, after) in [
        (MappingVariant::OneToOne, vec![], vec![new.clone()]),
        (
            MappingVariant::OneToOne,
            vec![old.clone()],
            vec![new.clone(), class(2, b"b")],
        ),
        (MappingVariant::Split, vec![old.clone()], vec![new.clone()]),
        (MappingVariant::Merge, vec![old.clone()], vec![new.clone()]),
        (MappingVariant::Unresolved, vec![old.clone()], vec![]),
        (
            MappingVariant::Split,
            vec![old.clone()],
            vec![new.clone(), new.clone()],
        ),
        (
            MappingVariant::OneToOne,
            vec![old.clone()],
            vec![old.clone()],
        ),
        (
            MappingVariant::OneToOne,
            vec![old.clone()],
            vec![class(1, b"other")],
        ),
        (
            MappingVariant::Split,
            vec![old.clone()],
            vec![new.clone(), class(3, b"b")],
        ),
    ] {
        assert!(
            EquivalenceMapping::new(variant, before, after, "a", "r", "why").is_err(),
            "{variant:?}"
        );
    }
    let wrong_purpose = EquivalenceClass::declared(
        normalizer("test.migration", 2),
        EquivalencePurpose::TautomerFamilyRetrieval,
        b"a".to_vec(),
    )
    .unwrap();
    assert!(
        EquivalenceMapping::new(
            MappingVariant::OneToOne,
            vec![old],
            vec![wrong_purpose],
            "a",
            "r",
            "why"
        )
        .is_err()
    );
}

#[test]
fn every_context_and_attribution_field_affects_identity_without_rewriting_history() {
    let a = class(1, b"a");
    let b = class(2, b"a");
    let original = mapping(MappingVariant::OneToOne, vec![a.clone()], vec![b.clone()]);
    let encoded = codec::encode(&original);
    let mut store = RecordStore::new();
    store.insert(&a).unwrap();
    store.insert(&original).unwrap();
    for changed in [
        EquivalenceMapping::new(
            MappingVariant::OneToOne,
            vec![a.clone()],
            vec![b.clone()],
            "different-author",
            original.reviewer(),
            original.rationale(),
        )
        .unwrap(),
        EquivalenceMapping::new(
            MappingVariant::OneToOne,
            vec![a.clone()],
            vec![b.clone()],
            original.author(),
            "different-reviewer",
            original.rationale(),
        )
        .unwrap(),
        EquivalenceMapping::new(
            MappingVariant::OneToOne,
            vec![a.clone()],
            vec![b.clone()],
            original.author(),
            original.reviewer(),
            "Different rationale.",
        )
        .unwrap(),
        mapping(
            MappingVariant::OneToOne,
            vec![a.clone()],
            vec![class(3, b"a")],
        ),
        mapping(MappingVariant::Unresolved, vec![a.clone()], vec![b.clone()]),
        mapping(
            MappingVariant::OneToOne,
            vec![a.clone()],
            vec![class(2, b"other-form")],
        ),
    ] {
        assert_ne!(changed.id(), original.id());
        store.insert(&changed).unwrap();
        assert_eq!(store.encoding(&original.id()).unwrap(), encoded);
    }
    let changed_name = EquivalenceClass::declared(
        normalizer("other.normalizer", 2),
        EquivalencePurpose::ParentStructureRetrieval,
        b"a".to_vec(),
    )
    .unwrap();
    assert_ne!(
        mapping(MappingVariant::OneToOne, vec![a], vec![changed_name]).id(),
        original.id()
    );
    assert_eq!(
        store.get::<EquivalenceMapping>(&original.id()).unwrap(),
        Some(original)
    );
}

#[test]
fn decoder_rejects_noncanonical_sets_unknown_variant_and_missing_review_fields() {
    let old = vec![class(1, b"a")];
    let mut new = vec![class(2, b"a"), class(2, b"b")];
    new.sort_by_key(EquivalenceClass::id);
    assert!(codec::decode::<EquivalenceMapping>(&raw_mapping(2, &old, &new, "author")).is_ok());
    new.reverse();
    assert!(codec::decode::<EquivalenceMapping>(&raw_mapping(2, &old, &new, "author")).is_err());
    assert!(
        codec::decode::<EquivalenceMapping>(&raw_mapping(
            2,
            &old,
            &[new[0].clone(), new[0].clone()],
            "author"
        ))
        .is_err()
    );
    assert!(codec::decode::<EquivalenceMapping>(&raw_mapping(0, &old, &new, "author")).is_err());
    assert!(codec::decode::<EquivalenceMapping>(&raw_mapping(4, &old, &new, " ")).is_err());
    let valid = codec::encode(&mapping(MappingVariant::Split, old, new));
    for end in 0..valid.len() {
        assert!(
            codec::decode::<EquivalenceMapping>(&valid[..end]).is_err(),
            "truncation at {end}"
        );
    }
    let mut trailing = valid;
    trailing.push(0);
    assert!(codec::decode::<EquivalenceMapping>(&trailing).is_err());
}

#[test]
fn seeded_splits_are_order_invariant_and_never_alias_old_authority() {
    let started = Instant::now();
    let master = master_seed(0x0055_2002);
    for case in 0..1_000 {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let version = 1 + rng.below(1000) as u32;
        let old = class(version, &rng.bytes32());
        let mut next = Vec::new();
        for index in 0..2 + rng.below(5) {
            let mut form = rng.bytes32().to_vec();
            form.extend_from_slice(&index.to_le_bytes());
            next.push(class(version + 1, &form));
        }
        let migration = mapping(MappingVariant::Split, vec![old.clone()], next.clone());
        next.reverse();
        let reordered = mapping(MappingVariant::Split, vec![old.clone()], next);
        assert_eq!(migration.id(), reordered.id(), "seed {seed}");
        assert_eq!(
            codec::encode(&migration),
            codec::encode(&reordered),
            "seed {seed}"
        );
        assert_eq!(
            codec::decode::<EquivalenceMapping>(&codec::encode(&migration)).unwrap(),
            migration,
            "seed {seed}"
        );

        // Opaque handles live only in this fixture. The production mapping has no field or API carrying them.
        // Exact class-key lookup must never make a pre-split handle available under any successor identity.
        let authority = BTreeMap::from([(old.id(), rng.bytes32())]);
        assert!(
            migration.new_ids().all(|id| !authority.contains_key(&id)),
            "seed {seed}"
        );
        assert!(
            authority.contains_key(&old.id()),
            "the original historical authority record is untouched"
        );
        // PD-444 planted alias: retaining the old identity as a successor would carry this handle.
        assert!(
            !migration
                .new_ids()
                .chain([old.id()])
                .all(|id| !authority.contains_key(&id)),
            "seed {seed}"
        );
    }
    let log = LogLine::check(
        "BD-552.02",
        "mapping/split-canonical-and-authority-boundary",
        started,
    )
    .input("seed", format!("seed:{master}"))
    .extra("cases", "1000".into())
    .extra("master_seed", master.to_string())
    .render();
    support::emit("bd552-mapping-properties.jsonl", &[log]);
}

/// A fixture type with the same kind can demonstrate a planted drop of attribution from the hash.
struct DroppedAttribution(EquivalenceMapping);
impl Canonical for DroppedAttribution {
    type Kind = fchem_registry::equivalence_mapping::EquivalenceMappingKind;
    const VERSION: u32 = 1;
    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.canonical_seq(self.0.old_classes());
        encoder.canonical_seq(self.0.new_classes());
    }
    fn decode_fields(_: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Err(codec::malformed("planted fixture is not decodable"))
    }
}

#[test]
fn planted_omission_of_attribution_is_detectable() {
    let before = vec![class(1, b"a")];
    let after = vec![class(2, b"a")];
    let one = EquivalenceMapping::new(
        MappingVariant::OneToOne,
        before.clone(),
        after.clone(),
        "author",
        "reviewer-a",
        "reason",
    )
    .unwrap();
    let two = EquivalenceMapping::new(
        MappingVariant::OneToOne,
        before,
        after,
        "author",
        "reviewer-b",
        "reason",
    )
    .unwrap();
    assert_ne!(one.id(), two.id());
    assert_eq!(
        fchem_elements::codec::Id::of(&DroppedAttribution(one)),
        fchem_elements::codec::Id::of(&DroppedAttribution(two))
    );
}

#[test]
fn oversized_counts_refuse_before_allocating_or_decoding_candidate_classes() {
    let old = class(1, b"a");
    let next = class(2, b"b");
    assert!(
        EquivalenceMapping::new(
            MappingVariant::Split,
            vec![old],
            vec![next; MAX_MAPPING_CLASSES_PER_SIDE + 1],
            "author",
            "reviewer",
            "Bounded record.",
        )
        .is_err()
    );

    let mut encoder = Encoder::new();
    encoder.str_field("org.franken-chemistry.equivmap.v1");
    encoder.field(&4_u8);
    let count = (MAX_MAPPING_CLASSES_PER_SIDE + 1) as u64;
    // Supply enough bytes for count(8), but deliberately invalid nested data.
    // The record-count guard must run before any class is decoded or a class vector is allocated.
    encoder.raw(&(8 + 8 * count).to_le_bytes());
    encoder.raw(&count.to_le_bytes());
    encoder.raw(&vec![0; 8 * count as usize]);
    let error = codec::decode::<EquivalenceMapping>(&encoder.finish()).unwrap_err();
    assert!(error.reason.contains("class count"), "{error}");
}
