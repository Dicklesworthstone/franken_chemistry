//! Finite-film checks against independently evaluated image-series oracles.
use fchem_claim::slot::{AxisId, ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame};
use fchem_elements::enclosure::Interval;
use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::migration::{
    ConstantDiffusion, Face, FixedDomain, MobileOrigin, MobileSpecies, MobileSpeciesInventory,
    SinkExperiment, SinkModel, accumulate, point_accumulation,
};

fn q(value: &str) -> Rational {
    value.parse().unwrap()
}
fn r(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(q(lo), q(hi)).unwrap()
}
fn bin(id: &str, mass: RationalInterval, d: RationalInterval) -> MobileSpecies {
    MobileSpecies::new(
        id,
        MobileOrigin::ChemicalSol,
        mass,
        ConstantDiffusion::new(
            DiffusionSpec::new(
                DiffusionKind::FickMutual,
                FluxFrame::Polymer,
                ConcentrationBasis::MassPerCurrentVolume,
                ["T", "c", "state"]
                    .map(|s| AxisId::new(s).unwrap())
                    .to_vec(),
            )
            .unwrap(),
            QuantityInput::illustrative(d, "synthetic constant mutual diffusivity").unwrap(),
            r("280", "320"),
            r("0", "1000"),
            "dry".into(),
            "constant over the full synthetic depletion range".into(),
        )
        .unwrap(),
        "named synthetic nonreacting mass bin",
        "no reaction or binding in this control",
    )
    .unwrap()
}
fn inventory(bins: Vec<MobileSpecies>) -> MobileSpeciesInventory {
    MobileSpeciesInventory::new(q("1"), r("0.05", "0.05"), bins, "synthetic film").unwrap()
}
fn one_bin(d: RationalInterval) -> MobileSpeciesInventory {
    inventory(vec![bin("mobile", r("0.05", "0.05"), d)])
}
fn experiment(thickness: &str, area: &str) -> SinkExperiment {
    SinkExperiment::finite_slab(
        q(area),
        q(thickness),
        q("298"),
        "dry".into(),
        Face::Top,
        FixedDomain::new(q("1"), r("1", "1"), q("0"), "fixed volume".into()).unwrap(),
        "uniform film, absorbing top face and reflecting substrate".into(),
    )
    .unwrap()
}

#[test]
fn finite_slab_encloses_independent_high_precision_image_series() {
    // These decimal values were evaluated at 80 digits with the independent
    // image representation, not by this implementation's eigenfunction series:
    // F=2sqrt(q/pi)+4 sum_{k>=1}(-1)^k[sqrt(q/pi)e^(-k²/q)-k erfc(k/sqrt(q))].
    // Each input below has D=10^-6 m²/s, L=10^-3 m, so Fo equals time in seconds.
    let oracle = [
        ("1/64", "0.14104739588693907173701986288984766523"),
        ("0.02", "0.15957691216057307117597782600893238024"),
        ("0.1", "0.35682340045245404280947093138133006105"),
        ("0.5", "0.76395033074384881196903929827574874534"),
        ("1", "0.93125967846333370311406906224874776333"),
        ("5", "0.99999644453155050595785373289670069136"),
        ("10", "0.99999999998440435227744259150915754701"),
    ];
    let inventory = one_bin(r("0.000001", "0.000001"));
    let setup = experiment("0.001", "1");
    for (time, expected) in oracle {
        let expected: f64 = expected.parse().unwrap();
        let result = point_accumulation(&inventory, &setup, q(time)).unwrap();
        let fraction = result.species()[0].fraction_transferred();
        assert!(
            fraction.contains(expected),
            "Fo={time}: {fraction:?} expected {expected}"
        );
        assert!(fraction.width() < 2e-13, "Fo={time}: {fraction:?}");
        assert!((result.transferred_mass_kg() + result.bulk_mass_kg()).contains(0.05));
        assert!(!result.admitted());
        assert_eq!(result.experiment().model(), SinkModel::FiniteSlab);
        assert_eq!(result.experiment().max_fourier_number(), None);
    }
}

#[test]
fn early_limit_and_branch_boundary_have_no_cancellation_or_jump() {
    let inventory = one_bin(r("0.000001", "0.000001"));
    let setup = experiment("0.001", "1");
    let mut previous = 0.0;
    for time in [
        "0.000000000001",
        "0.000001",
        "0.01",
        "0.015624999",
        "0.015625",
        "0.015625001",
    ] {
        let result = accumulate(&inventory, &setup, q(time)).unwrap();
        let fraction = result.species()[0].fraction_transferred();
        let t: f64 = time.parse().unwrap();
        let early = 2.0 * (t / std::f64::consts::PI).sqrt();
        // The finite-boundary correction is below 1e-27 here; the independent
        // semi-infinite limit should therefore lie in the outward enclosure.
        assert!(fraction.contains(early), "{time}: {fraction:?} vs {early}");
        assert!(fraction.lo() > previous);
        assert!(fraction.width() < 2e-13 * early);
        previous = fraction.hi();
    }
}

#[test]
fn positive_retained_tail_survives_when_release_rounds_to_one() {
    let inventory = one_bin(r("0.000001", "0.000001"));
    let setup = experiment("0.001", "1");
    for (time, retained_fraction) in [
        ("25", "1.3162039182962418200311558099401645e-27"),
        ("100", "5.6353642503523014860736948705766735e-108"),
    ] {
        let retained_fraction: f64 = retained_fraction.parse().unwrap();
        let result = accumulate(&inventory, &setup, q(time)).unwrap();
        let bulk = result.species()[0].bulk_mass_kg();
        assert!(
            bulk.lo() > 0.0,
            "positive remaining inventory lost: {time} {bulk:?}"
        );
        assert!(bulk.contains(0.05 * retained_fraction), "{time}: {bulk:?}");
        assert!(bulk.width() / bulk.hi() < 1e-10);
        assert!(result.species()[0].fraction_transferred().hi() <= 1.0);
    }
}

