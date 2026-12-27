//! Closed-form checks independent of the virtual instrument's fixed-point response.
use fchem_elements::{Rational as R, RationalInterval as I};
use fchem_formulation::DscBranch;
use fchem_rung_meso::cli::dsc::execute;
use fchem_rung_meso::dsc::{COOLING_ERROR, DOMAIN, Direction, RATE_ERROR, Scan};

fn r(word: &str) -> R {
    word.parse().unwrap()
}

fn number(x: R) -> f64 {
    x.numerator() as f64 / x.denominator() as f64
}

fn inside(range: I, x: f64) {
    let eps = x.abs().max(1.0) * 1e-11;
    assert!(
        number(range.lo()) <= x + eps && number(range.hi()) >= x - eps,
        "{x} outside {range}"
    );
}

fn reference() -> Scan {
    Scan {
        direction: Direction::Heating,
        pcm_fraction: r("0.3"),
        mass_mg: r("10"),
        area_mm2: r("100"),
        rate_k_min: r("10"),
        through_k: r("313.15"),
        lag_s: r("30"),
        gain: R::ONE,
    }
}

#[test]
fn ideal_scan_closes_the_gf02a_coupon_through_the_existing_integrator() {
    let scan = Scan {
        lag_s: R::ZERO,
        ..reference()
    };
    let output = scan.run().unwrap();
    let trace = &output.trace;
    assert_eq!(trace.samples.len(), 49);
    assert_eq!(trace.samples.last().unwrap().time_s, r("120"));
    assert_eq!(trace.sample_mass_mg, I::point(r("3")));
    assert_eq!(trace.samples[0].baseline_mw, r("2.75"));
    assert_eq!(output.peak_excess_mw, I::point(r("25")));
    assert_eq!(output.peak_k, I::new(r("299.15"), r("303.15")).unwrap());
    assert_eq!(output.onset_k, I::point(r("299.15")));
    assert_eq!(
        output.integral,
        trace.integrate(DscBranch::Melting).unwrap()
    );
    assert_eq!(output.integral.omitted_j_per_g, I::point(R::ZERO));
    assert_eq!(output.integral.full_j_per_g, I::point(r("200")));
    assert_eq!(output.latent_j_g, I::point(r("60")));
    assert_eq!(output.sensible_j_g, r("33"));
    assert_eq!(output.total_j_g, I::point(r("93")));
    assert_eq!(output.latent_mj, I::point(r("600")));
    assert_eq!(output.latent_j_m2, I::point(r("6000")));
    // A dropped latent term would leave just 33 J/g.
    assert!(!output.total_j_g.contains(output.sensible_j_g));
    assert_ne!(output.integral.trapezoid_mj, r("600"));
}

#[test]
fn a_short_window_does_not_change_the_material_or_authorize_a_full_integral() {
    let full = reference().run().unwrap();
    let short = Scan {
        through_k: r("303.15"),
        ..reference()
    }
    .run()
    .unwrap();
    let slow = Scan {
        rate_k_min: r("2"),
        ..reference()
    }
    .run()
    .unwrap();
    assert_eq!(short.trace.samples.len(), 33);
    assert!(full.integral.omitted_j_per_g.lo() > r("10"));
    assert!(full.integral.omitted_j_per_g.hi() < r("30"));
    assert!(slow.integral.omitted_j_per_g.hi() < r("2"));
    assert!(short.integral.omitted_j_per_g.lo() > r("100"));
    assert!(short.integral.window_j_per_g.hi() < r("100"));
    assert!(full.onset_k.lo() > r("299.15"));
    for scan in [short, full, slow] {
        assert!(scan.latent_j_m2.contains(r("6000")));
        let mut unsupported = scan.trace;
        unsupported.tail = None;
        let err = unsupported.integrate(DscBranch::Melting).unwrap_err();
        assert_eq!(err.code.as_str(), "FCHEM-PROT-TAIL-UNBOUNDED");
    }
}

#[test]
fn indicated_gain_changes_the_readout_and_not_the_physical_budget() {
    let plain = reference().run().unwrap();
    let high = Scan {
        gain: r("1.02"),
        ..reference()
    }
    .run()
    .unwrap();
    assert!(high.integral.full_indicated_mj.contains(r("612")));
    assert!(high.integral.full_indicated_mj.lo() > r("600"));
    assert_eq!(high.trace.correction_gain, I::point(r("50/51")));
    assert_eq!(high.integral.window_j_per_g, plain.integral.window_j_per_g);
    assert_eq!(
        high.integral.omitted_j_per_g,
        plain.integral.omitted_j_per_g
    );
    assert_eq!(high.latent_j_m2, plain.latent_j_m2);
    let twice = Scan {
        area_mm2: r("50"),
        ..reference()
    }
    .run()
    .unwrap();
    assert_eq!(twice.latent_mj, plain.latent_mj);
    assert_eq!(
        twice.latent_j_m2,
        plain.latent_j_m2.checked_mul(I::point(r("2"))).unwrap()
    );
}

