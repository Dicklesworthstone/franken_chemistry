//! BD-036.02: allowed valences as data and the never-repair refusal.
//!
//! Green proves: violations refuse `FCHEM-IO-SMILES-VALENCE` naming atom, element,
//! valence and allowed set; allowed values pass and the next value refuses; a missing
//! row refuses; a row without a source fails to load; over seeded random graphs the check
//! never changes a hydrogen count or charge. Green does NOT prove the table's chemistry is
//! complete: elements and charges without a row are refused, by design.

mod support;

use fchem_molgraph::{
    AromaticForm, AtomSpec, BondOrder, GraphBuilder, IoCode, MolGraph, Molecule, ValenceTable,
    Vertex, check_valence, read_smiles, valence_table, write_smiles,
};
use std::time::Instant;
use support::generator::{GenConfig, case_seed, generate};
use support::{Log, Rng, describe};

/// A centre atom with `n` single-bonded methyls and `h` hydrogens.
fn star(symbol: &str, charge: i8, n: usize, h: u8) -> MolGraph {
    let mut b = GraphBuilder::new();
    let centre = b.add_atom(
        AtomSpec::element(symbol)
            .unwrap()
            .with_charge(charge)
            .with_hydrogens(h),
    );
    for _ in 0..n {
        let m = b.add_atom(AtomSpec::element("C").unwrap().with_hydrogens(3));
        b.add_bond(centre, m, BondOrder::Single).unwrap();
    }
    b.finish().unwrap()
}

fn snapshot(g: &MolGraph) -> Vec<(i8, u8)> {
    g.vertices()
        .iter()
        .map(|v| v.atom().map_or((0, 0), |a| (a.charge, a.hydrogens)))
        .collect()
}

#[test]
fn pentavalent_carbon_refuses_and_nothing_is_repaired() {
    let mut log = Log::new("bd036_02_pentavalent.jsonl", "BD-036.02");
    let started = Instant::now();
    let g = star("C", 0, 5, 0);
    let before = snapshot(&g);
    let refusal = check_valence(&g).unwrap_err();
    let perceived = Molecule::perceive(g.clone());
    let ok = refusal.code == IoCode::SmilesValence
        && refusal.atom == Some(0)
        && refusal.reason.contains("valence 5")
        && refusal.reason.contains("[4]")
        && refusal.reason.contains('C')
        && perceived.is_err()
        && snapshot(&g) == before;
    log.fixture(
        "valence/pentavalent-carbon",
        &describe(&g),
        ok,
        Some("FCHEM-IO-SMILES-VALENCE"),
        started,
    );
    log.emit();
    assert!(ok, "{refusal}");
}

#[test]
fn every_allowed_valence_passes_and_the_next_refuses() {
    let mut log = Log::new("bd036_02_allowed.jsonl", "BD-036.02");
    // (element, charge): every allowed valence v is built as v methyl bonds; v + 1 refuses.
    for (symbol, charge) in [
        ("C", 0),
        ("N", 0),
        ("O", 0),
        ("S", 0),
        ("P", 0),
        ("N", 1),
        ("O", -1),
        ("B", -1),
        ("Si", 0),
        ("Zn", 0),
        ("Cd", 0),
    ] {
        let started = Instant::now();
        let table = valence_table().unwrap();
        let z = AtomSpec::element(symbol).unwrap().atomic_number();
        let allowed = table.allowed(z, charge).unwrap().to_vec();
        for &v in &allowed {
            let g = star(symbol, charge, usize::from(v), 0);
            assert!(
                check_valence(&g).is_ok(),
                "{symbol}{charge:+} valence {v} should pass"
            );
            let next = star(symbol, charge, usize::from(v) + 1, 0);
            if !allowed.contains(&(v + 1)) {
                let refusal = check_valence(&next).unwrap_err();
                assert_eq!(
                    refusal.code,
                    IoCode::SmilesValence,
                    "{symbol}{charge:+} valence {}",
                    v + 1
                );
            }
        }
        log.fixture(
            &format!("valence/allowed-{symbol}{charge:+}"),
            &format!("{allowed:?}"),
            true,
            None,
            started,
        );
    }
    log.emit();
}

