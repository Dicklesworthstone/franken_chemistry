//! BD-552.03: stable founder-only concepts, checked recipe migrations, and immutable historical bytes.
mod support;

use fchem_elements::Rational;
use fchem_elements::codec::{self, Canonical, Decoder, Encoder, Id};
use fchem_formulation::formulation::Role;
use fchem_formulation::recipe::{BasisDecl, FormulationSpec, Slot};
use fchem_molgraph::MoleculeId;
use fchem_polymer::PolymerSpecId;
use fchem_registry::equivalence_mapping::{
    EquivalenceMapping, EquivalenceMappingId, MappingVariant,
};
use fchem_registry::formulation_concept::{
    FormulationConcept, FormulationConceptKind, FormulationLineage, FormulationReencoding,
};
use fchem_registry::{
    EquivalenceClass, EquivalencePurpose, FormulationId, IngredientRef, Normalization,
    NormalizationId,
};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;
use support::{LogLine, Rng, case_seed, master_seed};

fn molecule(byte: u8) -> MoleculeId {
    MoleculeId::from_full_bytes([byte; 32])
}

fn recipe(ingredient: IngredientRef) -> FormulationSpec {
    let slots = BTreeMap::from([
        (
            "component".to_owned(),
            Slot::new(
                ingredient,
                Role::Polyol,
                Some("A".into()),
                Some("mix".into()),
            )
            .unwrap(),
        ),
        (
            "carrier".to_owned(),
            Slot::new(
                IngredientRef::Molecule(molecule(250)),
                Role::Polyol,
                Some("A".into()),
                Some("mix".into()),
            )
            .unwrap(),
        ),
    ]);
    let amounts = BTreeMap::from([
        ("component".to_owned(), Rational::new(100, 1).unwrap()),
        ("carrier".to_owned(), Rational::new(20, 1).unwrap()),
    ]);
    FormulationSpec::from_amounts(slots, amounts, BasisDecl::MassGrams).unwrap()
}

fn molecular_recipe(id: MoleculeId) -> FormulationSpec {
    recipe(IngredientRef::Molecule(id))
}

/// Synthetic archived class preimages stand in for MoleculeIds from different perception/canonicalizer versions.
/// This deliberately does not assert that the current graph adapter generated those arbitrary IDs.
fn archived_graph_class(version: u32, id: MoleculeId) -> EquivalenceClass {
    let mut encoder = Encoder::new();
    encoder.str_field("org.franken-chemistry.equiv.v1");
    encoder.field(
        &Normalization::new(
            NormalizationId::new("archived.graph-model").unwrap(),
            version,
        )
        .unwrap(),
    );
    encoder.field(&EquivalencePurpose::CanonicalGraphIdentity);
    encoder.raw(&32_u64.to_le_bytes());
    encoder.raw(id.as_bytes());
    codec::decode(&encoder.finish()).unwrap()
}

fn migration(version: u32, before: MoleculeId, after: MoleculeId) -> EquivalenceMapping {
    EquivalenceMapping::new(
        MappingVariant::OneToOne,
        vec![archived_graph_class(version, before)],
        vec![archived_graph_class(version + 1, after)],
        "migration-author",
        "migration-reviewer",
        "Re-encode the retained ingredient record under the upgraded graph model.",
    )
    .unwrap()
}

fn rejected_unchanged(
    lineage: &mut FormulationLineage,
    prior: &FormulationSpec,
    successor: &FormulationSpec,
    mapping: EquivalenceMappingId,
) {
    let seal = lineage.records().seal();
    let recipes = lineage.recipes().clone();
    let heads = lineage.heads().clone();
    let links = lineage.reencodings().to_vec();
    assert!(lineage.append(prior, successor, mapping).is_err());
    assert_eq!(lineage.records().seal(), seal);
    assert_eq!(lineage.recipes(), &recipes);
    assert_eq!(lineage.heads(), &heads);
    assert_eq!(lineage.reencodings(), links.as_slice());
}