#[test]
fn every_emitted_sample_and_area_enclose_the_independent_continuous_solution() {
    for rate in ["2", "3.719", "10"] {
        for lag in ["0.001", "0.4", "3", "30", "119.999", "120"] {
            for stop in ["303.15", "303.151", "307.709", "313.15"] {
                let scan = Scan {
                    rate_k_min: r(rate),
                    lag_s: r(lag),
                    through_k: r(stop),
                    ..reference()
                };
                let out = scan.run().unwrap();
                let velocity = number(scan.rate_k_min) / 60.0;
                let tau = number(scan.lag_s);
                let pulse = 600.0 * velocity / 4.0;
                let peak = -pulse * (-4.0 / (velocity * tau)).exp_m1();
                let tail =
                    tau * peak * (-(number(scan.through_k) - 303.15) / (velocity * tau)).exp();
                inside(out.peak_excess_mw, peak);
                inside(
                    out.onset_k,
                    299.15 - velocity * tau * (-0.1 * peak / pulse).ln_1p(),
                );
                assert_eq!(out.peak_k, I::point(r("303.15")));
                inside(out.integral.omitted_j_per_g, tail / 3.0);
                inside(out.integral.window_j_per_g, (600.0 - tail) / 3.0);
                assert!(out.integral.full_j_per_g.contains(r("200")), "{scan:?}");
                assert!(out.latent_j_m2.contains(r("6000")));
                for sample in &out.trace.samples {
                    let t = number(sample.time_s);
                    let temperature = scan.temperature_k(sample.time_s).unwrap();
                    let raw = if temperature <= r("299.15") {
                        0.0
                    } else if temperature <= r("303.15") {
                        -pulse * (-(t - 6.0 / velocity) / tau).exp_m1()
                    } else {
                        peak * (-(t - 10.0 / velocity) / tau).exp()
                    };
                    let observed = number(sample.indicated_mw) - number(sample.baseline_mw);
                    assert!(
                        (observed - raw).abs() <= 2e-9 * pulse + 1e-10,
                        "{scan:?} {sample:?} {raw}"
                    );
                }
            }
        }
    }
}

#[test]
fn the_supported_numeric_edges_do_not_lose_the_mass_basis() {
    for (mass, area, fraction) in [
        ("1", "1", "0.001"),
        ("1000", "1000000", "1"),
        ("999.991", "999999.997", "0.997"),
    ] {
        for lag in ["0", "0.001", "29.831", "119.999"] {
            let scan = Scan {
                lag_s: r(lag),
                mass_mg: r(mass),
                area_mm2: r(area),
                pcm_fraction: r(fraction),
                rate_k_min: r("9.997"),
                gain: r("1.991"),
                through_k: r("311.117"),
                ..reference()
            };
            let report = scan.run().unwrap();
            let energy = r("200")
                .checked_mul(scan.pcm_fraction)
                .unwrap()
                .checked_mul(scan.mass_mg)
                .unwrap();
            let density = energy
                .checked_div(scan.area_mm2)
                .unwrap()
                .checked_mul(r("1000"))
                .unwrap();
            assert!(report.latent_j_m2.contains(density));
        }
    }
}

#[test]
fn no_cross_rate_cooling_or_unfinished_melt_claim() {
    for (scan, code) in [
        (
            Scan {
                direction: Direction::Cooling,
                ..reference()
            },
            COOLING_ERROR,
        ),
        (
            Scan {
                rate_k_min: r("1.999"),
                ..reference()
            },
            RATE_ERROR,
        ),
        (
            Scan {
                rate_k_min: r("10.001"),
                ..reference()
            },
            RATE_ERROR,
        ),
        (
            Scan {
                through_k: r("303.149"),
                ..reference()
            },
            "FCHEM-PROT-TAIL-UNBOUNDED",
        ),
        (
            Scan {
                through_k: r("313.151"),
                ..reference()
            },
            DOMAIN,
        ),
        (
            Scan {
                lag_s: r("-1"),
                ..reference()
            },
            DOMAIN,
        ),
        (
            Scan {
                gain: R::ZERO,
                ..reference()
            },
            DOMAIN,
        ),
        (
            Scan {
                mass_mg: R::ZERO,
                ..reference()
            },
            DOMAIN,
        ),
        (
            Scan {
                area_mm2: R::ZERO,
                ..reference()
            },
            DOMAIN,
        ),
        (
            Scan {
                pcm_fraction: r("1.001"),
                ..reference()
            },
            DOMAIN,
        ),
        (
            Scan {
                pcm_fraction: r("0.3001"),
                ..reference()
            },
            DOMAIN,
        ),
    ] {
        let error = scan.run().unwrap_err();
        assert_eq!(error.code, code);
        assert!(!error.next_actions.is_empty());
    }
}

#[test]
fn real_example_and_failed_commands_cannot_emit_a_measured_card() {
    let invoke = |words: &str| {
        execute(
            &words
                .split_whitespace()
                .map(str::to_owned)
                .collect::<Vec<_>>(),
        )
    };
    let args = "gf02a heating --pcm-fraction 0.3 --mass-mg 10 --area-mm2 100 --rate-k-min 10 --through-k 313.15 --lag-s 30 --gain 1";
    let good = invoke(args);
    assert_eq!(good.exit_code, 0, "{}", good.output);
    for key in [
        r#""model_status":"Estimated""#,
        r#""admitted":false"#,
        r#""grants":[]"#,
        r#""synthetic":true"#,
    ] {
        assert!(good.output.contains(key), "missing {key}");
    }
    assert_eq!(good.output.matches("\"time_s\":").count(), 49);
    assert_eq!(invoke(&args.replace("0.3", "3/10")).output, good.output);
    for bad in [
        format!("{args} --gain 1"),
        args.replace(" --gain 1", ""),
        args.replace(" 10 ", " NaN "),
        args.replace("heating", "cooling"),
        args.replace("--mass-mg", "--mass-g"),
        args.replace("gf02a", "real"),
    ] {
        let result = invoke(&bad);
        assert_eq!(result.exit_code, 2, "{bad}");
        assert!(result.output.contains("\"code\":\"FCHEM-"));
        assert!(!result.output.contains("\"samples\""));
    }
}
