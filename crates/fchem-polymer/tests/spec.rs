use fchem_elements::{Rational, RefusalCode};
use fchem_molgraph::smiles::parse_repeat_unit;
use fchem_polymer::{DistributionBasis, EndGroups, MolarMassMoments, PolymerSpec};

fn moments(
    mn: &str,
    mw: &str,
    basis: DistributionBasis,
    source: &str,
    calibration: &str,
) -> MolarMassMoments {
    MolarMassMoments::new(
        mn.parse().unwrap(),
        mw.parse().unwrap(),
        basis,
        source,
        calibration,
    )
    .unwrap()
}
fn nominal() -> MolarMassMoments {
    moments(
        "2000",
        "2500",
        DistributionBasis::Number,
        "fixture 1",
        "nominal specification",
    )
}
fn spec(repeat: &str, ends: EndGroups, moments: MolarMassMoments) -> PolymerSpec {
    PolymerSpec::linear_homopolymer(parse_repeat_unit(repeat).unwrap(), ends, moments).unwrap()
}

#[test]
fn identity_retains_repeat_termini_and_source_specific_moments() {
    let base = spec("*CCO*", EndGroups::Unknown, nominal());
    let id = base.id().unwrap();
    assert_eq!(
        id,
        spec("*OCC*", EndGroups::Unknown, nominal()).id().unwrap()
    );
    assert!(id.display().starts_with("fchem:polymer:"));
    assert_eq!(base.moments().dispersity(), Rational::new(5, 4).unwrap());
    for different in [
        spec("*CCC*", EndGroups::Unknown, nominal()),
        spec(
            "*CCO*",
            EndGroups::UnassignedPair(
                parse_repeat_unit("*C").unwrap(),
                parse_repeat_unit("*O").unwrap(),
            ),
            nominal(),
        ),
        spec(
            "*CCO*",
            EndGroups::Unknown,
            moments(
                "2000",
                "2500",
                DistributionBasis::Weight,
                "fixture 1",
                "nominal specification",
            ),
        ),
        spec(
            "*CCO*",
            EndGroups::Unknown,
            moments(
                "2000",
                "2500",
                DistributionBasis::Number,
                "fixture 2",
                "nominal specification",
            ),
        ),
        spec(
            "*CCO*",
            EndGroups::Unknown,
            moments(
                "2000",
                "2500",
                DistributionBasis::Number,
                "fixture 1",
                "SEC standard",
            ),
        ),
        spec(
            "*CCO*",
            EndGroups::Unknown,
            moments(
                "2000",
                "2501",
                DistributionBasis::Number,
                "fixture 1",
                "nominal specification",
            ),
        ),
    ] {
        assert_ne!(id, different.id().unwrap());
    }
}
#[test]
fn unassigned_end_groups_are_a_multiset() {
    let methyl = parse_repeat_unit("*C").unwrap();
    let hydroxyl = parse_repeat_unit("*O").unwrap();
    let forward = spec(
        "*CC*",
        EndGroups::UnassignedPair(methyl.clone(), hydroxyl.clone()),
        nominal(),
    );
    let reversed = spec(
        "*CC*",
        EndGroups::UnassignedPair(hydroxyl.clone(), methyl),
        nominal(),
    );
    assert_eq!(forward, reversed);
    assert_eq!(forward.id().unwrap(), reversed.id().unwrap());
    assert_ne!(
        forward.id().unwrap(),
        spec(
            "*CC*",
            EndGroups::UnassignedPair(hydroxyl.clone(), hydroxyl),
            nominal()
        )
        .id()
        .unwrap()
    );
}
#[test]
fn invalid_moments_and_invalid_topologies_fail_closed() {
    for (mn, mw) in [(0, 1), (-2, 0), (2, 1)] {
        let r = MolarMassMoments::new(
            Rational::integer(mn),
            Rational::integer(mw),
            DistributionBasis::Weight,
            "source",
            "nominal",
        );
        assert_eq!(r.unwrap_err().code, RefusalCode::MwdInvalid);
    }
    for (source, cal) in [
        ("", "nominal"),
        ("source", "  "),
        ("source\nrow", "nominal"),
    ] {
        assert_eq!(
            MolarMassMoments::new(
                Rational::ONE,
                Rational::ONE,
                DistributionBasis::Number,
                source,
                cal
            )
            .unwrap_err()
            .code,
            RefusalCode::MwdInvalid
        );
    }
    let mono = moments(
        "1/2",
        "1/2",
        DistributionBasis::Number,
        "fixture",
        "not stated",
    );
    assert_eq!(mono.dispersity(), Rational::ONE);
    let ratio_overflow = MolarMassMoments::new(
        Rational::new(1, i128::MAX).unwrap(),
        Rational::integer(i128::MAX),
        DistributionBasis::Number,
        "fixture",
        "nominal",
    );
    assert_eq!(ratio_overflow.unwrap_err().code, RefusalCode::Overflow);
    for repeat in ["*CC", "*C(*)C*"] {
        let r = PolymerSpec::linear_homopolymer(
            parse_repeat_unit(repeat).unwrap(),
            EndGroups::Unknown,
            nominal(),
        );
        assert_eq!(r.unwrap_err().code, RefusalCode::SmilesUnsupported);
    }
    let invalid_cap = EndGroups::UnassignedPair(
        parse_repeat_unit("*CC*").unwrap(),
        parse_repeat_unit("*C").unwrap(),
    );
    assert_eq!(
        PolymerSpec::linear_homopolymer(parse_repeat_unit("*CC*").unwrap(), invalid_cap, nominal())
            .unwrap_err()
            .code,
        RefusalCode::SmilesUnsupported
    );
}
#[test]
fn source_basis_does_not_reinterpret_number_or_weight_average() {
    let a = moments(
        "100.25",
        "250.625",
        DistributionBasis::Weight,
        "fixture",
        "calibration-a",
    );
    assert_eq!(a.mn_g_mol(), Rational::new(401, 4).unwrap());
    assert_eq!(a.mw_g_mol(), Rational::new(2005, 8).unwrap());
    assert_eq!(a.dispersity(), Rational::new(5, 2).unwrap());
    assert_eq!(a.basis(), DistributionBasis::Weight);
    assert_eq!(a.source(), "fixture");
    assert_eq!(a.calibration(), "calibration-a");
}