#[test]
fn concept_hash_has_only_the_founder_under_the_pinned_domain() {
    let founder = FormulationId::from_full_bytes([0x11; 32]);
    let concept = FormulationConcept::new(founder);
    let domain = "org.franken-chemistry.formulation-concept.v1";
    // An independent pinned §30.1 preimage: 44-byte domain, then one framed 32-byte founder ID.
    let mut expected = 44_u64.to_le_bytes().to_vec();
    expected.extend_from_slice(domain.as_bytes());
    expected.extend_from_slice(&32_u64.to_le_bytes());
    expected.extend_from_slice(&[0x11; 32]);
    assert_eq!(codec::encode(&concept), expected);
    let mut fields = 32_u64.to_le_bytes().to_vec();
    fields.extend_from_slice(&[0x11; 32]);
    assert_eq!(
        concept.id().as_bytes(),
        &fs_blake3::hash_domain(domain, &fields).0
    );
    assert_eq!(
        codec::decode::<FormulationConcept>(&expected).unwrap(),
        concept
    );
    assert_ne!(
        concept.id(),
        FormulationConcept::new(FormulationId::from_full_bytes([0x12; 32])).id()
    );
}

#[test]
fn second_third_and_branched_reencodings_leave_every_old_identity_and_byte_unchanged() {
    let recipes = [1, 2, 3, 4].map(|byte| molecular_recipe(molecule(byte)));
    let mut lineage = FormulationLineage::new(&recipes[0]).unwrap();
    let concept = lineage.id();
    let founding_bytes = lineage
        .records()
        .encoding(&recipes[0].id())
        .unwrap()
        .to_vec();
    let concept_bytes = codec::encode(lineage.concept());
    let first_mapping = migration(1, molecule(1), molecule(2));
    let first_mapping_bytes = codec::encode(&first_mapping);
    let first_mapping_id = lineage.register_mapping(&first_mapping).unwrap();
    let first_link = lineage
        .append(&recipes[0], &recipes[1], first_mapping_id)
        .unwrap();
    let first_link_bytes = lineage.records().encoding(&first_link).unwrap().to_vec();
    let next_mapping = lineage
        .register_mapping(&migration(2, molecule(2), molecule(3)))
        .unwrap();
    lineage
        .append(&recipes[1], &recipes[2], next_mapping)
        .unwrap();
    let branch_mapping = lineage
        .register_mapping(&migration(1, molecule(1), molecule(4)))
        .unwrap();
    lineage
        .append(&recipes[0], &recipes[3], branch_mapping)
        .unwrap();

    assert_eq!(lineage.id(), concept);
    assert_eq!(lineage.concept().founder(), recipes[0].id());
    assert_eq!(codec::encode(lineage.concept()), concept_bytes);
    assert_eq!(
        lineage.records().encoding(&recipes[0].id()).unwrap(),
        founding_bytes
    );
    assert_eq!(
        lineage.records().encoding(&first_link).unwrap(),
        first_link_bytes
    );
    assert_eq!(
        lineage.records().encoding(&first_mapping_id).unwrap(),
        first_mapping_bytes
    );
    assert_eq!(
        lineage.heads(),
        &BTreeSet::from([recipes[2].id(), recipes[3].id()])
    );
    assert_eq!(lineage.reencodings().len(), 3);
    for recipe in &recipes {
        assert_eq!(lineage.recipe(recipe.id()).unwrap(), Some(recipe.content()));
        assert_eq!(lineage.specification(recipe.id()), Some(recipe));
        assert_eq!(
            lineage.records().encoding(&recipe.id()).unwrap(),
            codec::encode(recipe)
        );
    }
    let link: FormulationReencoding = lineage.records().get(&first_link).unwrap().unwrap();
    assert_eq!(link.concept(), concept);
    assert_eq!(link.prior(), recipes[0].id());
    assert_eq!(link.successor(), recipes[1].id());
    assert_eq!(link.mapping(), first_mapping_id);
    assert_eq!(link.id(), first_link);
    assert_eq!(
        codec::decode::<FormulationReencoding>(&first_link_bytes).unwrap(),
        link
    );
}