#[test]
fn zero_and_uncertain_diffusion_preserve_the_immobile_population() {
    let setup = experiment("0.001", "1");
    let zero_time = accumulate(&one_bin(r("0.000001", "0.000001")), &setup, q("0")).unwrap();
    let immobile = accumulate(&one_bin(r("0", "0")), &setup, q("1000000")).unwrap();
    for result in [zero_time, immobile] {
        assert_eq!(
            result.species()[0].fraction_transferred(),
            Interval::point(0.0)
        );
        assert_eq!(result.transferred_mass_kg(), Interval::point(0.0));
        assert!(result.bulk_mass_kg().contains(0.05));
    }
    let uncertain = accumulate(&one_bin(r("0", "0.000001")), &setup, q("1")).unwrap();
    assert_eq!(uncertain.species()[0].fraction_transferred().lo(), 0.0);
    assert!(
        uncertain.species()[0]
            .fraction_transferred()
            .contains(0.9312596784633337)
    );
    assert!(uncertain.bulk_mass_kg().contains(0.05));
    assert!(uncertain.bulk_mass_kg().lo() > 0.0);
}

#[test]
fn shared_total_extrema_stay_coupled_through_depletion() {
    let unresolved = inventory(vec![
        bin("fast", r("0", "0.05"), r("0.000001", "0.000001")),
        bin("slow", r("0", "0.05"), r("0.00000001", "0.00000001")),
    ]);
    let setup = experiment("0.001", "1");
    let result = accumulate(&unresolved, &setup, q("1")).unwrap();
    let fast = accumulate(&one_bin(r("0.000001", "0.000001")), &setup, q("1")).unwrap();
    let slow = accumulate(&one_bin(r("0.00000001", "0.00000001")), &setup, q("1")).unwrap();
    let range = result.transferred_mass_kg();
    assert!(range.contains(fast.transferred_mass_kg().midpoint()));
    assert!(range.contains(slow.transferred_mass_kg().midpoint()));
    assert!((range.lo() - slow.transferred_mass_kg().lo()).abs() < 1e-14);
    assert!((range.hi() - fast.transferred_mass_kg().hi()).abs() < 1e-14);
    assert!(range.hi() < 0.05);
    assert!(result.assay_recommendation().unwrap().contains("LC-MS"));
    assert_eq!(
        point_accumulation(&unresolved, &setup, q("1"))
            .unwrap_err()
            .code,
        RefusalCode::SourceUnresolved
    );
    // At full depletion the two bins still share 0.05 kg, not 0.10 kg.
    let late = accumulate(&unresolved, &setup, q("10000")).unwrap();
    assert!(late.transferred_mass_kg().contains(0.05));
    assert!(late.transferred_mass_kg().width() < 1e-13);
}

#[test]
fn identical_bins_geometry_and_time_scalings_preserve_mass() {
    let d = r("0.000001", "0.000001");
    let whole = one_bin(d);
    let split = inventory(vec![
        bin("one", r("0.01", "0.01"), d),
        bin("two", r("0.04", "0.04"), d),
    ]);
    for time in ["0.01", "0.1", "1", "10"] {
        let baseline = accumulate(&whole, &experiment("0.001", "1"), q(time)).unwrap();
        let divided = accumulate(&split, &experiment("0.001", "1"), q(time)).unwrap();
        let scaled = accumulate(
            &whole,
            &experiment("0.002", "2"),
            q(time).checked_mul(q("4")).unwrap(),
        )
        .unwrap();
        for result in [&divided, &scaled] {
            assert!((result.transferred_mass_kg() - baseline.transferred_mass_kg()).contains(0.0));
            assert!((result.bulk_mass_kg() - baseline.bulk_mass_kg()).contains(0.0));
        }
        assert!(
            (scaled.accumulation_kg_m2() * Interval::point(2.0) - baseline.accumulation_kg_m2())
                .contains(0.0)
        );
        for row in divided.species() {
            let initial = row.initial_mass_kg().lo();
            let mass = initial.numerator() as f64 / initial.denominator() as f64;
            assert!((row.transferred_mass_kg() + row.bulk_mass_kg()).contains(mass));
        }
    }
}

#[test]
fn finite_model_is_explicit_and_preserves_physical_domain_refusals() {
    let setup = experiment("0.001", "1");
    let early = SinkExperiment::new(
        setup.area_m2(),
        setup.thickness_m(),
        setup.temperature_k(),
        setup.state().into(),
        setup.face(),
        q("0.01"),
        setup.kinematics().clone(),
        setup.source().into(),
    )
    .unwrap();
    let inventory = one_bin(r("0.000001", "0.000001"));
    assert_eq!(
        accumulate(&inventory, &early, q("1")).unwrap_err().code,
        RefusalCode::NetworkDomain
    );
    assert!(accumulate(&inventory, &setup, q("1")).is_ok());
    assert_eq!(
        accumulate(&inventory, &setup, q("-1")).unwrap_err().code,
        RefusalCode::NetworkDomain
    );
    // Changing the boundary model does not waive the full depletion-domain check.
    assert_eq!(
        accumulate(&inventory, &experiment("0.000001", "1"), q("1"))
            .unwrap_err()
            .code,
        RefusalCode::NetworkDomain
    );
}
