//! BD-036.05: canonical labelling, `MoleculeId` and the 200-heavy-atom cap.
//!
//! Green proves: ids are 32 bytes with the documented string forms; each hashed field
//! varied through the API changes the id (the H convention and model version are varied in
//! the in-crate test `id::tests`); a 201-heavy-atom graph refuses without entering
//! canonicalization and a 200-heavy-atom graph evaluates; spellings in different atom
//! orders agree and isomers differ; a quick permutation check holds. Green does NOT prove
//! the full CG3-01/CG3-02 gates (`cg3_01_permutation.rs`, `cg3_02_completeness.rs`), and the
//! private preimage bytes are not logged (only the id is).

mod support;

use fchem_molgraph::{
    AtomSpec, BondOrder, Determination, GraphBuilder, IoCode, MOLECULE_DOMAIN, MolGraph, Molecule,
    MoleculeId, SIZE_CAP_HEAVY_ATOMS, canonicalization_entries, read_smiles,
};
use std::time::Instant;
use support::{Log, Rng, describe};

fn id_of(smiles: &str) -> MoleculeId {
    read_smiles(smiles).unwrap().id().unwrap()
}

fn graph_id(graph: MolGraph) -> MoleculeId {
    Molecule::perceive(graph).unwrap().id().unwrap()
}

#[test]
fn id_is_32_bytes_with_display_and_pack_safe_forms() {
    let mut log = Log::new("bd036_05_forms.jsonl", "BD-036.05");
    let started = Instant::now();
    let id = id_of("CCO");
    let display = id.display();
    let pack = id.pack_safe();
    let hex_ok =
        |s: &str| s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    let ok = id.as_bytes().len() == 32
        && display.strip_prefix("fchem:molecule:").is_some_and(hex_ok)
        && pack.strip_prefix("fchem.molecule.").is_some_and(hex_ok)
        && (1..=128).contains(&pack.len())
        && pack
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
        && display.parse::<MoleculeId>() == Ok(id)
        && pack.parse::<MoleculeId>() == Ok(id)
        && id.to_string() == display
        && MOLECULE_DOMAIN == "org.franken-chemistry.molecule.v1";
    log.fixture("identity/forms", &display, ok, None, started);
    log.emit();
    assert!(ok, "{display} / {pack}");
}

#[test]
fn truncated_ids_do_not_parse() {
    let mut log = Log::new("bd036_05_truncated.jsonl", "BD-036.05");
    let started = Instant::now();
    let display = id_of("CCO").display();
    let short = &display[..display.len() - 1];
    let long = format!("{display}0");
    let upper = display
        .to_uppercase()
        .replace("FCHEM:MOLECULE:", "fchem:molecule:");
    let ok = short.parse::<MoleculeId>().is_err()
        && long.parse::<MoleculeId>().is_err()
        && upper.parse::<MoleculeId>().is_err()
        && display[..15 + 16].parse::<MoleculeId>().is_err();
    log.fixture("identity/truncated", &display, ok, None, started);
    log.emit();
    assert!(ok);
}

fn flagged(tautomer: Determination, protonation: Determination) -> MolGraph {
    let mut b = GraphBuilder::new();
    let c = b.add_atom(AtomSpec::element("C").unwrap().with_hydrogens(3));
    let o = b.add_atom(AtomSpec::element("O").unwrap().with_hydrogens(1));
    b.add_bond(c, o, BondOrder::Single).unwrap();
    b.set_indeterminacy(fchem_molgraph::Indeterminacy {
        tautomer,
        protonation,
    });
    b.finish().unwrap()
}

#[test]
fn every_hashed_field_changes_the_id() {
    let mut log = Log::new("bd036_05_fields.jsonl", "BD-036.05");
    // (field, base, changed): each pair differs in that one field and both are valid.
    let pairs = [
        ("isotope", "CCO", "[13CH3]CO"),
        ("charge", "C[CH2+]", "C[CH2-]"),
        ("bond-order", "ClCl", "Cl#Cl"),
        ("hydrogen-count", "[PH3]", "[PH5]"),
        ("component", "CCO.O", "CCO"),
        ("site", "*CC", "CC"),
    ];
    for (field, base, changed) in pairs {
        let started = Instant::now();
        let (a, b) = (id_of(base), id_of(changed));
        let ok = a != b;
        log.fixture(
            &format!("identity/field-{field}"),
            &format!("{base} {changed}"),
            ok,
            None,
            started,
        );
        assert!(ok, "{field}: {base} and {changed} share {a}");
    }
    let started = Instant::now();
    use Determination::{Asserted, Undetermined};
    let ids = [
        graph_id(flagged(Undetermined, Undetermined)),
        graph_id(flagged(Asserted, Undetermined)),
        graph_id(flagged(Undetermined, Asserted)),
    ];
    let ok = ids[0] != ids[1] && ids[0] != ids[2] && ids[1] != ids[2];
    log.fixture(
        "identity/field-tautomer-protonation",
        "CO flags",
        ok,
        None,
        started,
    );
    log.emit();
    assert!(ok, "{ids:?}");
}