#[test]
fn unreachable_prior_duplicate_successor_cycle_and_missing_mapping_refuse_atomically() {
    let a = molecular_recipe(molecule(1));
    let b = molecular_recipe(molecule(2));
    let c = molecular_recipe(molecule(3));
    let mut lineage = FormulationLineage::new(&a).unwrap();
    let map = lineage
        .register_mapping(&migration(1, molecule(1), molecule(2)))
        .unwrap();
    rejected_unchanged(&mut lineage, &c, &b, map);
    rejected_unchanged(&mut lineage, &a, &a, map);
    rejected_unchanged(
        &mut lineage,
        &a,
        &b,
        EquivalenceMappingId::from_full_bytes([0x99; 32]),
    );
    lineage.append(&a, &b, map).unwrap();
    rejected_unchanged(&mut lineage, &a, &b, map);
    let backwards = lineage
        .register_mapping(&migration(2, molecule(2), molecule(1)))
        .unwrap();
    rejected_unchanged(&mut lineage, &b, &a, backwards);
    assert_eq!(lineage.recipe(c.id()).unwrap(), None);
    assert_eq!(lineage.specification(c.id()), None);
}

#[test]
fn split_merge_unresolved_and_retrieval_relations_never_authorize_recipe_reencoding() {
    let a = molecular_recipe(molecule(1));
    let b = molecular_recipe(molecule(2));
    let old = archived_graph_class(1, molecule(1));
    let new = archived_graph_class(2, molecule(2));
    let mut mappings = vec![
        EquivalenceMapping::new(
            MappingVariant::Split,
            vec![old.clone()],
            vec![new.clone(), archived_graph_class(2, molecule(3))],
            "a",
            "r",
            "Split ambiguity.",
        )
        .unwrap(),
        EquivalenceMapping::new(
            MappingVariant::Merge,
            vec![old.clone(), archived_graph_class(1, molecule(4))],
            vec![new.clone()],
            "a",
            "r",
            "Merge duplicate classes.",
        )
        .unwrap(),
        EquivalenceMapping::new(
            MappingVariant::Unresolved,
            vec![old],
            vec![new],
            "a",
            "r",
            "No resolved pairing.",
        )
        .unwrap(),
    ];
    for purpose in [
        EquivalencePurpose::ParentStructureRetrieval,
        EquivalencePurpose::TautomerFamilyRetrieval,
        EquivalencePurpose::IngredientSubstitution,
    ] {
        let class = |version| {
            EquivalenceClass::declared(
                Normalization::new(NormalizationId::new("other.relation").unwrap(), version)
                    .unwrap(),
                purpose.clone(),
                vec![version as u8],
            )
            .unwrap()
        };
        mappings.push(
            EquivalenceMapping::new(
                MappingVariant::OneToOne,
                vec![class(1)],
                vec![class(2)],
                "a",
                "r",
                "A relation with another purpose.",
            )
            .unwrap(),
        );
    }
    let mut lineage = FormulationLineage::new(&a).unwrap();
    for mapping in mappings {
        let id = lineage.register_mapping(&mapping).unwrap();
        rejected_unchanged(&mut lineage, &a, &b, id);
    }
}

#[test]
fn unrelated_molecule_changes_and_unsupported_ingredient_replacements_refuse() {
    let a = molecular_recipe(molecule(1));
    let b = molecular_recipe(molecule(2));
    let unrelated = molecular_recipe(molecule(3));
    let polymer = recipe(IngredientRef::Polymer(PolymerSpecId::from_full_bytes(
        [7; 32],
    )));
    let mut lineage = FormulationLineage::new(&a).unwrap();
    let map = lineage
        .register_mapping(&migration(1, molecule(1), molecule(2)))
        .unwrap();
    rejected_unchanged(&mut lineage, &a, &unrelated, map);
    rejected_unchanged(&mut lineage, &a, &polymer, map);
    let wrong_source = lineage
        .register_mapping(&migration(1, molecule(9), molecule(2)))
        .unwrap();
    rejected_unchanged(&mut lineage, &a, &b, wrong_source);
    let reverse = lineage
        .register_mapping(&migration(1, molecule(2), molecule(1)))
        .unwrap();
    rejected_unchanged(&mut lineage, &a, &b, reverse);

    // A correct mapped change cannot hide a second, unrelated ingredient edit.
    let mut slots = b.slots().clone();
    slots.insert(
        "carrier".into(),
        Slot::new(
            IngredientRef::Molecule(molecule(249)),
            Role::Polyol,
            Some("A".into()),
            Some("mix".into()),
        )
        .unwrap(),
    );
    let extra_change =
        FormulationSpec::from_amounts(slots, b.amounts().clone(), b.entry_basis().clone()).unwrap();
    rejected_unchanged(&mut lineage, &a, &extra_change, map);
}

