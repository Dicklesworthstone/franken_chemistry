#![forbid(unsafe_code)]

use fchem_rung_meso::cli::film_migration as film;

fn append(arguments: &mut Vec<String>, values: &[&str]) {
    arguments.extend(values.iter().map(|value| (*value).to_owned()));
}

fn base() -> Vec<String> {
    let mut arguments = Vec::new();
    append(
        &mut arguments,
        &[
            "--film-mass-kg",
            "1",
            "--chemical-sol-mass-kg",
            "0.05",
            "0.05",
            "--inventory-source",
            "synthetic finite-film inventory",
            "--diffusion-semantics",
            "fick-mutual",
            "polymer",
            "mass-per-current-volume",
            "--area-m2",
            "1",
            "--thickness-m",
            "1",
            "--cells",
            "8",
            "--temperature-k",
            "300",
            "--state",
            "dry",
            "--geometry-source",
            "synthetic unit-volume film",
            "--fixed-domain",
            "1",
            "1",
            "1",
            "0",
            "fixed nonswelling fixture",
            "--time-s",
            "10",
            "--time-control",
            "0.01",
            "0.1",
            "1e-10",
            "1e-5",
            "1e-12",
            "1e-12",
            "100000",
        ],
    );
    arguments
}

fn support(arguments: &mut Vec<String>, id: &str, initial: &str) {
    append(
        arguments,
        &[
            "--bin-support",
            id,
            "290",
            "310",
            "0",
            "1000",
            "dry",
            "synthetic constant-D domain",
            "--bin-assumption",
            id,
            "one declared nonreacting species",
            "no reaction touches this bin",
            "--select",
            id,
            initial,
            "0.1",
            "explicit synthetic mass and D realization",
            "--stable-gamma",
            id,
            "1",
            "1",
            "illustrative",
            "synthetic stable thermodynamic support",
        ],
    );
}

fn one_bin() -> Vec<String> {
    let mut arguments = base();
    append(
        &mut arguments,
        &[
            "--bin",
            "migrant",
            "chemical-sol",
            "0.05",
            "0.05",
            "0.1",
            "0.1",
            "illustrative",
            "synthetic mutual D",
        ],
    );
    support(&mut arguments, "migrant", "0.05");
    append(
        &mut arguments,
        &[
            "--sealed",
            "migrant",
            "substrate",
            "sealed backing",
            "--sink",
            "migrant",
            "top",
            "surface",
            "maintained perfect sink",
        ],
    );
    arguments
}

fn replace(arguments: &mut [String], flag: &str, offset: usize, value: &str) {
    let index = arguments.iter().position(|v| v == flag).expect("flag");
    arguments[index + offset] = value.to_owned();
}

fn remove(arguments: &mut Vec<String>, flag: &str, values: usize) {
    let index = arguments.iter().position(|v| v == flag).expect("flag");
    arguments.drain(index..index + values + 1);
}

