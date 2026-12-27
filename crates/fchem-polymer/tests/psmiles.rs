//! `RepeatUnit::from_psmiles`, the PSMILES path of G-WEDGE-00 row 4 (BD-039.02; plan §13.3, §13.4, §37.5).
//!
//! The fix it carries: before it, the only way from a PSMILES to a repeat unit was `RepeatUnit::new`, whose
//! construction errors (`SpecError::SiteBond`, `SiteCount`) carry no §29.6 code, so a valid-OpenSMILES PSMILES the
//! M0 subset does not cover would have been an untyped refusal. OpenSMILES ("The Wildcard `*` Atom"; "Bonds": any
//! bond symbol may join two atoms, and `*` is an atom) reads `[*]=C...C=[*]` and `[*]#C...C#[*]`; the M0 BigSMILES
//! subset declares double- and triple-bond descriptors outside it (`tests/oracles/bigsmiles_suite/suite.tsv`
//! rows `{[][$1]=CCCCCCCC=[$1][]}` and `{[][$]=CC=[$][]}`, `outside`). The PSMILES path keeps that policy and types
//! the refusal `FCHEM-IO-BIGSMILES-DESC`, as the BigSMILES path does. It does not widen the subset.
//!
//! Green does NOT prove that head-to-tail typing describes every PolyMetriX polymer (the dataset states linear
//! repeat units, DR-X2-03), nor anything about a property; a repeat unit is identity only (INV-RUNG-07).

use fchem_molgraph::{BondOrder, IoCode, read_smiles};
use fchem_polymer::{Code, RepeatUnit, SiteType, SpecError, parse_bigsmiles};

#[test]
fn from_psmiles_types_the_two_sites_head_to_tail_in_text_order() {
    let unit = RepeatUnit::from_psmiles(read_smiles("[*]CC([*])c1ccccc1").unwrap()).unwrap();
    let sites: Vec<(usize, SiteType)> = unit.sites().iter().map(|(&v, &t)| (v, t)).collect();
    assert_eq!(sites, [(0, SiteType::Lt), (3, SiteType::Gt)]);
    // The same graph typed explicitly through BD-038's constructor gives the same key.
    let explicit = RepeatUnit::new(
        read_smiles("[*]CC([*])c1ccccc1").unwrap(),
        [(0, SiteType::Lt), (3, SiteType::Gt)],
    )
    .unwrap();
    assert_eq!(unit.key(), explicit.key());
    // Bare `*` and bracket `[*]` are the same OpenSMILES atom.
    let bare = RepeatUnit::from_psmiles(read_smiles("*CC(*)c1ccccc1").unwrap()).unwrap();
    assert_eq!(unit.key(), bare.key());
}

#[test]
fn from_psmiles_refuses_a_multiple_bond_to_a_site_with_a_typed_code() {
    for text in ["[*]=CC=[*]", "[*]#CC#[*]", "[*]=Cc1ccc(cc1)C=[*]"] {
        // The reader accepts it: valid OpenSMILES, the site bonded by `=` or `#`.
        let molecule =
            read_smiles(text).unwrap_or_else(|r| panic!("{text}: the reader refused {r}"));
        let site = molecule.graph().attachment_sites()[0];
        let (_, bond) = molecule.graph().neighbors(site)[0];
        assert_ne!(
            molecule.graph().bonds()[bond].order,
            BondOrder::Single,
            "{text}"
        );
        // Before: BD-038's constructor gives an error with no §29.6 code.
        let sites = molecule.graph().attachment_sites();
        let before = RepeatUnit::new(
            molecule.clone(),
            [(sites[0], SiteType::Lt), (sites[1], SiteType::Gt)],
        )
        .unwrap_err();
        assert!(
            matches!(before, SpecError::SiteBond { .. }),
            "{text}: {before:?}"
        );
        assert_eq!(before.code(), None, "{text}");
        // After: the PSMILES path refuses with the code the BigSMILES path gives the same unit.
        let after = RepeatUnit::from_psmiles(molecule).unwrap_err();
        assert_eq!(after.code, Code::BigsmilesDesc, "{text}: {after}");
        let repair = after.next_actions.join(" ");
        assert!(
            repair.contains("Preserve the original bond order"),
            "{text}: {repair}"
        );
        assert!(!repair.contains("RepeatUnit::new"), "{text}: {repair}");
    }
    assert_eq!(
        parse_bigsmiles("{[][$]=CC=[$][]}").unwrap_err().code,
        Code::BigsmilesDesc
    );
}

