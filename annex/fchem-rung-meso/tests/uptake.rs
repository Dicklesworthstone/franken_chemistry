//! Controlled water uptake. All numbers are invented.
#![forbid(unsafe_code)]
use fchem_elements::{Rational as Q, RationalInterval as Range, RefusalCode};
use fchem_rung_meso::migration::uptake::{FitError, MAX_READINGS, Reading, Step};

fn kg(mg_millionths: i128) -> Q {
    Q::new(mg_millionths, 1_000_000_000_000).unwrap()
}
fn mass(center: i128, pad: i128) -> Range {
    Range::new(kg(center - pad), kg(center + pad)).unwrap()
}
fn equilibrium() -> Range {
    mass(104_000_000, 5000)
}

fn sample() -> Step {
    // 65-digit direct spectral sum. t=25 is in the production image regime.
    let rows = [
        (0, 100_000_000),
        (25, 100_225_676),
        (100, 100_451_352),
        (625, 101_128_379),
        (2500, 102_248_934),
        (10000, 103_725_039),
        (20000, 103_976_682),
        (36000, 103_999_550),
        (44000, 103_999_937),
        (50000, 103_999_986),
        (56000, 103_999_997),
    ];
    Step {
        temperature_k: Q::new(29815, 100).unwrap(),
        initial_rh: Q::ZERO,
        final_rh: Q::new(3, 4).unwrap(),
        thickness_m: Range::point(Q::new(1, 10_000).unwrap()),
        exposed_faces: 1,
        late_start_s: Q::integer(44000),
        max_abs_rate_kg_s: kg(2),
        readings: rows
            .into_iter()
            .map(|(time, x)| Reading {
                time_s: Q::integer(time),
                mass_kg: mass(x, if time == 0 { 5000 } else { 2000 }),
            })
            .collect(),
    }
}

#[test]
fn independent_polygon_clipping_limits_and_raw_rates() {
    let s = sample();
    let measured = s.summarize().unwrap();
    assert_eq!(measured.change_kg, mass(3_999_997, 7000));
    assert_eq!(measured.late_intervals, 2);
    assert_eq!(
        measured.worst_abs_rate_kg_s,
        kg(4049).checked_div(Q::integer(6000)).unwrap()
    );
    let fit = s.fit_constant_fick(equilibrium()).unwrap();
    let d = fit.apparent_mutual_m2_s;
    let low = 9.961381564242648e-13;
    let high = 1.0038700898890334e-12;
    assert!(d.lo() <= low && low - d.lo() < 1.1e-17, "{fit:?}");
    assert!(d.hi() >= high && d.hi() - high < 1.1e-17, "{fit:?}");
    assert!(fit.slow.rate_per_s < Q::new(1, 10000).unwrap());
    assert!(fit.fast.rate_per_s > Q::new(1, 10000).unwrap());
    for w in [fit.slow, fit.fast] {
        assert!(s.readings[0].mass_kg.contains(w.initial_kg));
        assert!(equilibrium().contains(w.equilibrium_kg));
    }
}

#[test]
fn face_count_and_thickness_scale_the_diffusivity_but_not_the_rate() {
    let mut s = sample();
    let a = s.fit_constant_fick(equilibrium()).unwrap();
    s.exposed_faces = 2;
    let b = s.fit_constant_fick(equilibrium()).unwrap();
    assert_eq!(a.rate_per_s, b.rate_per_s);
    assert!((b.apparent_mutual_m2_s.lo() * 4.0 / a.apparent_mutual_m2_s.lo() - 1.0).abs() < 1e-12);
    s.thickness_m = Range::new(Q::new(1, 10000).unwrap(), Q::new(2, 10000).unwrap()).unwrap();
    let c = s.fit_constant_fick(equilibrium()).unwrap();
    assert_eq!(a.rate_per_s, c.rate_per_s);
    assert_eq!(c.apparent_mutual_m2_s.lo(), b.apparent_mutual_m2_s.lo());
    assert!((c.apparent_mutual_m2_s.hi() / a.apparent_mutual_m2_s.hi() - 1.0).abs() < 1e-12);
}

#[test]
fn a_single_dry_mass_cannot_follow_these_otherwise_plausible_readings() {
    let mut s = sample();
    s.readings[0].mass_kg = mass(100_000_000, 50000);
    s.readings[1].mass_kg = mass(100_190_000, 1000);
    s.readings[2].mass_kg = mass(100_490_000, 1000);
    // F(4q) <= 2 F(q), so the initial mass must be <= 99.893 mg.
    // Individually these fit k=0.0001 with initial 99.96219 and 100.04356.
    assert!(s.summarize().unwrap().meets_rate_limit);
    assert!(
        matches!(s.fit_constant_fick(equilibrium()),Err(FitError::Refused(r)) if r.code == RefusalCode::NetworkDomain && r.reason.contains("no single"))
    );
}

#[test]
fn two_small_late_steps_are_required_even_if_their_net_change_is_zero() {
    let mut s = sample();
    s.max_abs_rate_kg_s = s.summarize().unwrap().worst_abs_rate_kg_s;
    assert!(s.summarize().unwrap().meets_rate_limit);
    s.readings[10].mass_kg = s.readings[8].mass_kg;
    s.readings[9].mass_kg = mass(104_020_000, 100);
    let m = s.summarize().unwrap();
    assert!(!m.meets_rate_limit);
    assert!(matches!(s.fit_constant_fick(equilibrium()),Err(FitError::NotEquilibrated(n)) if n==m));
    s.late_start_s = Q::integer(50000);
    assert!(s.summarize().is_err());
    s.late_start_s = Q::integer(44001);
    assert!(s.summarize().is_err());
}

#[test]
fn fast_saturation_and_unresolved_uptake_have_no_finite_fit() {
    for change in [0, 4_000_000] {
        let mut s = sample();
        for row in &mut s.readings[1..] {
            row.mass_kg = mass(100_000_000 + change, 500);
        }
        assert!(
            matches!(s.fit_constant_fick(equilibrium()),Err(FitError::Refused(r)) if r.code==RefusalCode::BoundUnproven)
        );
    }
    let mut s = sample();
    s.readings[3].mass_kg = mass(100_220_000, 100);
    assert!(
        matches!(s.fit_constant_fick(equilibrium()),Err(FitError::Refused(r)) if r.reason.contains("monotone"))
    );
    assert!(sample().fit_constant_fick(mass(100_000_000, 5000)).is_err());
}

#[test]
fn the_measurement_has_a_strict_domain_before_the_model_is_considered() {
    let original = sample();
    for invalid in 0..11 {
        let mut s = original.clone();
        match invalid {
            0 => s.temperature_k = Q::ZERO,
            1 => s.exposed_faces = 0,
            2 => s.exposed_faces = 3,
            3 => s.final_rh = Q::integer(2),
            4 => s.initial_rh = s.final_rh,
            5 => s.max_abs_rate_kg_s = kg(-1),
            6 => s.thickness_m = Range::point(Q::ZERO),
            7 => s.readings[0].time_s = Q::ONE,
            8 => s.readings[3].time_s = s.readings[2].time_s,
            9 => s.readings.resize(MAX_READINGS + 1, s.readings[0]),
            _ => s.readings.clear(),
        }
        assert!(s.summarize().is_err(), "{invalid}");
        assert!(s.fit_constant_fick(equilibrium()).is_err());
    }
}
