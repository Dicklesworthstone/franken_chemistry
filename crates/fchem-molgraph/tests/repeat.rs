use fchem_elements::{Element, RefusalCode};
use fchem_molgraph::{Atom, AttachmentSite, Bond, BondOrder, MAX_ATOMS, Molecule, RepeatUnit};

fn atom(symbol: &str, hydrogens: u8) -> Atom {
    Atom {
        element: Element::parse(symbol).unwrap(),
        isotope: None,
        charge: 0,
        hydrogens,
    }
}

fn bond(a: usize, b: usize) -> Bond {
    Bond {
        a,
        b,
        order: BondOrder::Single,
    }
}
fn site(atom: usize) -> AttachmentSite {
    AttachmentSite { atom }
}

#[test]
fn anonymous_ports_participate_in_valence_and_identity() {
    let a = RepeatUnit::new(
        vec![atom("C", 2), atom("C", 2)],
        vec![bond(0, 1)],
        vec![site(0), site(1)],
    )
    .unwrap();
    let reversed = RepeatUnit::new(
        vec![atom("C", 2), atom("C", 2)],
        vec![bond(1, 0)],
        vec![site(1), site(0)],
    )
    .unwrap();
    assert_eq!(a.id().unwrap(), reversed.id().unwrap());
    let geminal = RepeatUnit::new(
        vec![atom("C", 1), atom("C", 3)],
        vec![bond(0, 1)],
        vec![site(0), site(0)],
    )
    .unwrap();
    assert_ne!(a.id().unwrap(), geminal.id().unwrap());
    let ethane = Molecule::new(vec![atom("C", 3), atom("C", 3)], vec![bond(0, 1)]).unwrap();
    assert_ne!(a.id().unwrap(), ethane.id().unwrap());
    assert_eq!(a.atoms().len(), 2);
    assert_eq!(a.sites().len(), 2);
}

#[test]
fn hydrogen_normalization_reindexes_sites_without_moving_them() {
    let explicit = RepeatUnit::new(
        vec![atom("H", 0), atom("C", 1), atom("O", 0)],
        vec![bond(0, 1), bond(1, 2)],
        vec![site(1), site(2)],
    )
    .unwrap();
    let implicit = RepeatUnit::new(
        vec![atom("O", 0), atom("C", 2)],
        vec![bond(0, 1)],
        vec![site(1), site(0)],
    )
    .unwrap();
    assert_eq!(explicit.sites(), &[site(0), site(1)]);
    assert_eq!(explicit, implicit);
    assert_eq!(explicit.id().unwrap(), implicit.id().unwrap());
}

#[test]
fn repeated_sites_are_never_mistaken_for_atoms_or_hidden_hydrogens() {
    assert_eq!(
        RepeatUnit::new(vec![atom("C", 4)], vec![], vec![site(0)])
            .unwrap_err()
            .code,
        RefusalCode::SmilesValence
    );
    assert_eq!(
        RepeatUnit::new(vec![atom("C", 4)], vec![], vec![])
            .unwrap_err()
            .code,
        RefusalCode::SmilesSyntax
    );
    assert_eq!(
        RepeatUnit::new(vec![atom("C", 3)], vec![], vec![site(10)])
            .unwrap_err()
            .code,
        RefusalCode::SmilesSyntax
    );
    assert_eq!(
        RepeatUnit::new(vec![atom("H", 0)], vec![], vec![site(0)])
            .unwrap_err()
            .code,
        RefusalCode::SmilesUnsupported
    );
    assert_eq!(
        RepeatUnit::new(vec![atom("C", 3), atom("O", 2)], vec![], vec![site(0)])
            .unwrap_err()
            .code,
        RefusalCode::SmilesUnsupported
    );
    assert_eq!(
        RepeatUnit::new(vec![atom("C", 0)], vec![], vec![site(0); MAX_ATOMS])
            .unwrap_err()
            .code,
        RefusalCode::GraphSizeCap
    );
}

#[test]
fn psmiles_round_trips_preserve_the_full_open_graph() {
    use fchem_molgraph::smiles::{parse, parse_repeat_unit, write_repeat_unit};
    for text in [
        "*CC*",
        "[*]CC[*]",
        "*C(*)C",
        "[H]C(*)(*)O",
        "*[13CH2]O*",
        "*C#C*",
        "O(*)",
        "*C(*)(*)*",
    ] {
        let unit = parse_repeat_unit(text).unwrap();
        let written = write_repeat_unit(&unit);
        assert_eq!(
            parse_repeat_unit(&written).unwrap().id().unwrap(),
            unit.id().unwrap(),
            "{text} => {written}"
        );
        assert!(parse(text).is_err());
        assert!(parse(&written).is_err());
    }
    let ethylene = parse_repeat_unit("*CC*").unwrap();
    assert_eq!(ethylene, parse_repeat_unit("[*][CH2][CH2][*]").unwrap());
    assert_eq!(ethylene, parse_repeat_unit("C(C*)*").unwrap());
    assert_ne!(ethylene, parse_repeat_unit("C(C)(*)*").unwrap());
    for text in [
        "",
        "*",
        "**",
        "[*]",
        "C",
        "*CC.*O",
        "*.[CH4]",
        "C*C",
        "C=*",
        "C#*",
        "C[*:1]",
        "[1*]C",
        "C*O",
        "*[H]",
        "*1CC1",
        "*[C@H](Cl)F",
    ] {
        assert!(parse_repeat_unit(text).is_err(), "{text}");
    }
}
