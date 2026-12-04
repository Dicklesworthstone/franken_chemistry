//! BD-552.05 / G-ID-90(a) polymer arm: microstructure identity without inference or historical rekeying.

mod support;

use fchem_elements::Rational;
use fchem_elements::codec::{self, Canonical, Id};
use fchem_molgraph::Molecule;
use fchem_polymer::{
    Architecture, BranchLengthDistribution, BranchLengths, DyadFractions, EndGroup, EndGroups,
    Microstructure, PolymerSpec, PolymerSpecContent, RepeatUnit, SequenceArchitecture, SiteType,
    TacticityCorrelations, TriadFractions,
};
use std::time::Instant;
use support::{Log, Rng, end, master_seed, mwd, peo, q, unit};

fn copolymer() -> PolymerSpec {
    PolymerSpec::new(
        vec![
            unit("*CCO*", &[SiteType::Lt, SiteType::Gt]),
            unit("*CC(C)O*", &[SiteType::Lt, SiteType::Gt]),
        ],
        Architecture::Branched,
        EndGroups::Stated(vec![end("*[H]", SiteType::Lt), end("*O", SiteType::Gt)]),
        mwd("2000", "2500"),
    )
    .unwrap()
}

fn branch_lengths(first: u32, second: u32, fraction: Rational) -> BranchLengths {
    BranchLengths::NumberFractions(
        BranchLengthDistribution::new([
            (first, fraction),
            (second, Rational::ONE.checked_sub(fraction).unwrap()),
        ])
        .unwrap(),
    )
}