fn success(arguments: &[String]) -> String {
    let outcome = film::execute(arguments);
    assert_eq!(outcome.exit_code, 0, "{}", outcome.output);
    assert_eq!(outcome.output.lines().count(), 1);
    assert!(outcome.output.starts_with('{') && outcome.output.ends_with('}'));
    assert!(
        outcome
            .output
            .contains(r#""schema":"fchem.film-migration.v1""#)
    );
    assert!(outcome.output.contains(r#""model_status":"Estimated""#));
    assert!(outcome.output.contains(r#""admitted":false"#));
    assert!(outcome.output.contains(r#""grants":[]"#));
    outcome.output
}

fn refused(arguments: &[String], code: &str) -> String {
    let outcome = film::execute(arguments);
    assert_eq!(outcome.exit_code, 2, "{}", outcome.output);
    assert_eq!(outcome.output.lines().count(), 1);
    assert!(outcome.output.contains(code), "{}", outcome.output);
    assert!(outcome.output.contains(r#""next_actions":["#));
    outcome.output
}

#[test]
fn finite_film_depletes_past_the_early_time_cutoff_and_closes_mass() {
    let arguments = one_bin();
    // D t / L^2 = 1: well outside the earlier semi-infinite cutoff of 0.01.
    let (result, _) = film::prepare(&arguments).expect("finite-film evolution");
    let row = &result.species()[0];
    let remaining = row.final_cell_masses_kg().iter().sum::<f64>();
    assert!(row.final_cell_masses_kg().iter().all(|mass| *mass >= 0.0));
    assert!(row.top_mass_kg() > 0.045 && row.top_mass_kg() < 0.05);
    assert!((remaining + row.top_mass_kg() - 0.05).abs() < 1e-13);
    assert_eq!(row.substrate_mass_kg(), 0.0);
    assert_eq!(row.face_net_transfers_kg()[0], 0.0);
    assert!((row.face_net_transfers_kg()[1] - row.top_mass_kg()).abs() < 1e-13);
    assert!(row.audit().accepted_steps() > 0);
    assert!(row.audit().max_mass_balance_relative_error() <= 1e-12);
    let output = success(&arguments);
    assert!(
        output.contains("original material and inventory supports retained but not propagated")
    );
    assert!(output.contains("no certified temporal or spatial enclosure"));
    assert!(output.contains(r#""mass_balance":{"initial_accounted_mass_kg":"#));
}

#[test]
fn reversing_faces_mirrors_film_and_reports_each_destination_separately() {
    let top = one_bin();
    let mut substrate = top.clone();
    replace(&mut substrate, "--sealed", 2, "top");
    replace(&mut substrate, "--sink", 2, "substrate");
    replace(&mut substrate, "--sink", 3, "substrate");
    let (top_result, _) = film::prepare(&top).unwrap();
    let (substrate_result, _) = film::prepare(&substrate).unwrap();
    let a = &top_result.species()[0];
    let b = &substrate_result.species()[0];
    for (left, right) in a
        .final_cell_masses_kg()
        .iter()
        .zip(b.final_cell_masses_kg().iter().rev())
    {
        assert!((left - right).abs() < 1e-12);
    }
    assert!((a.top_mass_kg() - b.substrate_mass_kg()).abs() < 1e-12);
    assert!(b.face_net_transfers_kg()[0] > 0.0);
    assert_eq!(b.face_net_transfers_kg()[1], 0.0);
}

#[test]
fn finite_receiver_releases_back_toward_partition_equilibrium() {
    let mut arguments = one_bin();
    remove(&mut arguments, "--sink", 4);
    append(
        &mut arguments,
        &[
            "--reservoir",
            "migrant",
            "top",
            "counterface",
            "1",
            "0",
            "2",
            "0.3",
            "synthetic finite receiver",
        ],
    );
    replace(&mut arguments, "--time-s", 1, "100");
    let (result, _) = film::prepare(&arguments).unwrap();
    let row = &result.species()[0];
    let remaining = row.final_cell_masses_kg().iter().sum::<f64>();
    // Equal film/reservoir volumes and K = c_reservoir/c_film = 2.
    assert!((remaining - 0.05 / 3.0).abs() < 1e-7);
    assert!((row.top_mass_kg() - 2.0 * remaining).abs() < 1e-7);
    assert!((remaining + row.top_mass_kg() - 0.05).abs() < 1e-13);
    let output = success(&arguments);
    assert!(output.contains(r#""kind":"finite-partition-reservoir""#));
    assert!(output.contains(r#""destination":"counterface""#));
    assert!(output.contains(r#""partition":{"support":"#));
    assert!(output.contains(r#""origin":"illustrative""#));
}

fn incoming(face: &str, opposite: &str, destination: &str) -> Vec<String> {
    let mut arguments = base();
    replace(&mut arguments, "--chemical-sol-mass-kg", 1, "0");
    replace(&mut arguments, "--chemical-sol-mass-kg", 2, "0");
    append(
        &mut arguments,
        &[
            "--external-bin",
            "penetrant",
            face,
            "0.1",
            "0.1",
            "illustrative",
            "synthetic external mutual D",
        ],
    );
    support(&mut arguments, "penetrant", "0");
    append(
        &mut arguments,
        &[
            "--reservoir",
            "penetrant",
            face,
            destination,
            "1",
            "0.05",
            "1",
            "0.3",
            "external charge at declared face",
            "--sealed",
            "penetrant",
            opposite,
            "sealed opposite face",
        ],
    );
    arguments
}

#[test]
fn initially_empty_film_takes_up_external_species_at_either_declared_face() {
    for (face, opposite, destination, index) in [
        ("substrate", "top", "substrate", 0),
        ("top", "substrate", "external-medium", 1),
    ] {
        let arguments = incoming(face, opposite, destination);
        let (result, _) = film::prepare(&arguments).unwrap();
        assert!(result.problem().inventory().species().is_empty());
        assert!(result.problem().species()[0].is_external_source_only());
        let row = &result.species()[0];
        assert!(row.initial_cell_masses_kg().iter().all(|mass| *mass == 0.0));
        let entered = row.final_cell_masses_kg().iter().sum::<f64>();
        assert!(entered > 0.01 && entered < 0.025);
        assert!(row.face_net_transfers_kg()[index] < 0.0);
        assert!((row.face_net_transfers_kg()[index] + entered).abs() < 1e-13);
        assert_eq!(row.face_net_transfers_kg()[1 - index], 0.0);
        assert!((entered + row.substrate_mass_kg() + row.top_mass_kg() - 0.05).abs() < 1e-13);
        let output = success(&arguments);
        assert!(output.contains(r#""bins":[]"#));
        assert!(output.contains(r#""source_only":true"#));
    }
}

#[test]
fn point_selections_preserve_original_supports_and_zero_time_is_identity() {
    let mut arguments = one_bin();
    replace(&mut arguments, "--bin", 3, "0.04");
    replace(&mut arguments, "--bin", 4, "0.06");
    replace(&mut arguments, "--bin", 5, "0.05");
    replace(&mut arguments, "--bin", 6, "0.2");
    replace(&mut arguments, "--time-s", 1, "0");
    let (result, _) = film::prepare(&arguments).unwrap();
    let original = &result.problem().inventory().species()[0];
    assert_eq!(original.declared_bulk_mass_kg().lo().to_string(), "1/25");
    assert_eq!(original.declared_bulk_mass_kg().hi().to_string(), "3/50");
    assert_eq!(
        original.diffusion().d_m2_s().bounds().lo().to_string(),
        "1/20"
    );
    assert_eq!(
        original.diffusion().d_m2_s().bounds().hi().to_string(),
        "1/5"
    );
    let row = &result.species()[0];
    assert_eq!(row.initial_cell_masses_kg(), row.final_cell_masses_kg());
    assert_eq!(row.face_net_transfers_kg(), [0.0, 0.0]);
    assert_eq!(row.audit().accepted_steps(), 0);
    let output = success(&arguments);
    assert!(output.contains(r#""declared_bulk_mass":{"lo":"1/25","hi":"3/50""#));
    assert!(output.contains(r#""selected_diffusivity":{"lo":"1/10","hi":"1/10""#));
}

#[test]
fn unsafe_diffusion_thermodynamics_and_mass_selections_refuse() {
    let mut arguments = one_bin();
    replace(&mut arguments, "--diffusion-semantics", 1, "self-tracer");
    refused(&arguments, "FCHEM-RUNG-DIFFUSION-KIND");
    let mut arguments = one_bin();
    replace(&mut arguments, "--stable-gamma", 2, "-1");
    refused(&arguments, "FCHEM-RUNG-SPINODAL-UNREGULARIZED");
    let mut arguments = one_bin();
    replace(&mut arguments, "--select", 2, "0.051");
    refused(&arguments, "FCHEM-RUNG-SOURCE-UNRESOLVED");
    let mut arguments = one_bin();
    replace(&mut arguments, "--select", 3, "0.2");
    refused(&arguments, "FCHEM-RUNG-SOURCE-UNRESOLVED");
    let mut arguments = incoming("substrate", "top", "substrate");
    replace(&mut arguments, "--select", 2, "0.001");
    refused(&arguments, "FCHEM-RUNG-SOURCE-UNRESOLVED");
}

#[test]
fn missing_duplicate_or_orphan_premises_cannot_default_to_a_boundary_or_midpoint() {
    let mut arguments = one_bin();
    remove(&mut arguments, "--select", 4);
    refused(&arguments, "FCHEM-ID-MISSING-AXIS");
    let mut arguments = one_bin();
    remove(&mut arguments, "--sealed", 3);
    refused(&arguments, "FCHEM-ID-MISSING-AXIS");
    let mut arguments = one_bin();
    append(
        &mut arguments,
        &["--sealed", "migrant", "top", "conflicting boundary"],
    );
    refused(&arguments, "FCHEM-RUNG-SOURCE-UNRESOLVED");
    let mut arguments = one_bin();
    append(
        &mut arguments,
        &["--select", "unknown", "0", "0.1", "orphan"],
    );
    refused(&arguments, "FCHEM-RUNG-SOURCE-UNRESOLVED");
    let mut arguments = one_bin();
    replace(&mut arguments, "--time-control", 4, "NaN");
    refused(&arguments, "FCHEM-RUNG-SOURCE-UNRESOLVED");
}

#[test]
fn finite_help_documents_source_only_ingress_and_numerical_limits() {
    let outcome = film::execute(&["--help".to_owned()]);
    assert_eq!(outcome.exit_code, 0);
    assert_eq!(outcome.output.lines().count(), 1);
    assert!(outcome.output.contains("fchem.film-migration.help.v1"));
    assert!(outcome.output.contains("--external-bin"));
    assert!(outcome.output.contains("--time-control"));
    assert!(outcome.output.contains("illustrative point premises"));
    assert!(
        outcome
            .output
            .contains("not a certified discretization enclosure")
    );
}

fn two_sol_bins(total: (&str, &str), a: (&str, &str, &str), b: (&str, &str, &str)) -> Vec<String> {
    let mut arguments = base();
    replace(&mut arguments, "--chemical-sol-mass-kg", 1, total.0);
    replace(&mut arguments, "--chemical-sol-mass-kg", 2, total.1);
    replace(&mut arguments, "--time-s", 1, "0");
    for (id, (lo, hi, selected)) in [("a", a), ("b", b)] {
        append(
            &mut arguments,
            &[
                "--bin",
                id,
                "chemical-sol",
                lo,
                hi,
                "0.1",
                "0.1",
                "illustrative",
                "synthetic mutual D",
            ],
        );
        support(&mut arguments, id, selected);
        append(
            &mut arguments,
            &[
                "--sealed",
                id,
                "substrate",
                "sealed backing",
                "--sealed",
                id,
                "top",
                "sealed top",
            ],
        );
    }
    arguments
}

#[test]
fn endpoint_settling_scales_against_the_violated_bound_and_never_overflows_explicit_inputs() {
    // 100% shortfall below chemical_sol.lo = 1e-10 (while chemical_sol.hi = 1) must refuse
    // instead of inventing 1e-10 kg for bin a.
    let zero_shortfall = two_sol_bins(
        ("1/10000000000", "1"),
        ("0", "0.5", "least"),
        ("0", "0.5", "least"),
    );
    refused(&zero_shortfall, "FCHEM-RUNG-SOURCE-UNRESOLVED");

    // On [1/10, 1], a shortfall of 1e-11 (1e-10 * lo) settles to lo = 0.1,
    // while 2e-10 (2e-9 * lo, still < 1e-9 * hi) is a real conflict and refuses.
    let tiny_lo_sliver = two_sol_bins(
        ("1/10", "1"),
        ("4999999999/100000000000", "0.5", "least"),
        ("5/100", "0.5", "least"),
    );
    let (settled_lo, _) = film::prepare(&tiny_lo_sliver).unwrap();
    let total_lo: f64 = settled_lo
        .species()
        .iter()
        .map(|row| row.final_cell_masses_kg().iter().sum::<f64>())
        .sum();
    assert!(
        (total_lo - 0.1).abs() < 1e-15,
        "settled lo total={total_lo}"
    );

    let conflicting_lo = two_sol_bins(
        ("1/10", "1"),
        ("499999998/10000000000", "0.5", "least"),
        ("5/100", "0.5", "least"),
    );
    refused(&conflicting_lo, "FCHEM-RUNG-SOURCE-UNRESOLVED");

    // Matching upper-end controls on [1/10, 1]: 1e-10 overshoot settles to 1, 2e-9 refuses.
    let tiny_hi_sliver = two_sol_bins(
        ("1/10", "1"),
        ("0.05", "5000000001/10000000000", "most"),
        ("0.05", "0.5", "most"),
    );
    let (settled_hi, _) = film::prepare(&tiny_hi_sliver).unwrap();
    let total_hi: f64 = settled_hi
        .species()
        .iter()
        .map(|row| row.final_cell_masses_kg().iter().sum::<f64>())
        .sum();
    assert!(
        (total_hi - 1.0).abs() < 1e-15,
        "settled hi total={total_hi}"
    );

    let conflicting_hi = two_sol_bins(
        ("1/10", "1"),
        ("0.05", "500000002/1000000000", "most"),
        ("0.05", "0.5", "most"),
    );
    refused(&conflicting_hi, "FCHEM-RUNG-SOURCE-UNRESOLVED");

    // Out-of-domain and in-domain explicit masses whose excess * 10^9 exceeds i128::MAX
    // must keep their physical refusal code instead of failing with FCHEM-NUM-OVERFLOW.
    let mut solo_huge = one_bin();
    replace(
        &mut solo_huge,
        "--select",
        2,
        "1000000000000000000000000000000",
    );
    refused(&solo_huge, "FCHEM-RUNG-OUT-OF-DOMAIN");

    let mixed_huge = two_sol_bins(
        ("1/10", "1"),
        ("0.05", "0.5", "1000000000000000000000000000000"),
        ("0.05", "0.5", "most"),
    );
    refused(&mixed_huge, "FCHEM-RUNG-OUT-OF-DOMAIN");

    // Both bins stay in [0, 0.5] kg, but total - hi = (3e29+1)/(9e29+7) has a denominator
    // coprime to 10^9 so excess * 10^9 overflows i128 without exact wide comparison.
    let in_domain_excess_overflow = two_sol_bins(
        ("1/10", "1/2"),
        ("0", "1/2", "most"),
        (
            "0",
            "1/2",
            "300000000000000000000000000001/900000000000000000000000000007",
        ),
    );
    refused(&in_domain_excess_overflow, "FCHEM-RUNG-SOURCE-UNRESOLVED");
}
