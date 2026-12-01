use fchem_elements::RefusalCode;
use fchem_molgraph::{BondOrder, MAX_ATOMS, MoleculeId, smiles};

fn id(s: &str) -> MoleculeId {
    smiles::parse(s).unwrap().id().unwrap()
}

#[test]
fn alternative_traversals_resolve_to_the_same_ingredient() {
    for (a, b) in [
        ("OCCCCO", "C(CCO)CO"),     // 1,4-butanediol
        ("OCC(O)CO", "C(C(O)CO)O"), // glycerol
        ("OCCNCCO", "N(CCO)CCO"),   // diethanolamine
        ("O=C=NCCCCCCN=C=O", "C(CCCN=C=O)CCN=C=O"),
        ("CC(=O)[O-].[NH4+]", "[NH4+].[O-]C(C)=O"),
    ] {
        assert_eq!(id(a), id(b), "{a} vs {b}");
    }
    assert_ne!(id("CCO"), id("COC"));
    assert_ne!(id("CCO"), id("CCO.O"));
}

#[test]
fn bracket_hydrogens_are_declared_and_unbracketed_hydrogens_are_inferred() {
    for s in ["[CH4]", "[H]C", "[H][CH2][H]"] {
        assert_eq!(id(s), id("C"));
    }
    assert_eq!(id("O"), id("[H][OH]"));
    assert_eq!(id("Cl"), id("[ClH]"));
    for s in ["[C]", "[CH3]", "C[O]", "[NH3+]", "C(C)(C)(C)(C)C"] {
        assert_eq!(
            smiles::parse(s).unwrap_err().code,
            RefusalCode::SmilesValence,
            "{s}"
        );
    }
    assert_ne!(id("[2H]O"), id("O"));
    let deoa = smiles::parse("OCCNCCO").unwrap();
    assert_eq!(deoa.atoms().iter().map(|a| a.hydrogens).sum::<u8>(), 11);
    assert_eq!(deoa.atoms()[3].hydrogens, 1);
    assert_eq!(
        smiles::parse("C#N").unwrap().bonds()[0].order,
        BondOrder::Triple
    );
}

#[test]
fn bracket_isotopes_charges_and_disconnected_species_survive() {
    assert_ne!(id("[13CH4]"), id("[12CH4]"));
    assert_ne!(id("[H+]"), id("[H-]"));
    assert_eq!(id("[NH4+]"), id("[NH4+1]"));
    assert_ne!(id("[2H][H]"), id("[H][H]"));
    assert_eq!(smiles::parse("[Cl-].[H+]").unwrap().bonds().len(), 0);
    assert_eq!(
        smiles::parse("[65535CH4]").unwrap().atoms()[0].isotope,
        Some(65535)
    );
}

#[test]
fn refuses_invalid_grammar_and_unrepresented_identity_fields() {
    for s in [
        "",
        " ",
        "CO ethanol",
        "-C",
        "C.",
        ".C",
        "C..N",
        "C.C.",
        ".",
        "C()",
        "C(O",
        "C)O",
        "C=(O)",
        "C(-)",
        "C((O))",
        "C=",
        "C=-O",
        "[HH]",
        "[H",
        "[]",
        "[CH00]",
        "[C+H2]",
        "C\0",
        "[Xx]",
    ] {
        assert_eq!(
            smiles::parse(s).unwrap_err().code,
            RefusalCode::SmilesSyntax,
            "{s:?}"
        );
    }
    for s in [
        "c1ccccc1",
        "C1CCCCC1",
        "F/C=C/F",
        "C[C@H](O)F",
        "*CC*",
        "[CH4:17]",
        "P",
        "[Na+]",
        "[65536CH4]",
    ] {
        assert_eq!(
            smiles::parse(s).unwrap_err().code,
            RefusalCode::SmilesUnsupported,
            "{s}"
        );
    }
    for byte in 0u8..=255 {
        let _ = smiles::parse_bytes(&[b'C', byte, b'N']);
    }
    assert!(smiles::parse_bytes(&[0xff]).is_err());
    assert!(smiles::parse(&"C".repeat(MAX_ATOMS)).is_ok());
    assert_eq!(
        smiles::parse(&"C".repeat(MAX_ATOMS + 1)).unwrap_err().code,
        RefusalCode::GraphSizeCap
    );
    assert!(smiles::parse(&"(".repeat(smiles::MAX_SMILES_BYTES + 1)).is_err());
}

#[test]
fn plain_writer_preserves_connectivity_and_every_supported_label() {
    for input in [
        "OCCCCO",
        "OCC(O)CO",
        "O=C=NCCCCCCN=C=O",
        "OCCNCCO",
        "[65535CH3]C#N",
        "CC(=O)[O-].[NH4+]",
        "[H+].[Cl-]",
        "[2H]O[3H]",
        "[H][H]",
        "[2H][H]",
        "C(C)(C)(C)C",
        "FC(Br)(Cl)I",
        "[OH3+]",
        "[NH2-]",
    ] {
        let first = smiles::parse(input).unwrap();
        let written = smiles::write(&first);
        assert_eq!(first.id().unwrap(), id(&written), "{input} -> {written}");
    }
    for size in 1..=MAX_ATOMS {
        let chain = "C".repeat(size);
        let first = smiles::parse(&chain).unwrap();
        assert_eq!(first.id().unwrap(), id(&smiles::write(&first)));
    }
}
