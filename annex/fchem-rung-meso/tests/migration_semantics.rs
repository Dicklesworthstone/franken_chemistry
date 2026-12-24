//! Physical diffusion semantics and fixed-domain approximation controls.
use fchem_claim::slot::{AxisId, ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame};
use fchem_elements::enclosure::Interval;
use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::migration::{ConstantDiffusion, FixedDomain};
fn q(v: &str) -> Rational {
    v.parse().unwrap()
}
fn range(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(q(lo), q(hi)).unwrap()
}
fn spec(k: DiffusionKind, f: FluxFrame, b: ConcentrationBasis) -> DiffusionSpec {
    DiffusionSpec::new(
        k,
        f,
        b,
        ["T", "c", "state"]
            .map(|s| AxisId::new(s).unwrap())
            .to_vec(),
    )
    .unwrap()
}
fn material() -> QuantityInput {
    QuantityInput::illustrative(
        range("0.0000000000001", "0.0000000000002"),
        "synthetic mutual-D range",
    )
    .unwrap()
}
fn provider(s: DiffusionSpec, d: QuantityInput) -> fchem_elements::Result<ConstantDiffusion> {
    ConstantDiffusion::new(
        s,
        d,
        range("290", "310"),
        range("0", "100"),
        "cured-film".into(),
        "constant coefficient over the full supported depletion region".into(),
    )
}
fn valid() -> ConstantDiffusion {
    provider(
        spec(
            DiffusionKind::FickMutual,
            FluxFrame::Polymer,
            ConcentrationBasis::MassPerCurrentVolume,
        ),
        material(),
    )
    .unwrap()
}
#[test]
fn every_unsupported_diffusion_kind_frame_and_basis_is_refused() {
    for k in [
        DiffusionKind::SelfTracer,
        DiffusionKind::MaxwellStefan,
        DiffusionKind::Onsager,
    ] {
        assert_eq!(
            provider(
                spec(
                    k,
                    FluxFrame::Polymer,
                    ConcentrationBasis::MassPerCurrentVolume
                ),
                material()
            )
            .unwrap_err()
            .code,
            RefusalCode::DiffusionKind
        );
    }
    for f in [FluxFrame::Volume, FluxFrame::Mass, FluxFrame::Molar] {
        assert_eq!(
            provider(
                spec(
                    DiffusionKind::FickMutual,
                    f,
                    ConcentrationBasis::MassPerCurrentVolume
                ),
                material()
            )
            .unwrap_err()
            .code,
            RefusalCode::DiffusionKind
        );
    }
    for b in [
        ConcentrationBasis::MassFraction,
        ConcentrationBasis::VolumeFraction,
    ] {
        assert_eq!(
            provider(
                spec(DiffusionKind::FickMutual, FluxFrame::Polymer, b),
                material()
            )
            .unwrap_err()
            .code,
            RefusalCode::DiffusionKind
        );
    }
}
#[test]
fn provider_retains_source_and_requires_full_depletion_domain_and_state() {
    let d = valid();
    assert_eq!(d.d_m2_s(), &material());
    assert_eq!(d.valid_temperature_k(), range("290", "310"));
    assert_eq!(d.valid_concentration_kg_m3(), range("0", "100"));
    assert_eq!(
        d.spec()
            .dependence()
            .iter()
            .map(AxisId::as_str)
            .collect::<Vec<_>>(),
        vec!["T", "c", "state"]
    );
    assert!(!d.admitted());
    d.validate_query(q("300"), Interval::new(0.0, 50.0), "cured-film")
        .unwrap();
    // Each refusal names the part that is outside, with both ranges.
    for (t, c, state, reason) in [
        (
            "280",
            "50",
            "cured-film",
            "280 K is outside the constant-D declaration, which covers 290 to 310 K",
        ),
        (
            "300",
            "101",
            "cured-film",
            "a concentration of 0 to 101 kg/m³ is outside the constant-D declaration, which covers 0 to 100 kg/m³",
        ),
        (
            "300",
            "50",
            "uncured-film",
            "the state \"uncured-film\" is outside the constant-D declaration, which is for \"cured-film\"",
        ),
    ] {
        let rounded = d.validate_query(q(t), Interval::new(0.0, c.parse().unwrap()), state);
        let exact = d.validate_query_exact(q(t), range("0", c), state);
        for refused in [rounded, exact] {
            let refused = refused.unwrap_err();
            assert_eq!(refused.code, RefusalCode::NetworkDomain);
            assert_eq!(refused.reason, reason);
        }
    }
    let truncated = ConstantDiffusion::new(
        d.spec().clone(),
        material(),
        range("290", "310"),
        range("1", "100"),
        "cured-film".into(),
        "does not cover sink depletion".into(),
    )
    .unwrap();
    assert!(
        truncated
            .validate_query(q("300"), Interval::new(0.0, 50.0), "cured-film")
            .is_err()
    );
}
#[test]
fn bare_command_and_negative_diffusion_never_become_material_models() {
    for input in [
        QuantityInput::command(q("1")),
        QuantityInput::illustrative(range("-1", "1"), "unsupported backward diffusion").unwrap(),
    ] {
        assert_eq!(
            provider(valid().spec().clone(), input).unwrap_err().code,
            RefusalCode::DiffusionKind
        );
    }
    let zero = QuantityInput::illustrative(range("0", "0"), "immobile-bin premise").unwrap();
    assert!(provider(valid().spec().clone(), zero).is_ok());
    assert!(
        DiffusionSpec::new(
            DiffusionKind::FickMutual,
            FluxFrame::Polymer,
            ConcentrationBasis::MassPerCurrentVolume,
            vec![AxisId::new("T").unwrap()]
        )
        .is_err()
    );
    let extra_axis = DiffusionSpec::new(
        DiffusionKind::FickMutual,
        FluxFrame::Polymer,
        ConcentrationBasis::MassPerCurrentVolume,
        ["T", "c", "state", "humidity"]
            .map(|s| AxisId::new(s).unwrap())
            .to_vec(),
    )
    .unwrap();
    assert_eq!(
        provider(extra_axis, material()).unwrap_err().code,
        RefusalCode::DiffusionKind
    );
}
#[test]
fn fixed_domain_reports_exact_dilution_floor_for_expansion_and_contraction() {
    for (lo, hi, bound, expected) in [
        ("1", "3/2", "1/3", "1/3"),
        ("1", "2", "1/2", "1/2"),
        ("3/4", "1", "1/3", "1/3"),
        ("1", "1", "0", "0"),
    ] {
        let d = FixedDomain::new(
            q("1"),
            range(lo, hi),
            q(bound),
            "declared swelling history".into(),
        )
        .unwrap();
        assert_eq!(d.relative_error_bound(), q(expected));
        assert_eq!(d.j_support(), range(lo, hi));
        assert_eq!(d.initial_j(), q("1"));
    }
}
#[test]
fn tightening_fixed_domain_bound_never_silently_accepts_swelling() {
    for bound in ["0", "1/10", "49/100"] {
        assert_eq!(
            FixedDomain::new(
                q("1"),
                range("1", "2"),
                q(bound),
                "declared doubling".into()
            )
            .unwrap_err()
            .code,
            RefusalCode::TransportKinematics
        );
    }
    for (i, lo, hi, b, s) in [
        ("0", "0", "1", "1/2", "bad J"),
        ("1", "3/2", "2", "1/2", "omitted initial state"),
        ("1", "1", "1", "1", "unbounded approximation"),
        ("1", "1", "1", "0", ""),
    ] {
        assert_eq!(
            FixedDomain::new(q(i), range(lo, hi), q(b), s.into())
                .unwrap_err()
                .code,
            RefusalCode::TransportKinematics
        );
    }
}