fn chain(heavy: usize) -> MolGraph {
    let mut b = GraphBuilder::new();
    let mut previous = None;
    for i in 0..heavy {
        let h = if heavy == 1 {
            4
        } else if i == 0 || i + 1 == heavy {
            3
        } else {
            2
        };
        let atom = b.add_atom(AtomSpec::element("C").unwrap().with_hydrogens(h));
        if let Some(p) = previous {
            b.add_bond(p, atom, BondOrder::Single).unwrap();
        }
        previous = Some(atom);
    }
    b.finish().unwrap()
}

#[test]
fn size_cap_refuses_201_without_hashing_and_evaluates_200() {
    let mut log = Log::new("bd036_05_size_cap.jsonl", "BD-036.05");
    let started = Instant::now();
    let above = Molecule::perceive(chain(SIZE_CAP_HEAVY_ATOMS + 1)).unwrap();
    let before = canonicalization_entries();
    let refusal = above.id().unwrap_err();
    let stereo = above.stereo_elements().unwrap_err();
    let entered = canonicalization_entries() - before;
    let ok =
        refusal.code == IoCode::GraphSizeCap && stereo.code == IoCode::GraphSizeCap && entered == 0;
    log.fixture(
        "identity/size-cap-201",
        "chain 201",
        ok,
        Some("FCHEM-IO-GRAPH-SIZE-CAP"),
        started,
    );
    assert!(
        ok,
        "heavy 201: {refusal}; canonicalization entered {entered} times"
    );

    let started = Instant::now();
    let at = Molecule::perceive(chain(SIZE_CAP_HEAVY_ATOMS)).unwrap();
    let before = canonicalization_entries();
    let id = at.id();
    let entered = canonicalization_entries() - before;
    let ok = id.is_ok() && entered >= 1;
    log.fixture("identity/size-cap-200", "chain 200", ok, None, started);
    log.emit();
    assert!(ok, "heavy 200 must evaluate: {id:?}, entered {entered}");
}

#[test]
fn spellings_agree_and_isomers_differ() {
    let mut log = Log::new("bd036_05_pairs.jsonl", "BD-036.05");
    let same = [
        ("CCO", "OCC"),
        ("C(C)O", "OCC"),
        ("c1ccccc1C", "Cc1ccccc1"),
        ("CC(=O)[O-].[Na+]", "[Na+].[O-]C(C)=O"),
    ];
    for (a, b) in same {
        let started = Instant::now();
        let ok = id_of(a) == id_of(b);
        log.fixture(
            "identity/same-molecule",
            &format!("{a} {b}"),
            ok,
            None,
            started,
        );
        assert!(ok, "{a} vs {b}");
    }
    let different = [
        ("CCO", "COC"),
        ("CCCO", "CC(C)O"),
        ("CCCC", "CC(C)C"),
        ("Oc1ccccc1C", "Oc1ccc(C)cc1"),
    ];
    for (a, b) in different {
        let started = Instant::now();
        let ok = id_of(a) != id_of(b);
        log.fixture("identity/isomers", &format!("{a} {b}"), ok, None, started);
        assert!(ok, "{a} vs {b}");
    }
    log.emit();
}

#[test]
fn quick_permutation_invariance() {
    let mut log = Log::new("bd036_05_quick_cg3_01.jsonl", "BD-036.05");
    let seed = support::master_seed(0x0BD0_3605);
    let started = Instant::now();
    let mut rng = Rng::new(seed);
    let fixtures = [
        "CC(C)(O)c1ccc2ccccc2c1",
        "C1CC2CCC1C2",
        "N[C@@H](C)C(=O)O",
        "F/C=C/C=C\\Cl",
        "*OCC(*)O",
        "C1CC1.C1CCCCC1",
    ];
    let per = 100;
    for smiles in fixtures {
        let molecule = read_smiles(smiles).unwrap();
        let id = molecule.id().unwrap();
        for _ in 0..per {
            let perm = rng.permutation(molecule.graph().vertex_count());
            let relabeled = molecule.graph().relabeled(&perm).unwrap();
            let other = graph_id(relabeled.clone());
            assert_eq!(
                other,
                id,
                "seed {seed}: {smiles} permuted to {}",
                describe(&relabeled)
            );
        }
    }
    log.property(
        "identity/quick-permutation",
        seed,
        fixtures.len() * per,
        true,
        started,
    );
    log.emit();
}

