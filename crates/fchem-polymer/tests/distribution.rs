use fchem_elements::{Rational, RefusalCode};
use fchem_molgraph::smiles::parse_repeat_unit;
use fchem_polymer::{
    DistributionBasis::{self, Number, Weight},
    EndGroups, MAX_MOLAR_MASS_BINS, MolarMassBin, MolarMassMoments, PolymerSpec,
};

fn bin(mass: &str, fraction: &str) -> MolarMassBin {
    MolarMassBin {
        molar_mass_g_mol: mass.parse().unwrap(),
        fraction: fraction.parse().unwrap(),
    }
}

fn moments(bins: Vec<MolarMassBin>, basis: DistributionBasis) -> MolarMassMoments {
    MolarMassMoments::from_bins(bins, basis, "fixture", "declared calibration").unwrap()
}

fn spec(mwd: MolarMassMoments) -> PolymerSpec {
    PolymerSpec::linear_homopolymer(parse_repeat_unit("*CC*").unwrap(), EndGroups::Unknown, mwd)
        .unwrap()
}

#[test]
fn number_and_weight_populations_of_the_same_chains_agree() {
    // One 100 and one 300 g/mol molecule: mass fractions 1/4 and 3/4.
    let n = moments(vec![bin("100", "1/2"), bin("300", "1/2")], Number);
    let w = moments(vec![bin("100", "1/4"), bin("300", "3/4")], Weight);
    for m in [&n, &w] {
        assert_eq!(m.mn_g_mol(), Rational::integer(200));
        assert_eq!(m.mw_g_mol(), Rational::integer(250));
        assert_eq!(m.dispersity(), Rational::new(5, 4).unwrap());
    }
    assert_ne!(spec(n).id().unwrap(), spec(w).id().unwrap());
}

#[test]
fn distinct_shapes_with_identical_moments_retain_distinct_record_ids() {
    let a = spec(moments(vec![bin("2", "1/2"), bin("4", "1/2")], Number));
    let b = spec(moments(
        vec![bin("1", "1/8"), bin("3", "3/4"), bin("5", "1/8")],
        Number,
    ));
    let reordered = spec(moments(vec![bin("4", "1/2"), bin("2", "1/2")], Number));
    let plain = spec(
        MolarMassMoments::new(
            Rational::integer(3),
            Rational::new(10, 3).unwrap(),
            Number,
            "fixture",
            "declared calibration",
        )
        .unwrap(),
    );
    for s in [&a, &b] {
        assert_eq!(s.moments().mn_g_mol(), plain.moments().mn_g_mol());
        assert_eq!(s.moments().mw_g_mol(), plain.moments().mw_g_mol());
        assert_ne!(s.id().unwrap(), plain.id().unwrap());
    }
    assert_eq!(a.id().unwrap(), reordered.id().unwrap());
    assert_ne!(a.id().unwrap(), b.id().unwrap());
    assert!(plain.moments().bins().is_none());
}

#[test]
fn invalid_tables_refuse_without_merging_or_renormalizing() {
    for bins in [
        vec![],
        vec![bin("1", "1"); MAX_MOLAR_MASS_BINS + 1],
        vec![bin("1", "1/2"), bin("1", "1/2")],
        vec![bin("1", "1/2")],
        vec![bin("1", "0"), bin("2", "1")],
        vec![bin("-1", "1")],
        vec![bin("0", "1")],
        vec![bin("1", "-1"), bin("2", "2")],
        vec![bin("1", "3/4"), bin("2", "3/4")],
    ] {
        let err = MolarMassMoments::from_bins(bins, Number, "fixture", "declared").unwrap_err();
        assert_eq!(err.code, RefusalCode::MwdInvalid);
    }
}

#[test]
fn a_single_bin_handles_full_width_molar_mass_without_squaring() {
    for basis in [Number, Weight] {
        let m = moments(vec![bin(&i128::MAX.to_string(), "1")], basis);
        assert_eq!(m.mn_g_mol(), Rational::integer(i128::MAX));
        assert_eq!(m.mw_g_mol(), m.mn_g_mol());
        assert_eq!(m.dispersity(), Rational::ONE);
    }
}