#[test]
fn recipe_amounts_basis_and_every_slot_axis_are_preserved() {
    let a = molecular_recipe(molecule(1));
    let b = molecular_recipe(molecule(2));
    let mut lineage = FormulationLineage::new(&a).unwrap();
    let map = lineage
        .register_mapping(&migration(1, molecule(1), molecule(2)))
        .unwrap();
    let mut amounts = b.amounts().clone();
    amounts.insert("component".into(), Rational::new(101, 1).unwrap());
    let changed_amount =
        FormulationSpec::from_amounts(b.slots().clone(), amounts, BasisDecl::MassGrams).unwrap();
    rejected_unchanged(&mut lineage, &a, &changed_amount, map);
    // Same fractions with a different exact batch size are still not an unchanged submitted recipe.
    let scaled_amounts = BTreeMap::from([
        ("component".into(), Rational::new(200, 1).unwrap()),
        ("carrier".into(), Rational::new(40, 1).unwrap()),
    ]);
    let scaled =
        FormulationSpec::from_amounts(b.slots().clone(), scaled_amounts, BasisDecl::MassGrams)
            .unwrap();
    assert_eq!(scaled.id(), b.id());
    rejected_unchanged(&mut lineage, &a, &scaled, map);
    let fractions = b.basis("feed").unwrap().fractions().clone();
    let other_basis =
        FormulationSpec::from_amounts(b.slots().clone(), fractions, BasisDecl::MassFraction)
            .unwrap();
    rejected_unchanged(&mut lineage, &a, &other_basis, map);

    for (role, package, stage, volatile) in [
        (Role::Solvent, Some("A"), Some("mix"), false),
        (Role::Polyol, Some("B"), Some("mix"), false),
        (Role::Polyol, Some("A"), Some("cure"), false),
        (Role::Polyol, Some("A"), Some("mix"), true),
    ] {
        let mut slots = b.slots().clone();
        slots.insert(
            "component".into(),
            Slot::new(
                IngredientRef::Molecule(molecule(2)),
                role,
                package.map(str::to_owned),
                stage.map(str::to_owned),
            )
            .unwrap()
            .with_volatile(volatile),
        );
        let changed =
            FormulationSpec::from_amounts(slots, b.amounts().clone(), b.entry_basis().clone())
                .unwrap();
        rejected_unchanged(&mut lineage, &a, &changed, map);
    }
    let mut slots = b.slots().clone();
    let component = slots.remove("component").unwrap();
    slots.insert("renamed".into(), component);
    let mut amounts = b.amounts().clone();
    let amount = amounts.remove("component").unwrap();
    amounts.insert("renamed".into(), amount);
    let renamed = FormulationSpec::from_amounts(slots, amounts, b.entry_basis().clone()).unwrap();
    rejected_unchanged(&mut lineage, &a, &renamed, map);
}

#[test]
fn reencoding_decoder_rejects_self_links_truncation_and_trailing_bytes() {
    let a = molecular_recipe(molecule(1));
    let b = molecular_recipe(molecule(2));
    let mut lineage = FormulationLineage::new(&a).unwrap();
    let map = lineage
        .register_mapping(&migration(1, molecule(1), molecule(2)))
        .unwrap();
    let id = lineage.append(&a, &b, map).unwrap();
    let bytes = lineage.records().encoding(&id).unwrap();
    for end in 0..bytes.len() {
        assert!(codec::decode::<FormulationReencoding>(&bytes[..end]).is_err());
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0);
    assert!(codec::decode::<FormulationReencoding>(&trailing).is_err());
    let mut encoder = Encoder::new();
    encoder.str_field("org.franken-chemistry.formulation-reencoding.v1");
    encoder.field(&lineage.id());
    encoder.field(&a.id());
    encoder.field(&a.id());
    encoder.field(&map);
    assert!(codec::decode::<FormulationReencoding>(&encoder.finish()).is_err());
}

struct PlantedWholeChainConcept(Vec<FormulationId>);
impl Canonical for PlantedWholeChainConcept {
    type Kind = FormulationConceptKind;
    const VERSION: u32 = 1;
    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.0);
    }
    fn decode_fields(_: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Err(codec::malformed("planted fixture is not decodable"))
    }
}

