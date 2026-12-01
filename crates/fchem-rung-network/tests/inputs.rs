use fchem_elements::{Rational as R, RationalInterval as I, RefusalCode};
use fchem_formulation::QuantityInput;
use fchem_rung_network::{NetworkInput, NetworkSpecies};

fn q(s: &str) -> R {
    s.parse().unwrap()
}
fn input(
    a: Vec<NetworkSpecies>,
    b: Vec<NetworkSpecies>,
    lo: &str,
    hi: &str,
) -> fchem_elements::Result<NetworkInput> {
    NetworkInput::new(
        a,
        b,
        QuantityInput::illustrative(
            I::new(q(lo), q(hi)).unwrap(),
            "counted synthetic populations",
        )
        .unwrap(),
    )
}
fn species(name: &str, f: u32, n: &str, m: &str) -> NetworkSpecies {
    NetworkSpecies::new(name, f, q(n), q(m)).unwrap()
}

#[test]
fn functionality_uses_groups_and_species_mass_uses_grams() {
    let a = vec![
        species("diol", 2, "2", "70"),
        species("triol", 3, "1", "10"),
    ];
    let b = vec![species("iso", 2, "7/2", "20")];
    let net = input(a, b, "0", "1").unwrap();
    assert_eq!(net.side_a().number_average(), q("7/3"));
    assert_eq!(net.side_a().group_average(), q("17/7"));
    assert_eq!(net.side_a().number_fractions()[&3], q("1/3"));
    assert_eq!(net.side_a().groups()[&3], q("3/7"));
    assert_eq!(net.mass_fraction("triol").unwrap(), q("1/10"));
    assert_eq!(net.side_a().group_mol(), q("7"));
    assert_eq!(net.side_b().molecule_mol(), q("7/2"));
    assert_eq!(net.ratio_a_to_b(), R::ONE);
}

#[test]
fn conversion_keeps_its_family_when_a_groups_are_in_excess() {
    let a = vec![species("a", 2, "2", "30")];
    let b = vec![species("b", 2, "1", "20")];
    let good = input(a.clone(), b.clone(), "0.1", "0.5").unwrap();
    assert_eq!(good.ratio_a_to_b(), q("2"));
    assert_eq!(good.conversion_b(), I::new(q("0.2"), R::ONE).unwrap());
    assert!(input(a.clone(), b.clone(), "0", "0.50001").is_err());
    assert_eq!(
        NetworkInput::new(a, b, QuantityInput::command(q("0.2")))
            .unwrap_err()
            .code,
        RefusalCode::NetworkDomain
    );
}

#[test]
fn ordering_zero_populations_and_inert_species_keep_a_consistent_inventory() {
    let a = vec![
        species("a", 2, "2", "20"),
        species("inert", 0, "1", "50"),
        species("zero", 7, "0", "0"),
    ];
    let b = vec![species("b", 2, "2", "20")];
    let net = input(a.clone(), b.clone(), "0", "1").unwrap();
    let mut reordered = a;
    reordered.reverse();
    assert_eq!(net, input(reordered, b, "0", "1").unwrap());
    assert_eq!(net.side_a().number_average(), q("4/3"));
    assert_eq!(net.side_a().group_average(), q("2"));
    assert!(!net.side_a().groups().contains_key(&0));
    assert_eq!(net.mass_fraction("zero").unwrap(), R::ZERO);
    assert_eq!(net.total_mass_g(), q("90"));
    assert!(net.mass_fraction("missing").is_err());
}

#[test]
fn malformed_populations_and_unsupported_conversion_are_refused() {
    for (f, n, m) in [(65, "1", "1"), (2, "-1", "1"), (2, "0", "1"), (2, "1", "0")] {
        assert!(NetworkSpecies::new("x", f, q(n), q(m)).is_err());
    }
    let a = vec![species("a", 2, "1", "1")];
    let b = vec![species("b", 2, "1", "1")];
    for (lo, hi) in [("-0.1", "0"), ("0", "1.1")] {
        assert!(input(a.clone(), b.clone(), lo, hi).is_err());
    }
    assert!(input(a.clone(), a, "0", "1").is_err());
    assert!(input(vec![species("inert", 0, "1", "1")], b, "0", "1").is_err());
}
