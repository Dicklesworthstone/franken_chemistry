//! Feed one selected foam reaction through the whole thermal history.
use super::{RationalInterval, at, cli, fixture, r, refused};

fn command() -> Vec<String> {
    let mut args = fixture::command();
    let i = at(&args, "--retained-co2-fraction");
    args[i + 1] = "0".into();
    let i = at(&args, "--physical-point");
    args.splice(i..i + 3, ["--thermal-point".into()]);
    let i = at(&args, "--foam") + 1;
    args.splice(
        i..i,
        [
            "--reaction-point",
            "240/1201",
            "0.175",
            "0.335",
            "0.09",
            "0.5",
            "0.85",
        ]
        .map(str::to_owned),
    );
    args
}

#[test]
fn reaction_streams_drive_the_same_history_as_the_equivalent_mass_selection() {
    let mut args = command();
    let prepared = cli::prepare(&args).unwrap();
    let inv = prepared.result.bound().inventory();
    // 0.09 mol × 44.009 g/mol, with exactly half retained.
    let escaped = r("396081/200000");
    let final_g = r("5155716453450817/31374455730100")
        .checked_sub(escaped)
        .unwrap();
    assert_eq!(inv.point().escaped_co2_mass_g, escaped);
    assert_eq!(inv.realization().final_mass_g, final_g);
    assert_eq!(inv.realization().core_mass_g, r("51/4"));
    assert_eq!(
        inv.sensible_capacity_j_k().bounds(),
        RationalInterval::point(final_g.checked_mul(r("10")).unwrap())
    );
    assert_eq!(
        inv.crystallization_energy_j().bounds(),
        RationalInterval::point(r("1275"))
    );
    let output = cli::report(&prepared).unwrap();
    println!("{output}");
    for field in [
        r#""water_extent_mol":"9/100""#,
        r#""generated_co2_g":"396081/100000""#,
        r#""retained_co2_g":"396081/200000""#,
        r#""escaped_co2_g":"396081/200000""#,
        r#""admitted":false,"model_status":"Estimated","grants":[]"#,
    ] {
        assert!(output.contains(field), "missing {field}");
    }
    let i = at(&args, "--reaction-point");
    args.splice(i..i + 7, ["--point", "1.980405", "0.85"].map(str::to_owned));
    let via_point = cli::execute(&args);
    assert_eq!(via_point.exit_code, 0, "{}", via_point.output);
    let i = at(&args, "--point");
    args.drain(i..i + 3);
    let i = at(&args, "--thermal-point");
    args.splice(
        i..i + 1,
        ["--physical-point", "1.980405", "0.85"].map(str::to_owned),
    );
    let direct = cli::execute(&args);
    assert_eq!(direct.exit_code, 0, "{}", direct.output);
    // The original foam provenance differs. Compare the complete thermal
    // payload including each class, stage and final next-melt capacity.
    for result in [&via_point.output, &direct.output] {
        assert_eq!(
            result.split_once(r#""selected_realization":"#).unwrap().1,
            output.split_once(r#""selected_realization":"#).unwrap().1
        );
    }
}

#[test]
fn no_implicit_composition_conflicting_points_or_discarded_melting_selection() {
    let mut args = command();
    let i = at(&args, "--reaction-point");
    // Within the marginal extent interval, but the selected demands require
    // at least (0.335 - 0.175)/2 = 0.080 mol.
    args[i + 4] = "0.078".into();
    assert!(refused(&args).contains("infeasible"));
    args.drain(i..i + 7);
    assert!(refused(&args).contains("--reaction-point"));

    let mut args = command();
    let i = at(&args, "--foam");
    args.splice(
        i + 1..i + 1,
        ["--dsc-point-j-g-core", "185"].map(str::to_owned),
    );
    assert!(refused(&args).contains("--dsc-point-j-g-core"));
    let mut args = command();
    args.splice(
        i..i,
        [
            "--physical-point",
            "1.980405",
            "0.85",
            "100",
            "10",
            "second",
        ]
        .map(str::to_owned),
    );
    assert!(refused(&args).contains("only once"));
    let mut args = command();
    args[i] = "--weighed-article".into();
    args.truncate(i + 1);
    args.extend(["unused.toml", "-"].map(str::to_owned));
    assert!(refused(&args).contains("--thermal-point"));
}

fn segment(t: &str) -> Vec<String> {
    let mut args = fixture::command();
    let i = at(&args, "--physical-point");
    args.splice(i..i + 3, ["--segment-point", t].map(str::to_owned));
    let i = at(&args, "--retained-co2-fraction");
    args[i + 1] = "0".into();
    let i = at(&args, "--foam") + 1;
    args.splice(
        i..i,
        [
            "--joint-latent-segment",
            "0",
            "0.8",
            "190",
            "2",
            "0.9",
            "180",
            "8",
            "SYNTHETIC paired \"states\"",
        ]
        .map(str::to_owned),
    );
    args
}

#[test]
fn joint_segment_drives_every_stage_without_changing_the_cooling_law() {
    for (t, escaped, share, melt, heat, crystal) in [
        ("0", "0", "0.8", "190", "2280", "1200"),
        ("1/2", "1", "0.85", "185", "9435/4", "1275"),
        ("1", "2", "0.9", "180", "2430", "1350"),
    ] {
        let mut args = segment(t);
        let prepared = cli::prepare(&args).unwrap();
        let result = &prepared.result;
        let inv = result.bound().inventory();
        let selected = inv.melting_selection().unwrap();
        assert_eq!(selected.coordinate, r(t));
        assert_eq!(selected.enthalpy_j_per_g_core, r(melt));
        assert_eq!(inv.point().escaped_co2_mass_g, r(escaped));
        assert_eq!(inv.point().capsule_core_share, r(share));
        assert_eq!(
            inv.original_melting_budget().total_batch_j,
            RationalInterval::new(r("2160"), r("2565")).unwrap()
        );
        assert_eq!(
            inv.selected_melting_budget().total_batch_j,
            RationalInterval::point(r(heat))
        );
        assert_eq!(
            inv.crystallization_energy_j().bounds(),
            RationalInterval::point(r(crystal))
        );
        let report = cli::report(&prepared).unwrap();
        assert!(report.contains(r#""melting_segment":{"source":"SYNTHETIC paired \"states\"""#));
        assert!(report.contains(r#""support_kind":"closed-line-segment","law":null"#));
        println!("{report}");

        let i = at(&args, "--joint-latent-segment");
        args.drain(i..i + 9);
        let i = at(&args, "--segment-point");
        args.splice(
            i..i + 2,
            ["--physical-point", escaped, share].map(str::to_owned),
        );
        let direct = cli::prepare(&args).unwrap();
        assert_eq!(result.recharge(), direct.result.recharge());
        assert_eq!(inv.binding(), direct.result.bound().inventory().binding());
        // An independent control with a singleton melting reference must
        // project exactly the same available and unrecharged stage energies.
        let i = at(&args, "--core-dsc");
        args[i + 2] = melt.into();
        args[i + 3] = melt.into();
        let control = cli::prepare(&args).unwrap();
        assert_eq!(result.capacities(), control.result.capacities());
    }
}

#[test]
fn segment_requires_one_coordinate_one_source_and_feasible_endpoints() {
    let args = segment("1/2");
    for (flag, fields) in [("--segment-point", 4), ("--joint-latent-segment", 8)] {
        let start = at(&args, flag) + 1;
        for count in 0..fields {
            assert!(refused(&args[..start + count]).contains(flag));
        }
    }
    for t in ["-0.01", "1.01", "invalid"] {
        refused(&segment(t));
    }
    for (i, bad) in [(1, "-1"), (5, "0.91"), (6, "179"), (8, " ")] {
        let mut args = segment("0");
        let j = at(&args, "--joint-latent-segment");
        args[j + i] = bad.into();
        refused(&args);
    }
    let mut args = segment("1/2");
    let i = at(&args, "--joint-latent-segment");
    args.drain(i..i + 9);
    assert!(refused(&args).contains("--joint-latent-segment"));
    let mut args = segment("1/2");
    args.splice(i..i, ["--point", "1", "0.85"].map(str::to_owned));
    assert!(refused(&args).contains("--segment-point"));
    let mut args = segment("1/2");
    let i = at(&args, "--segment-point");
    args.splice(
        i..i + 2,
        ["--physical-point", "1", "0.85"].map(str::to_owned),
    );
    assert!(refused(&args).contains("--segment-point"));
    let mut args = segment("1/2");
    args.splice(i..i, args[i..i + 5].to_vec());
    assert!(refused(&args).contains("only once"));
}