#[test]
fn thousand_seeded_lineages_keep_founder_hash_and_all_historical_bytes() {
    let started = Instant::now();
    let master = master_seed(0x0055_2003);
    for case in 0..1_000 {
        let seed = case_seed(master, case);
        let mut rng = Rng::new(seed);
        let mut prior_molecule = MoleculeId::from_full_bytes(rng.bytes32());
        let mut prior = molecular_recipe(prior_molecule);
        let mut lineage = FormulationLineage::new(&prior).unwrap();
        let concept = lineage.id();
        let mut history = vec![(prior.id(), codec::encode(&prior))];
        let mut planted = PlantedWholeChainConcept(vec![prior.id()]);
        let planted_original = Id::of(&planted);
        for version in 1..=1 + rng.below(5) as u32 {
            let new_molecule = MoleculeId::from_full_bytes(rng.bytes32());
            let successor = molecular_recipe(new_molecule);
            let mapping = lineage
                .register_mapping(&migration(version, prior_molecule, new_molecule))
                .unwrap();
            let link = lineage.append(&prior, &successor, mapping).unwrap();
            assert_eq!(lineage.id(), concept, "seed {seed}");
            assert_eq!(
                lineage.heads(),
                &BTreeSet::from([successor.id()]),
                "seed {seed}"
            );
            assert_eq!(
                lineage
                    .records()
                    .get::<FormulationReencoding>(&link)
                    .unwrap()
                    .unwrap()
                    .id(),
                link,
                "seed {seed}"
            );
            history.push((successor.id(), codec::encode(&successor)));
            for (id, bytes) in &history {
                assert_eq!(
                    lineage.records().encoding(id).unwrap(),
                    bytes,
                    "seed {seed}"
                );
                assert_eq!(
                    Id::of(&lineage.recipe(*id).unwrap().unwrap()),
                    *id,
                    "seed {seed}"
                );
            }
            planted.0.push(successor.id());
            assert_ne!(
                Id::of(&planted),
                planted_original,
                "whole-chain mutant must change, seed {seed}"
            );
            prior = successor;
            prior_molecule = new_molecule;
        }
    }
    let log = LogLine::check(
        "BD-552.03",
        "concept/founder-stability-and-immutable-lineage",
        started,
    )
    .input("seed", format!("seed:{master}"))
    .extra("cases", "1000".into())
    .extra("master_seed", master.to_string())
    .render();
    support::emit("bd552-concept-properties.jsonl", &[log]);
}

#[test]
fn caller_cannot_substitute_unhashed_prior_batch_metadata() {
    let a = molecular_recipe(molecule(1));
    let b = molecular_recipe(molecule(2));
    let mut lineage = FormulationLineage::new(&a).unwrap();
    let mapping = lineage
        .register_mapping(&migration(1, molecule(1), molecule(2)))
        .unwrap();
    let scaled = |spec: &FormulationSpec| {
        FormulationSpec::from_amounts(
            spec.slots().clone(),
            BTreeMap::from([
                ("component".into(), Rational::new(200, 1).unwrap()),
                ("carrier".into(), Rational::new(40, 1).unwrap()),
            ]),
            BasisDecl::MassGrams,
        )
        .unwrap()
    };
    let forged_prior = scaled(&a);
    let forged_next = scaled(&b);
    assert_eq!(
        forged_prior.id(),
        a.id(),
        "batch size is intentionally absent from FormulationId"
    );
    assert_eq!(forged_next.id(), b.id());
    assert_ne!(forged_prior, a);
    // Checking only the supplied pair would wrongly accept this unchanged 2x batch.
    rejected_unchanged(&mut lineage, &forged_prior, &forged_next, mapping);
    let fractional = |spec: &FormulationSpec| {
        FormulationSpec::from_amounts(
            spec.slots().clone(),
            spec.basis("feed").unwrap().fractions().clone(),
            BasisDecl::MassFraction,
        )
        .unwrap()
    };
    let other_prior = fractional(&a);
    let other_next = fractional(&b);
    assert_eq!(other_prior.id(), a.id());
    assert_eq!(other_next.id(), b.id());
    rejected_unchanged(&mut lineage, &other_prior, &other_next, mapping);
    // The retained command metadata remains usable after both refused attempts.
    lineage.append(&a, &b, mapping).unwrap();
}