#[test]
fn isolated_helium_and_argon_are_zero_valent_only() {
    for element in ["He", "Ar"] {
        let input = format!("[{element}]");
        let molecule = read_smiles(&input).unwrap();
        assert_eq!(snapshot(molecule.graph()), [(0, 0)]);
        assert_eq!(molecule.formula().unwrap().canonical(), element);
        let text = write_smiles(&molecule, AromaticForm::Perceived)
            .unwrap()
            .text;
        assert_eq!(text, input);
        assert_eq!(
            read_smiles(&text).unwrap().id().unwrap(),
            molecule.id().unwrap()
        );
        assert!(read_smiles(element).is_err());
        for invalid in [
            format!("{input}C"),
            format!("[{element}H]"),
            format!("[{element}+]"),
            format!("[{element}-]"),
        ] {
            let err = read_smiles(&invalid).unwrap_err();
            assert_eq!(err.code, IoCode::SmilesValence, "{invalid}: {err}");
        }
    }
    let id = |s: &str| read_smiles(s).unwrap().id().unwrap();
    assert_ne!(id("[He]"), id("[Ar]"));
    assert_eq!(id("[He].[Ar]"), id("[Ar].[He]"));
    assert_ne!(id("[He].[Ar]"), id("[He]"));
}

#[test]
fn an_element_or_charge_without_a_row_refuses() {
    let mut log = Log::new("bd036_02_no_row.jsonl", "BD-036.02");
    for (symbol, charge) in [("Xe", 0), ("C", 2), ("U", 0)] {
        let started = Instant::now();
        let g = star(symbol, charge, 0, 0);
        let refusal = check_valence(&g).unwrap_err();
        let ok = refusal.code == IoCode::SmilesValence
            && refusal.reason.contains("no allowed-valence row");
        log.fixture(
            &format!("valence/no-row-{symbol}{charge:+}"),
            &describe(&g),
            ok,
            Some("FCHEM-IO-SMILES-VALENCE"),
            started,
        );
        assert!(ok, "{refusal}");
    }
    log.emit();
}

#[test]
fn every_row_carries_a_source_and_a_row_without_one_fails() {
    let mut log = Log::new("bd036_02_sources.jsonl", "BD-036.02");
    let started = Instant::now();
    let table = valence_table().unwrap();
    for row in table.rows() {
        assert!(
            table.sources().contains_key(&row.source),
            "{} {:+}",
            row.symbol,
            row.charge
        );
        assert!(!table.sources()[&row.source].is_empty());
    }
    let planted = "@source X a citation\nC 0 4 X\nN 0 3\n";
    let error = ValenceTable::parse(planted).unwrap_err();
    let undefined = ValenceTable::parse("@source X a citation\nC 0 4 Y\n").unwrap_err();
    let ok = error.contains("line 3") && undefined.contains("undefined source");
    log.fixture(
        "valence/sources",
        fchem_molgraph::VALENCE_TABLE_TEXT,
        ok,
        None,
        started,
    );
    log.emit();
    assert!(ok, "{error} / {undefined}");
}

