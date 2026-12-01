//! BD-043.02: `StructureRef` over the five structure kinds (§30.2).
//!
//! Green proves: each kind builds from its source identity (a real `MoleculeId` from `fchem-molgraph` for Molecule and
//! for the `*`-site repeat-unit graph; the owners' full-width ids for Network, Formulation and ProcessRoute), carries the
//! source's 32-byte hash, has 32-byte record ids with display and pack-safe forms; one hash under the five kinds gives
//! five distinct refs; over seeded random source ids, encode -> decode -> encode is byte-identical for every kind.
//! Green does NOT prove: the owners' hashed contents for Network, Formulation or ProcessRoute (BD-038, BD-041), nor
//! that a repeat-unit graph is chemically a repeat unit (BD-038).

mod support;

use fchem_elements::codec;
use fchem_molgraph::{MoleculeId, read_smiles};
use fchem_registry::{
    FormulationId, NetworkModelId, ProcessRouteId, StructureKind, StructureRef, StructureTag,
};
use std::time::Instant;
use support::{LogLine, Rng, b3, case_seed, master_seed};

const BEAD: &str = "BD-043.02";
const CASES_PER_KIND: u64 = 1_000;

fn molecule(smiles: &str) -> MoleculeId {
    let molecule = read_smiles(smiles).unwrap_or_else(|r| panic!("{smiles}: {r:?}"));
    MoleculeId::of(&molecule).unwrap_or_else(|r| panic!("{smiles}: {r:?}"))
}

fn of_kind(kind: StructureKind, bytes: [u8; 32]) -> StructureRef {
    match kind {
        StructureKind::Molecule => StructureRef::molecule(&MoleculeId::from_full_bytes(bytes)),
        StructureKind::RepeatUnit => StructureRef::repeat_unit(&MoleculeId::from_full_bytes(bytes)),
        StructureKind::Network => StructureRef::network(&NetworkModelId::from_full_bytes(bytes)),
        StructureKind::Formulation => {
            StructureRef::formulation(&FormulationId::from_full_bytes(bytes))
        }
        StructureKind::ProcessRoute => {
            StructureRef::process_route(&ProcessRouteId::from_full_bytes(bytes))
        }
    }
}

#[test]
fn structure_ref_unit_one_per_kind_from_its_source_identity() {
    let ethanol = molecule("CCO");
    let ethylene_oxide_unit = molecule("*CCO*");
    let network = NetworkModelId::from_full_bytes(fs_blake3::hash_bytes(b"network-source").0);
    let formulation =
        FormulationId::from_full_bytes(fs_blake3::hash_bytes(b"formulation-source").0);
    let route = ProcessRouteId::from_full_bytes(fs_blake3::hash_bytes(b"route-source").0);
    let cases = [
        (
            StructureRef::molecule(&ethanol),
            StructureKind::Molecule,
            *ethanol.as_bytes(),
        ),
        (
            StructureRef::repeat_unit(&ethylene_oxide_unit),
            StructureKind::RepeatUnit,
            *ethylene_oxide_unit.as_bytes(),
        ),
        (
            StructureRef::network(&network),
            StructureKind::Network,
            *network.as_bytes(),
        ),
        (
            StructureRef::formulation(&formulation),
            StructureKind::Formulation,
            *formulation.as_bytes(),
        ),
        (
            StructureRef::process_route(&route),
            StructureKind::ProcessRoute,
            *route.as_bytes(),
        ),
    ];
    let mut lines = Vec::new();
    for (sref, kind, source) in cases {
        let started = Instant::now();
        assert_eq!(sref.kind(), kind);
        assert_eq!(
            sref.content_hash().0,
            source,
            "{kind}: the ref carries the source's full hash"
        );
        let id = sref.id();
        assert_eq!(id.as_bytes().len(), 32);
        assert_eq!(sref.display(), id.display());
        assert!(sref.display().starts_with("fchem:structure:") && sref.display().len() == 16 + 64);
        assert!(
            sref.pack_safe().starts_with("fchem.structure.") && sref.pack_safe().len() == 16 + 64
        );
        assert_eq!(
            fchem_elements::codec::Id::<StructureTag>::from_display(&sref.display()).ok(),
            Some(id)
        );
        assert_eq!(
            fchem_elements::codec::Id::<StructureTag>::from_pack_safe(&sref.pack_safe()).ok(),
            Some(id)
        );
        lines.push(
            LogLine::check(BEAD, format!("structure-ref/{kind}"), started)
                .input("source", b3(&source))
                .extra("structure_ref", support::json_str(&sref.display()))
                .render(),
        );
    }
    // A molecule and its `*`-site repeat unit are different structures.
    assert_ne!(ethanol, ethylene_oxide_unit);
    support::emit("bd-043-02-structure-ref-unit.jsonl", &lines);
}

#[test]
fn structure_ref_unit_equal_hashes_under_different_kinds_are_distinct() {
    let started = Instant::now();
    let bytes = [0x42u8; 32];
    let refs: Vec<StructureRef> = StructureKind::ALL
        .iter()
        .map(|k| of_kind(*k, bytes))
        .collect();
    for (i, a) in refs.iter().enumerate() {
        for (j, b) in refs.iter().enumerate() {
            assert_eq!(a == b, i == j, "{} vs {}", a.kind(), b.kind());
            assert_eq!(a.id() == b.id(), i == j, "{} vs {} ids", a.kind(), b.kind());
            assert_eq!(a.content_hash(), b.content_hash());
        }
    }
    let line = LogLine::check(BEAD, "structure-ref/kind-enters-equality", started)
        .input("source", b3(&bytes))
        .extra("kinds", "5".to_owned())
        .render();
    support::emit("bd-043-02-structure-ref-kinds.jsonl", &[line]);
}

#[test]
fn structure_ref_property_encode_decode_encode_for_every_kind() {
    let master = master_seed(0x5eed_0043_0002);
    let mut lines = Vec::new();
    for (k, kind) in StructureKind::ALL.into_iter().enumerate() {
        let started = Instant::now();
        let mut transcript = Vec::new();
        for index in 0..CASES_PER_KIND {
            let seed = case_seed(master, index | (k as u64) << 40);
            let source = Rng::new(seed).bytes32();
            let sref = of_kind(kind, source);
            let bytes = codec::encode(&sref);
            let decoded: StructureRef = codec::decode(&bytes).unwrap_or_else(|e| {
                panic!("seed {seed} kind {kind} source {source:02x?}: decode: {e}")
            });
            let again = codec::encode(&decoded);
            assert_eq!(
                again, bytes,
                "seed {seed} kind {kind} source {source:02x?}: encodings differ\n{bytes:02x?}\n{again:02x?}"
            );
            assert_eq!(decoded, sref, "seed {seed}");
            transcript.extend(bytes);
        }
        lines.push(
            LogLine::check(BEAD, format!("structure-ref/{kind}/property"), started)
                .input("seed", format!("seed:{master}"))
                .input("encodings", b3(&transcript))
                .extra("cases", CASES_PER_KIND.to_string())
                .render(),
        );
    }
    support::emit("bd-043-02-structure-ref-property.jsonl", &lines);
}