#[test]
fn from_psmiles_refuses_a_site_count_other_than_two() {
    for (text, sites) in [
        ("[*]CC", 1),
        ("[*]CC([*])[*]", 3),
        ("CC", 0),
        ("*=CC(*)*", 3),
    ] {
        let molecule = read_smiles(text).unwrap();
        let refusal = RepeatUnit::from_psmiles(molecule.clone()).unwrap_err();
        assert_eq!(refusal.code, Code::BigsmilesDesc, "{text}");
        let repair = refusal.next_actions.join(" ");
        if text == "[*]CC([*])[*]" {
            assert!(repair.contains("RepeatUnit::new"), "{repair}");
            let typed = molecule
                .graph()
                .attachment_sites()
                .into_iter()
                .map(|v| (v, SiteType::Dollar));
            let unit =
                RepeatUnit::new(molecule, typed).expect("the proposed construction must work");
            assert_eq!(unit.sites().len(), 3);
        } else {
            assert!(!repair.contains("RepeatUnit::new"), "{text}: {repair}");
            if sites < 2 {
                assert!(repair.contains("boundaries"), "{text}: {repair}");
            } else {
                assert!(
                    repair.contains("Preserve the original bond order"),
                    "{text}: {repair}"
                );
            }
        }
        assert!(
            refusal.reason.contains(&sites.to_string()),
            "{text}: {refusal}"
        );
    }
}

#[test]
fn from_psmiles_passes_the_size_cap_through() {
    let text = format!("[*]{}[*]", "C".repeat(201));
    let refusal = RepeatUnit::from_psmiles(read_smiles(&text).unwrap()).unwrap_err();
    assert_eq!(refusal.code, Code::Graph(IoCode::GraphSizeCap), "{refusal}");
    // At the cap the unit builds.
    let text = format!("[*]{}[*]", "C".repeat(200));
    assert!(RepeatUnit::from_psmiles(read_smiles(&text).unwrap()).is_ok());
}

#[test]
fn from_psmiles_accepts_polymetrix_divalent_cadmium_polyurethanes() {
    // PolyMetriX (10.5281/zenodo.15210035) rows 3347 and 3501: divalent O-[Cd]-O dicarboxylate
    // links in polyurethane repeat units; both parse cleanly end-to-end once Cd 0 2 MET is present.
    let cases = [
        "[*]NC(=O)OCCCCCOC(=O)c1ccccc1C(=O)O[Cd]OC(=O)c1ccccc1C(=O)OCCCCCOC(=O)Nc1ccc(C)c([*])c1",
        "[*]NCCCCCCNC(=O)OCCCCCOC(=O)c1ccccc1C(=O)O[Cd]OC(=O)c1ccccc1C(=O)OCCCCCOC([*])=O",
    ];
    for smi in cases {
        let mol = read_smiles(smi).unwrap_or_else(|r| panic!("{smi}: {r}"));
        let unit = RepeatUnit::from_psmiles(mol.clone()).unwrap_or_else(|r| panic!("{smi}: {r}"));
        let types: Vec<SiteType> = unit.sites().values().copied().collect();
        assert_eq!(types, [SiteType::Lt, SiteType::Gt], "{smi}");
        let written = fchem_molgraph::write_smiles(&mol, fchem_molgraph::AromaticForm::Perceived)
            .expect("write smiles");
        let reread = read_smiles(&written.text).expect("reread smiles");
        assert_eq!(mol.id().unwrap(), reread.id().unwrap(), "{smi}");
    }
}