fn hex_bytes(text: &str) -> Vec<u8> {
    assert_eq!(text.len() % 2, 0);
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn historical_v1_fixture_retains_original_bytes_and_identity() {
    // Frozen from the original v1 layout at 8c41307: one synthetic key [0x11; 32], linear, unstated ends,
    // number-basis Schulz-Zimm, exact Mn=2000 and Mw=2200 g/mol. No candidate encoder generated these bytes.
    let bytes = hex_bytes(concat!(
        "20000000000000006f72672e6672616e6b656e2d6368656d69737472792e706f6c796d65722e7631",
        "30000000000000000100000000000000200000000000000011111111111111111111111111111111",
        "11111111111111111111111111111111010000000000000001010000000000000000050000000000",
        "0000672f6d6f6c010000000000000001010000000000000001010000000000000002010000000000",
        "0000010100000000000000012000000000000000d007000000000000000000000000000001000000",
        "00000000000000000000000001000000000000000120000000000000009808000000000000000000",
        "000000000001000000000000000000000000000000"
    ));
    let record: PolymerSpecContent = codec::decode(&bytes).unwrap();
    assert_eq!(record.schema_version(), 1);
    assert!(record.microstructure().is_unknown());
    assert_eq!(record.repeat_units(), &[[0x11; 32]]);
    assert_eq!(record.mwd().mn().lo(), q("2000"));
    assert_eq!(codec::encode(&record), bytes);
    // Historical domain and original framed fields, rather than a candidate's selected version.
    let expected = fs_blake3::hash_domain("org.franken-chemistry.polymer.v1", &bytes[40..]);
    assert_eq!(record.id(), Id::from_full_bytes(expected.0));
}

#[test]
fn legacy_constructor_and_explicit_unknowns_keep_v1_identity() {
    let legacy = peo();
    assert_eq!(legacy.microstructure(), &Microstructure::default());
    let declared_unknown = legacy
        .clone()
        .with_microstructure(Microstructure::default())
        .unwrap();
    assert_eq!(declared_unknown.id(), legacy.id());
    assert_eq!(
        codec::encode(&declared_unknown.content()),
        codec::encode(&legacy.content())
    );
    let known_unbranched = legacy
        .clone()
        .with_microstructure(Microstructure {
            branch_lengths: BranchLengths::NoBranches,
            ..Microstructure::default()
        })
        .unwrap();
    assert_ne!(known_unbranched.id(), legacy.id());
    assert_eq!(known_unbranched.content().schema_version(), 2);
    assert_eq!(known_unbranched.content().id(), known_unbranched.id());
    assert_eq!(
        known_unbranched
            .with_microstructure(Microstructure::default())
            .unwrap()
            .id(),
        legacy.id()
    );
}

#[test]
fn block_and_alternating_do_not_collapse_at_equal_units_and_moments() {
    let started = Instant::now();
    let base = copolymer();
    let block = base
        .clone()
        .with_microstructure(Microstructure {
            sequence: SequenceArchitecture::Block,
            ..Microstructure::default()
        })
        .unwrap();
    let alternating = base
        .clone()
        .with_microstructure(Microstructure {
            sequence: SequenceArchitecture::Alternating,
            ..Microstructure::default()
        })
        .unwrap();
    assert_eq!(block.repeat_units(), alternating.repeat_units());
    assert_eq!(block.mwd(), alternating.mwd());
    assert_eq!(block.architecture(), alternating.architecture());
    assert_ne!(block.id(), alternating.id());
    assert_ne!(block.id(), base.id());
    assert_eq!(block.id().kind(), "polymer");
    // The G-ID-90(a) plant discards the sequence before hashing: its two answers are equal and fail the oracle.
    let planted_block = block
        .clone()
        .with_microstructure(Microstructure::default())
        .unwrap()
        .id();
    let planted_alternating = alternating
        .with_microstructure(Microstructure::default())
        .unwrap()
        .id();
    assert_eq!(planted_block, planted_alternating);
    let mut log = Log::new("bd552_05_sequence.jsonl", "BD-552.05");
    log.case(
        "polymer-spec/sequence",
        &base.id().display(),
        true,
        None,
        "block and alternating retain distinct IDs; planted dropped-sequence IDs collide",
        started,
    );
    log.emit();
}

#[test]
fn triad_correlations_do_not_collapse_to_the_same_dyad_average() {
    let base = copolymer();
    // Both triad populations have meso marginal 1/2, but different adjacent-dyad correlations.
    let types = [
        TacticityCorrelations::Unknown,
        TacticityCorrelations::Dyads(DyadFractions::new(q("1/2"), q("1/2")).unwrap()),
        TacticityCorrelations::Triads(TriadFractions::new(q("1/2"), q("0"), q("1/2")).unwrap()),
        TacticityCorrelations::Triads(TriadFractions::new(q("0"), q("1"), q("0")).unwrap()),
    ];
    let mut ids = std::collections::BTreeSet::new();
    for tacticity in types {
        let spec = base
            .clone()
            .with_microstructure(Microstructure {
                tacticity,
                ..Microstructure::default()
            })
            .unwrap();
        assert!(ids.insert(spec.id()));
        let back: PolymerSpecContent = codec::decode(&codec::encode(&spec.content())).unwrap();
        assert_eq!(back.microstructure().tacticity, tacticity);
    }
}

#[test]
fn malformed_statistics_and_conflicting_topology_refuse() {
    for (m, r) in [("-1", "2"), ("0", "0"), ("1/2", "1/3"), ("1", "1")] {
        assert!(DyadFractions::new(q(m), q(r)).is_err());
    }
    assert!(TriadFractions::new(q("1/4"), q("1/4"), q("1/4")).is_err());
    assert!(TriadFractions::new(q("-1"), q("1"), q("1")).is_err());
    assert!(BranchLengthDistribution::new([]).is_err());
    assert!(BranchLengthDistribution::new([(0, q("1"))]).is_err());
    assert!(BranchLengthDistribution::new([(1, q("0")), (2, q("1"))]).is_err());
    assert!(BranchLengthDistribution::new([(1, q("1/2")), (1, q("1/2"))]).is_err());
    assert!(BranchLengthDistribution::new([(1, q("1/2")), (2, q("1/3"))]).is_err());
    assert!(
        peo()
            .with_microstructure(Microstructure {
                branch_lengths: branch_lengths(1, 2, q("1/2")),
                ..Microstructure::default()
            })
            .is_err()
    );
    assert!(
        copolymer()
            .with_microstructure(Microstructure {
                branch_lengths: BranchLengths::NoBranches,
                ..Microstructure::default()
            })
            .is_err()
    );
}

#[test]
fn branch_histograms_have_one_ordered_encoding_and_keep_their_basis() {
    let a = BranchLengthDistribution::new([(3, q("1/4")), (8, q("3/4"))]).unwrap();
    let b = BranchLengthDistribution::new([(8, q("3/4")), (3, q("1/4"))]).unwrap();
    assert_eq!(a, b);
    assert_eq!(
        a.number_fractions().keys().copied().collect::<Vec<_>>(),
        [3, 8]
    );
    let make = |distribution| {
        copolymer()
            .with_microstructure(Microstructure {
                branch_lengths: BranchLengths::NumberFractions(distribution),
                ..Microstructure::default()
            })
            .unwrap()
    };
    let (a, b) = (make(a), make(b));
    assert_eq!(a.id(), b.id());
    let bytes = codec::encode(&a.content());
    assert_eq!(bytes, codec::encode(&b.content()));
    assert!(
        bytes
            .windows(b"number-fraction".len())
            .any(|w| w == b"number-fraction")
    );
    assert!(
        bytes
            .windows(b"repeat-units".len())
            .any(|w| w == b"repeat-units")
    );
}

#[test]
fn v2_decode_refuses_missing_fields_unknown_tags_and_redundant_unknowns() {
    let base = copolymer();
    let legacy = codec::encode(&base.content());
    let rich = base
        .with_microstructure(Microstructure {
            sequence: SequenceArchitecture::Block,
            ..Microstructure::default()
        })
        .unwrap();
    let bytes = codec::encode(&rich.content());
    let extension = legacy.len(); // v1 and v2 tags have the same framed length.
    let back: PolymerSpecContent = codec::decode(&bytes).unwrap();
    assert_eq!(back, rich.content());
    assert_eq!(codec::encode(&back), bytes);
    for end in 0..bytes.len() {
        assert!(
            codec::decode::<PolymerSpecContent>(&bytes[..end]).is_err(),
            "prefix {end}"
        );
    }
    for field in 0..3 {
        let mut malformed = bytes.clone();
        malformed[extension + field * 9 + 8] = 255;
        assert!(
            codec::decode::<PolymerSpecContent>(&malformed).is_err(),
            "field {field}"
        );
    }
    let mut redundant = bytes.clone();
    redundant[extension + 8] = 0;
    assert!(codec::decode::<PolymerSpecContent>(&redundant).is_err());
    let mut trailing = bytes;
    trailing.push(0);
    assert!(codec::decode::<PolymerSpecContent>(&trailing).is_err());
}

#[test]
fn seeded_declarations_are_sensitive_to_each_field_and_round_trip() {
    let seed = master_seed(0x5eed_0552_0005);
    let started = Instant::now();
    let mut rng = Rng::new(seed);
    let base = copolymer();
    let sequences = [
        SequenceArchitecture::Unknown,
        SequenceArchitecture::Block,
        SequenceArchitecture::Alternating,
        SequenceArchitecture::Gradient,
        SequenceArchitecture::Statistical,
    ];
    for case in 0..1_000 {
        let p = Rational::new((1 + rng.below(99)) as i128, 100).unwrap();
        let first = 1 + rng.below(40) as u32;
        let sequence_index = rng.below(sequences.len());
        let microstructure = Microstructure {
            sequence: sequences[sequence_index],
            tacticity: TacticityCorrelations::Dyads(
                DyadFractions::new(p, Rational::ONE.checked_sub(p).unwrap()).unwrap(),
            ),
            branch_lengths: branch_lengths(first, first + 3, p),
        };
        let spec = base
            .clone()
            .with_microstructure(microstructure.clone())
            .unwrap();
        let bytes = codec::encode(&spec.content());
        let back: PolymerSpecContent = codec::decode(&bytes).unwrap();
        assert_eq!(codec::encode(&back), bytes, "seed {seed}, case {case}");
        assert_eq!(back.id(), spec.id(), "seed {seed}, case {case}");
        assert_eq!(back.microstructure(), &microstructure);
        let mut variants = [
            microstructure.clone(),
            microstructure.clone(),
            microstructure,
        ];
        variants[0].sequence = sequences[(sequence_index + 1) % sequences.len()];
        variants[1].tacticity = TacticityCorrelations::Unknown;
        variants[2].branch_lengths = BranchLengths::Unknown;
        for changed in variants {
            assert_ne!(
                base.clone().with_microstructure(changed).unwrap().id(),
                spec.id(),
                "seed {seed}, case {case}"
            );
        }
    }
    let mut log = Log::new("bd552_05_properties.jsonl", "BD-552.05");
    log.property(
        "polymer-spec/field-sensitivity-and-roundtrip",
        seed,
        1_000,
        true,
        started,
    );
    log.emit();
}

#[test]
fn rich_identity_survives_atom_order_list_order_and_global_conjugation() {
    let seed = master_seed(0x5eed_0552_cafe);
    let started = Instant::now();
    let mut rng = Rng::new(seed);
    let microstructure = Microstructure {
        sequence: SequenceArchitecture::Gradient,
        tacticity: TacticityCorrelations::Triads(
            TriadFractions::new(q("1/4"), q("1/2"), q("1/4")).unwrap(),
        ),
        branch_lengths: branch_lengths(2, 10, q("1/3")),
    };
    let base = copolymer()
        .with_microstructure(microstructure.clone())
        .unwrap();
    for case in 0..1_000 {
        let conjugate = rng.below(2) == 1;
        let site_type = |kind: SiteType| if conjugate { kind.partner() } else { kind };
        let mut units = Vec::new();
        for original in base.repeat_units().iter().rev() {
            let perm = rng.permutation(original.molecule().graph().vertex_count());
            let molecule =
                Molecule::perceive(original.molecule().graph().relabeled(&perm).unwrap()).unwrap();
            let sites = original
                .sites()
                .iter()
                .map(|(&old, &kind)| (perm[old], site_type(kind)));
            units.push(RepeatUnit::new(molecule, sites).unwrap());
        }
        let EndGroups::Stated(groups) = base.end_groups() else {
            panic!("fixture end groups")
        };
        let ends = groups
            .iter()
            .rev()
            .map(|original| {
                let perm = rng.permutation(original.molecule().graph().vertex_count());
                let molecule =
                    Molecule::perceive(original.molecule().graph().relabeled(&perm).unwrap())
                        .unwrap();
                let (old, kind) = original.site();
                EndGroup::new(molecule, [(perm[old], site_type(kind))]).unwrap()
            })
            .collect();
        let moved = PolymerSpec::new(
            units,
            base.architecture().clone(),
            EndGroups::Stated(ends),
            base.mwd().clone(),
        )
        .unwrap()
        .with_microstructure(microstructure.clone())
        .unwrap();
        assert_eq!(moved.id(), base.id(), "seed {seed}, case {case}");
        assert_eq!(
            codec::encode(&moved.content()),
            codec::encode(&base.content())
        );
    }
    let mut log = Log::new("bd552_05_permutation.jsonl", "BD-552.05");
    log.property(
        "polymer-spec/permutation-and-conjugation",
        seed,
        1_000,
        true,
        started,
    );
    log.emit();
}