#[test]
fn symmetric_multi_part_structures_finish_fast_and_are_order_invariant() {
    use fchem_molgraph::{AromaticForm, write_canonical_smiles};
    use std::time::Duration;

    fn repeated(unit: &str, copies: usize) -> String {
        std::iter::repeat_n(unit, copies)
            .collect::<Vec<_>>()
            .join(".")
    }

    // Every structure from the symmetry-blowup regression table (fc-bd-001-ypejj):
    // 12 copies of each (11 for tetrabutylammonium since 12 * 17 = 204 > SIZE_CAP_HEAVY_ATOMS),
    // plus 20 sulfates and 300 protons (showing hydrogen-only parts no longer blow up).
    let cases: [(&str, &str, usize); 10] = [
        ("neopentane-12", "CC(C)(C)C", 12),
        ("tetramethylammonium-12", "[N+](C)(C)(C)C", 12),
        ("tetrabutylammonium-11", "[N+](CCCC)(CCCC)(CCCC)CCCC", 11),
        ("tetrafluoroborate-12", "[B-](F)(F)(F)F", 12),
        ("sulfate-12", "[O-]S(=O)(=O)[O-]", 12),
        ("sulfate-20", "[O-]S(=O)(=O)[O-]", 20),
        ("adamantane-12", "C1C2CC3CC1CC(C2)C3", 12),
        ("cubane-12", "C12C3C4C1C5C2C3C45", 12),
        ("proton-12", "[H+]", 12),
        ("proton-300", "[H+]", 300),
    ];

    let seed = support::master_seed(0x0BD0_36F1);
    let mut rng = Rng::new(seed);
    let budget = Duration::from_secs(5);

    for (name, unit, copies) in cases {
        let smiles = repeated(unit, copies);
        let molecule = read_smiles(&smiles).unwrap();
        let started = Instant::now();
        let id = molecule.id().unwrap();
        let stereo = molecule.stereo_elements().unwrap();
        let canon = write_canonical_smiles(&molecule, AromaticForm::Perceived).unwrap();
        let elapsed = started.elapsed();
        assert!(
            elapsed < budget,
            "{name}: canonicalization took {elapsed:?} (limit {budget:?})"
        );
        // Check atom-order independence across random permutations.
        let perms = if copies >= 200 { 2 } else { 3 };
        for trial in 0..perms {
            let perm = rng.permutation(molecule.graph().vertex_count());
            let relabeled = molecule.graph().relabeled(&perm).unwrap();
            let permuted = Molecule::perceive(relabeled).unwrap();
            let t0 = Instant::now();
            let other_id = permuted.id().unwrap();
            let other_stereo = permuted.stereo_elements().unwrap();
            let other_canon = write_canonical_smiles(&permuted, AromaticForm::Perceived).unwrap();
            let dt = t0.elapsed();
            assert!(
                dt < budget,
                "{name} perm {trial}: took {dt:?} (limit {budget:?})"
            );
            assert_eq!(other_id, id, "{name} perm {trial}: MoleculeId drifted");
            assert_eq!(
                other_canon.text, canon.text,
                "{name} perm {trial}: canonical SMILES drifted"
            );
            assert_eq!(
                other_stereo.len(),
                stereo.len(),
                "{name} perm {trial}: stereo element count drifted"
            );
        }
    }

    // 12 tetrabutylammonium has 204 heavy atoms (> SIZE_CAP_HEAVY_ATOMS = 200), so it must
    // still refuse before entering canonicalization.
    let tba12 = read_smiles(&repeated("[N+](CCCC)(CCCC)(CCCC)CCCC", 12)).unwrap();
    let before = canonicalization_entries();
    let refusal = tba12.id().unwrap_err();
    assert_eq!(refusal.code, IoCode::GraphSizeCap);
    assert_eq!(canonicalization_entries() - before, 0);
}