/// Never repaired: over seeded random graphs, randomly perturbed by one hydrogen or charge
/// step, perception either refuses `-VALENCE` or returns every atom's hydrogen count and
/// charge unchanged. Generated graphs carry no plain explicit-H vertex here, so no
/// folding renumbers atoms.
#[test]
fn never_repaired_over_seeded_random_graphs() {
    let mut log = Log::new("bd036_02_never_repaired.jsonl", "BD-036.02");
    let seed = support::master_seed(0x0BD0_3602);
    let cases = 400;
    let started = Instant::now();
    let mut rng = Rng::new(seed);
    let (mut refused, mut accepted) = (0, 0);
    for case in 0..cases {
        let generated = generate(case_seed(seed, case), &GenConfig::normal());
        let g = generated.graph;
        if g.vertices()
            .iter()
            .any(|v| v.atom().is_some_and(|a| a.is_hydrogen()))
        {
            continue;
        }
        let mut builder = GraphBuilder::new();
        // Half the cases are perturbed; the others must be accepted unchanged.
        let target = if rng.chance(1, 2) {
            rng.below(g.vertex_count())
        } else {
            usize::MAX
        };
        for (i, v) in g.vertices().iter().enumerate() {
            match v {
                Vertex::AttachmentSite => {
                    builder.add_site();
                }
                Vertex::Atom(atom) => {
                    let mut atom = *atom;
                    if i == target {
                        match rng.below(3) {
                            0 => atom.hydrogens = atom.hydrogens.saturating_add(1),
                            1 => atom.hydrogens = atom.hydrogens.saturating_sub(1),
                            _ => atom.charge += 1,
                        }
                    }
                    builder.add_atom(atom);
                }
            }
        }
        for bond in g.bonds() {
            builder.add_bond(bond.a, bond.b, bond.order).unwrap();
        }
        let Ok(mutated) = builder.finish() else {
            continue;
        };
        let before = snapshot(&mutated);
        match Molecule::perceive(mutated.clone()) {
            Err(refusal) => {
                assert_eq!(
                    refusal.code,
                    IoCode::SmilesValence,
                    "seed {seed} case {case}"
                );
                refused += 1;
            }
            Ok(molecule) => {
                assert_eq!(
                    snapshot(molecule.graph()),
                    before,
                    "seed {seed} case {case}: perception changed an H count or charge of {}",
                    describe(&mutated)
                );
                accepted += 1;
            }
        }
    }
    let ok = refused > 0 && accepted > 0;
    log.property("valence/never-repaired", seed, cases, ok, started);
    log.emit();
    assert!(
        ok,
        "seed {seed}: refused {refused}, accepted {accepted}; both outcomes must occur"
    );
}

#[test]
fn polymetrix_divalent_cadmium_polyurethane_smiles_pass_valence() {
    // PolyMetriX (10.5281/zenodo.15210035) rows 3347 and 3501: divalent O-[Cd]-O dicarboxylate
    // links inside polyurethane repeat units (the only two FCHEM-IO-SMILES-VALENCE refusals out
    // of 7,367 records prior to adding Cd 0 2 MET / Cd 2 0 ION).
    let row_3347 =
        "[*]NC(=O)OCCCCCOC(=O)c1ccccc1C(=O)O[Cd]OC(=O)c1ccccc1C(=O)OCCCCCOC(=O)Nc1ccc(C)c([*])c1";
    let row_3501 =
        "[*]NCCCCCCNC(=O)OCCCCCOC(=O)c1ccccc1C(=O)O[Cd]OC(=O)c1ccccc1C(=O)OCCCCCOC([*])=O";
    for smi in [row_3347, row_3501] {
        let mol = fchem_molgraph::read_smiles(smi).unwrap_or_else(|r| panic!("{smi}: {r}"));
        assert!(check_valence(mol.graph()).is_ok());
    }
    // Over-valent trivalent neutral Cd must still refuse FCHEM-IO-SMILES-VALENCE, never repair.
    let bad = star("Cd", 0, 3, 0);
    assert_eq!(check_valence(&bad).unwrap_err().code, IoCode::SmilesValence);
    // Isolated Cd2+ ion passes with 0 bonds, refuses with 1 bond.
    assert!(check_valence(&star("Cd", 2, 0, 0)).is_ok());
    assert_eq!(
        check_valence(&star("Cd", 2, 1, 0)).unwrap_err().code,
        IoCode::SmilesValence
    );
}
