//! Actual network command entrypoint with synthetic ingredient/property records.

use fchem_rung_network::cli::network as cli;

use cli::bound_pu::design;

fn words(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn recipe(water: bool) -> Vec<String> {
    let mut args = words(&["--basis", "mass"]);
    for (name, mass, role) in [
        ("poly", "56.105", "polyol"),
        ("iso", "42.017", "isocyanate"),
    ] {
        args.extend(words(&[
            "--slot",
            name,
            mass,
            role,
            "batch",
            "feed",
            "synthetic",
            name,
            "fixture-v1",
            &"ab".repeat(32),
            "T-QUARANTINE",
        ]));
    }
    if water {
        args.extend(words(&[
            "--molecule-slot",
            "water",
            "1",
            "water",
            "batch",
            "feed",
            "O",
        ]));
    }
    args.extend(words(&["--whole-feed", "--mix", "feed", "60", "300"]));
    args
}

fn command(water: bool) -> Vec<String> {
    let recipe = recipe(water);
    let id = design::parse(&recipe).unwrap().0.id().display();
    let mut args = words(&[
        "--conversion",
        if water { "0.8" } else { "1" },
        if water { "0.8" } else { "1" },
        "illustrative",
        "synthetic conversion",
        "--functionality",
        "poly",
        "3",
        "synthetic triol distribution",
        "--functionality",
        "iso",
        "3",
        "synthetic isocyanate distribution",
        "--bound-pu",
        "--expect-formulation",
        &id,
        "--batch-g",
        if water { "99.122" } else { "98.122" },
        "--index",
        "100",
        "--acid-convention",
        "exclude",
        "--oh",
        "poly",
        "1000",
        "1000",
        "illustrative",
        "synthetic OH number",
        "--nco",
        "iso",
        "100",
        "100",
        "illustrative",
        "synthetic NCO fraction",
        "--residual-water-g",
        "0",
        "0",
        "illustrative",
        "dry synthetic precursors",
        "--design",
    ]);
    args.extend(recipe);
    args
}

fn add_options(mut command: Vec<String>, options: &[&str]) -> Vec<String> {
    let mut args = words(options);
    args.append(&mut command);
    args
}

fn success(args: &[String]) -> String {
    let output = cli::execute(args);
    assert_eq!(output.exit_code, 0, "{}", output.output);
    assert!(!output.output.contains('\n'));
    output.output
}

fn plateau_args() -> Vec<&'static str> {
    vec![
        "--plateau-scope",
        "synthetic uniform network",
        "--temperature-k",
        "300",
        "300",
        "illustrative",
        "declared use temperature",
        "--frequency-hz",
        "1",
        "100",
        "--tg-k",
        "230",
        "240",
        "synthetic DSC record",
        "DSC midpoint",
        "synthetic uniform network",
        "--plateau-margin-k",
        "40",
    ]
}

fn entanglement_args() -> Vec<&'static str> {
    vec![
        "--entanglement-plateau-pa",
        "10000",
        "10000",
        "illustrative",
        "synthetic precursor plateau on the dry network reference",
        "--entanglement-h",
        "1",
        "1",
        "illustrative",
        "synthetic phantom constraint",
        "--entanglement-reference",
        "synthetic uniform network",
        "synthetic shear plateau",
        "295",
        "305",
        "1",
        "100",
        "--entanglement-linear-slot",
        "poly",
        "1",
        "--entanglement-topology-source",
        "linear polyol contours with independent random partners",
    ]
}

fn entanglement_command(conversion: &str) -> Vec<String> {
    let mut base = command(false);
    base[1] = conversion.to_owned();
    base[2] = conversion.to_owned();
    let poly = base
        .windows(3)
        .position(|row| row[0] == "--functionality" && row[1] == "poly")
        .unwrap();
    base[poly + 2] = "2".into();
    let mut options = vec![
        "--dry-volume-m3",
        "0.0001",
        "0.0001",
        "illustrative",
        "synthetic dry volume",
    ];
    options.extend(plateau_args());
    options.extend(entanglement_args());
    add_options(base, &options)
}

#[test]
fn linear_precursor_entanglement_member_is_wired_into_the_recipe_command() {
    let output = success(&entanglement_command("1"));
    assert!(
        output.contains(r#""trapped_entanglement":{"status":"estimated","authority":"unadmitted""#)
    );
    assert!(
        output
            .contains(r#""temporary_entanglement":{"status":"estimated","authority":"unadmitted""#)
    );
    assert!(output.contains(r#""linear_slot_contour_fractions":{"poly":"1"}"#));
    assert!(output.contains(r#""trapping_factor":{"lo":1,"hi":1,"unit":"1"}"#));
    assert!(output.contains(r#""shear_amplitude":{"lo":0,"hi":0,"unit":"Pa"}"#));
    assert!(output.contains("synthetic precursor plateau on the dry network reference"));
    assert!(output.contains("linear polyol contours with independent random partners"));
    assert!(output.contains(r#""chemical_permanent_shear":{"lo":"#));
    assert!(output.contains(r#""permanent_shear":{"lo":"#));
    assert!(output.contains(r#""finite_frequency_shear":{"lo":"#));

    let below = success(&entanglement_command("0.5"));
    assert!(below.contains(r#""trapping_factor":{"lo":0,"hi":0,"unit":"1"}"#));
    assert!(below.contains(r#""permanent_shear":{"lo":0,"hi":0,"unit":"Pa"}"#));
}

#[test]
fn entanglement_parameter_refusals_preserve_the_two_chemical_members() {
    for (flag, offset, replacement) in [
        ("--entanglement-linear-slot", 1, "unknown"),
        ("--entanglement-linear-slot", 2, "0.8"),
        ("--entanglement-reference", 1, "other phase"),
        ("--entanglement-reference", 3, "301"),
        ("--entanglement-h", 2, "1.1"),
    ] {
        let mut args = entanglement_command("1");
        let index = args.iter().position(|value| value == flag).unwrap();
        args[index + offset] = replacement.into();
        let output = success(&args);
        assert!(
            output.contains(r#""trapped_entanglement":{"status":"refused""#),
            "{output}"
        );
        assert!(output.contains("FCHEM-RUNG-SLOT-SEMANTICS"), "{output}");
        assert!(output.contains(r#""affine_permanent_shear":{"lo":"#));
        assert!(output.contains(r#""phantom_permanent_shear":{"lo":"#));
        assert!(output.contains(r#""network":{"#));
    }
    let mut args = entanglement_command("1");
    let poly = args
        .windows(3)
        .position(|row| row[0] == "--functionality" && row[1] == "poly")
        .unwrap();
    args[poly + 2] = "3".into();
    let output = success(&args);
    assert!(output.contains("no participating positive bifunctional population"));
    assert!(output.contains(r#""affine_permanent_shear":{"lo":"#));
}

#[test]
fn recipe_bound_network_and_permanent_shear_are_reported_with_sources_and_units() {
    let base = command(false);
    let network = success(&base);
    assert!(network.contains(r#""schema":"fchem.network.v1","ok":true"#));
    assert!(network.contains(r#""model_status":"Estimated","grants":[]"#));
    assert!(network.contains(r#""regime":"gel-throughout","r":"1""#));
    assert!(network.contains(r#""number_average":"3","group_average":"3""#));
    assert!(network.contains(r#""densities":{"status":"absent""#));
    assert!(network.contains(r#""plateau":{"status":"absent""#));

    let mut conditions = vec![
        "--dry-volume-m3",
        "0.0001",
        "0.0001",
        "illustrative",
        "synthetic dry volume",
    ];
    conditions.extend(plateau_args());
    let output = success(&add_options(base, &conditions));
    assert!(output.contains(r#""crosslink_density_effective":{"lo":"#));
    assert!(output.contains(r#""unit":"mol/m^3""#));
    assert!(output.contains(r#""volume_basis":"declared-reference""#));
    assert!(output.contains(r#""mass_density":{"status":"absent""#));
    assert!(output.contains(r#""strand_molar_mass":{"status":"absent""#));
    assert!(output.contains(r#""source":"synthetic DSC record""#));
    assert!(output.contains(r#""method":"DSC midpoint""#));
    assert!(output.contains(r#""affine_permanent_shear":{"lo":"#));
    assert!(output.contains(r#""phantom_permanent_shear":{"lo":"#));
    assert!(output.contains(r#""temporary_entanglement":{"status":"absent""#));
    assert!(output.contains(r#""trapped_entanglement":{"status":"absent""#));
}

#[test]
fn retained_dry_mass_is_separate_from_precursor_inventory_in_a_water_recipe() {
    let base = add_options(
        command(true),
        &[
            "--water-network",
            "bifunctional-linker",
            "--dry-volume-m3",
            "0.0001",
            "0.0001",
            "illustrative",
            "synthetic retained specimen volume",
        ],
    );
    let no_mass = success(&base);
    assert!(no_mass.contains(r#""densities":{"status":"estimated""#));
    assert!(no_mass.contains(r#""crosslink_density_effective":{"lo":"#));
    assert!(no_mass.contains(r#""mass_density":{"status":"absent""#));
    assert!(no_mass.contains(r#""strand_molar_mass":{"status":"absent""#));
    let retained = success(&add_options(
        base.clone(),
        &[
            "--dry-mass-g",
            "97",
            "98",
            "measurement",
            "synthetic retained dry mass",
        ],
    ));
    assert!(retained.contains(r#""source":"synthetic retained dry mass""#));
    assert!(retained.contains(r#""mass_basis":"independently-supplied-retained-dry-mass""#));
    assert!(retained.contains(r#""mass_density":{"lo":"#));
    assert!(retained.contains(r#""strand_molar_mass":{"status":"estimated""#));

    let unsupported = success(&add_options(
        base,
        &[
            "--dry-mass-g",
            "100",
            "100",
            "illustrative",
            "unsupported mass uptake",
        ],
    ));
    assert!(unsupported.contains(r#""densities":{"status":"refused""#));
    assert!(unsupported.contains("retained dry mass exceeds"));
    assert!(unsupported.contains(r#""sol_fraction":{"lo":"#));
    let missing_volume = success(&add_options(
        command(false),
        &[
            "--dry-mass-g",
            "97",
            "97",
            "illustrative",
            "mass without volume",
        ],
    ));
    assert!(missing_volume.contains("FCHEM-ID-MISSING-AXIS"));
    assert!(missing_volume.contains("--dry-volume-m3"));
}

/// The modeled batch has 98.122 g of reactants, even if the retained mass differs.
fn batch_mechanics(volume: [&str; 2], mass: Option<[&str; 2]>) -> String {
    let mut options = vec![
        "--dry-volume-m3",
        volume[0],
        volume[1],
        "measurement",
        "pycnometer",
    ];
    if let Some([low, high]) = mass {
        options.extend(["--dry-mass-g", low, high, "measurement", "balance"]);
    }
    options.extend(plateau_args());
    success(&add_options(command(false), &options))
}

#[test]
fn whole_batch_density_limits_are_inclusive_without_a_float_tolerance() {
    let smallest = "49061/1500000000"; // 3000 kg/m³
    let largest = "0.00049061"; // 200 kg/m³
    for volume in [[smallest; 2], [largest; 2], [smallest, largest]] {
        let output = batch_mechanics(volume, Some(["97", "98"]));
        assert!(
            output.contains(r#""densities":{"status":"estimated""#),
            "{output}"
        );
        assert!(
            output.contains(r#""affine_permanent_shear":{"lo":"#),
            "{output}"
        );
    }
    // Each excursion is smaller than a binary64 step at the boundary.
    let too_large = "0.000490610000000000000001";
    let too_small = "0.000032707333333333333333";
    for (volume, reason) in [
        ([smallest, too_large], "less than 200 kg per m³"),
        ([too_small, largest], "more than 3000 kg per m³"),
    ] {
        let output = batch_mechanics(volume, None);
        assert!(output.contains(reason), "{output}");
        assert!(output.contains("FCHEM-RUNG-SLOT-SEMANTICS"), "{output}");
        assert!(
            output.contains(r#""densities":{"status":"refused""#),
            "{output}"
        );
        assert!(
            output.contains(r#""plateau":{"status":"refused""#),
            "{output}"
        );
        assert!(output.contains(r#""sol_fraction":{"lo":"#), "{output}");
    }
}

#[test]
fn a_volume_or_a_mass_that_is_not_that_of_the_batch_is_refused() {
    for (volume, mass, said) in [
        // 98 cm³, typed as m³.
        (
            ["98", "98"],
            None,
            "a dry volume of 98 m³ does not fit the batch: its 98.12 g of reactants would weigh 0.001001 kg per m³",
        ),
        // A cut piece of 1 cm³ and 1.1 g. Its density is right, but it is not the batch.
        (
            ["0.000001", "0.000001"],
            Some(["1.1", "1.1"]),
            "a dry volume of 0.000001 m³ does not fit",
        ),
        // One end of the range is enough.
        (
            ["0.0001", "0.0005"],
            None,
            "a dry volume of 0.0005 m³ does not fit",
        ),
        (
            ["0.00003", "0.0001"],
            None,
            "a dry volume of 0.00003 m³ does not fit",
        ),
        (
            ["0.0001", "0.0001"],
            Some(["49", "98"]),
            "a dry mass of 49 g does not fit the batch: the gel alone holds 98.12 g of its 98.12 g of reactants",
        ),
    ] {
        let output = batch_mechanics(volume, mass);
        assert!(output.contains(said), "{output}");
        assert!(
            output.contains(r#""densities":{"status":"refused""#),
            "{output}"
        );
        assert!(
            output.contains(r#""plateau":{"status":"refused""#),
            "{output}"
        );
        assert!(output.contains(r#""sol_fraction":{"lo":"#), "{output}");
        assert!(
            !output.contains(r#""affine_permanent_shear":{"lo":"#),
            "{output}"
        );
    }
    for (volume, mass) in [
        (["0.00004", "0.0004"], None),
        (["0.0001", "0.0001"], Some(["50", "98"])),
    ] {
        let output = batch_mechanics(volume, mass);
        assert!(
            output.contains(r#""densities":{"status":"estimated""#),
            "{output}"
        );
        assert!(
            output.contains(r#""affine_permanent_shear":{"lo":"#),
            "{output}"
        );
    }
}

#[test]
fn optional_plateau_refusals_preserve_the_network_and_valid_density_outputs() {
    let base = add_options(
        command(false),
        &[
            "--dry-volume-m3",
            "0.0001",
            "0.0001",
            "illustrative",
            "synthetic volume",
        ],
    );
    let mut missing_margin = plateau_args();
    missing_margin.truncate(missing_margin.len() - 2);
    let mut wrong_scope = plateau_args();
    wrong_scope[15] = "other phase";
    let mut inside_margin = plateau_args();
    inside_margin[3] = "280";
    inside_margin[4] = "280";
    // Read as 50 K, this glass transition would lie far below the use temperature.
    let mut in_celsius = plateau_args();
    in_celsius[11] = "50";
    in_celsius[12] = "60";
    let output = success(&add_options(base.clone(), &in_celsius));
    assert!(output.contains("50 °C is 323.15 K"), "{output}");
    for args in [missing_margin, wrong_scope, inside_margin, in_celsius] {
        let output = success(&add_options(base.clone(), &args));
        assert!(output.contains(r#""plateau":{"status":"refused""#));
        assert!(output.contains("FCHEM-RUNG-PLATEAU-PREMISE"));
        assert!(output.contains(r#""densities":{"status":"estimated""#));
        assert!(output.contains(r#""regime":"gel-throughout""#));
    }
    // With both in °C the difference is right, and the modulus would be eleven times too low.
    let mut both = plateau_args();
    for (at, celsius) in [(3, "27"), (4, "27"), (11, "5"), (12, "10"), (17, "10")] {
        both[at] = celsius;
    }
    let output = success(&add_options(base.clone(), &both));
    assert!(output.contains(r#""plateau":{"status":"refused""#));
    assert!(output.contains("5 °C is 278.15 K"), "{output}");
    both[11] = "278";
    both[12] = "283";
    let output = success(&add_options(base.clone(), &both));
    assert!(output.contains(r#""plateau":{"status":"refused""#));
    assert!(output.contains("27 °C is 300.15 K"), "{output}");
    let missing_volume = success(&add_options(command(false), &plateau_args()));
    assert!(missing_volume.contains("FCHEM-ID-MISSING-AXIS"));
    assert!(missing_volume.contains("--dry-volume-m3"));
    assert!(missing_volume.contains(r#""sol_fraction":{"lo":"#));
}

#[test]
fn water_connectivity_and_functionality_are_required_declarations() {
    let no_water_model = cli::execute(&command(true));
    assert_eq!(no_water_model.exit_code, 2);
    assert!(no_water_model.output.contains("water"));

    let with_water = success(&add_options(
        command(true),
        &["--water-network", "bifunctional-linker"],
    ));
    assert!(with_water.contains(r#""water_model":"bifunctional-linker""#));
    assert!(with_water.contains(r#""participating_water_mass_g":"1""#));

    let mut absent_profile = command(false);
    let i = absent_profile
        .iter()
        .position(|arg| arg == "--functionality")
        .unwrap();
    absent_profile.drain(i..i + 4);
    assert_eq!(cli::execute(&absent_profile).exit_code, 2);
    let mut invalid_conversion = command(false);
    invalid_conversion[1] = "1.01".into();
    invalid_conversion[2] = "1.01".into();
    assert_eq!(cli::execute(&invalid_conversion).exit_code, 2);
}

#[test]
fn a_ranged_property_needs_a_point_selection_that_is_preserved_in_the_output() {
    let mut args = command(false);
    let oh = args.iter().position(|arg| arg == "--oh").unwrap();
    args[oh + 2] = "900".into();
    let unselected = cli::execute(&args);
    assert_eq!(unselected.exit_code, 2);
    assert!(
        unselected
            .output
            .contains("explicit equivalent-count selection")
    );

    let chosen = success(&add_options(
        args.clone(),
        &["--select-equivalents", "poly", "9/10"],
    ));
    assert!(chosen.contains(r#""selected_equivalents":{"iso":"1","poly":"9/10"}"#));
    assert!(chosen.contains(r#""r":"9/10""#));
    assert!(chosen.contains(r#""source":"synthetic OH number""#));
    let invalid = add_options(args, &["--select-equivalents", "poly", "11/10"]);
    assert_eq!(cli::execute(&invalid).exit_code, 2);
}

#[test]
fn mixture_number_and_mass_fractions_remain_distinct_and_duplicate_options_refuse() {
    let mut args = command(false);
    let i = args
        .iter()
        .position(|arg| arg == "--functionality")
        .unwrap();
    args.drain(i..i + 4);
    let output = success(&add_options(
        args,
        &[
            "--functionality-mixture",
            "poly",
            "2",
            "synthetic mixture",
            "1",
            "1/2",
            "1/4",
            "3",
            "1/2",
            "3/4",
        ],
    ));
    assert!(output.contains(r#""number_average":"2","group_average":"5/2""#));
    assert!(output.contains(r#""number_fraction":"1/2","mass_fraction":"1/4""#));

    let duplicate = add_options(
        command(false),
        &["--conversion", "1", "1", "illustrative", "duplicate"],
    );
    assert_eq!(cli::execute(&duplicate).exit_code, 2);
    assert!(
        cli::execute(&words(&["--help"]))
            .output
            .contains("--dry-volume-m3")
    );
}

#[test]
fn declared_scission_reports_surviving_network_without_replacing_initial_conversion() {
    let output = success(&add_options(
        command(false),
        &[
            "--scission",
            "1/4",
            "1/4",
            "illustrative",
            "synthetic bond-loss support",
            "--scission-model",
            "uniform-independent-ab",
        ],
    ));
    assert!(output.contains(r#""initial_conversion_a":{"quantity":{"lo":"1","hi":"1""#));
    assert!(output.contains(r#""occupied_bond_probability_a":{"lo":"3/4","hi":"3/4","unit":"1"}"#));
    assert!(output.contains(r#""fraction_cleaved":{"quantity":{"lo":"1/4","hi":"1/4""#));
    assert!(output.contains(r#""source":"synthetic bond-loss support""#));
    assert!(output.contains(r#""exact_fraction":"1/2""#));
    assert!(output.contains(r#""surviving_network":{"regime":"gel-throughout""#));
    assert!(output.contains(r#""service_time":null"#));
    assert!(output.contains("post-scission mechanics needs its own reference state"));
    assert!(output.contains(r#""bond_population":"all initially formed A-B bonds""#));

    let complete = success(&add_options(
        command(false),
        &[
            "--scission",
            "1",
            "1",
            "illustrative",
            "complete deletion",
            "--scission-model",
            "uniform-independent-ab",
        ],
    ));
    assert!(complete.contains(r#""surviving_network":{"regime":"no-gel""#));
    assert!(complete.contains(r#""effective_strand_mol":{"lo":0,"hi":0,"unit":"mol"}"#));
}

#[test]
fn incomplete_selective_duplicate_or_invalid_scission_declarations_refuse() {
    let cases: &[&[&str]] = &[
        &[
            "--scission",
            "0",
            "0.2",
            "illustrative",
            "missing assumption",
        ],
        &["--scission-model", "uniform-independent-ab"],
        &["--scission-model", "selective-urethane"],
        &[
            "--scission",
            "-0.1",
            "0.2",
            "illustrative",
            "invalid support",
            "--scission-model",
            "uniform-independent-ab",
        ],
        &[
            "--scission",
            "0",
            "1.1",
            "illustrative",
            "invalid support",
            "--scission-model",
            "uniform-independent-ab",
        ],
        &[
            "--scission-model",
            "uniform-independent-ab",
            "--scission-model",
            "uniform-independent-ab",
        ],
    ];
    for options in cases {
        let result = cli::execute(&add_options(command(false), options));
        assert_eq!(result.exit_code, 2, "{options:?}: {}", result.output);
        assert!(result.output.contains(r#""schema":"fchem.refusal.v1""#));
    }
    let help = success(&words(&["--help"]));
    assert!(help.contains("--scission-model uniform-independent-ab"));
}

#[test]
fn equilibrium_young_reports_one_permanent_member_and_its_bulk_declaration() {
    let mut flags = [
        "--equilibrium-young",
        "affine",
        "isotropic-dry",
        "1000000000",
        "2000000000",
        "illustrative",
        "synthetic relaxed bulk",
        "synthetic uniform network",
        "295",
        "305",
        "0",
        "1",
    ];
    for member in ["affine", "phantom", "trapped"] {
        flags[1] = member;
        let above = success(&add_options(entanglement_command("1"), &flags));
        assert!(above.contains(r#""equilibrium_young":{"status":"estimated""#));
        assert!(above.contains(&format!(r#""member":"{member}","symmetry":"isotropic""#)));
        assert!(above.contains(r#""source":"synthetic relaxed bulk""#));
        assert!(above.contains(r#""young_modulus":{"lo":"#));
        let below = success(&add_options(entanglement_command("0.5"), &flags));
        assert!(below.contains(r#""young_modulus":{"lo":0,"hi":0,"unit":"Pa"}"#));
    }
    // The untrapped finite-frequency amplitude is positive below gel.
    // Substituting it for the permanent term must refuse.
    flags[1] = "temporary";
    let bad = success(&add_options(entanglement_command("0.5"), &flags));
    assert!(bad.contains(r#""equilibrium_young":{"status":"refused""#));
    assert!(bad.contains("FCHEM-RUNG-SLOT-SEMANTICS"));
    assert!(bad.contains(r#""trapped_entanglement":{"status":"estimated""#));

    flags[1] = "affine";
    for (index, invalid) in [
        (2, "cellular"),
        (7, "different phase"),
        (8, "301"),
        (11, "0.5"),
    ] {
        let mut invalid_flags = flags;
        invalid_flags[index] = invalid;
        let record = success(&add_options(entanglement_command("1"), &invalid_flags));
        assert!(record.contains(r#""equilibrium_young":{"status":"refused""#));
        assert!(record.contains("FCHEM-RUNG-SLOT-SEMANTICS"));
        assert!(record.contains(r#""affine_permanent_shear":{"lo":"#));
    }
    // 2 GPa typed as 2 Pa or 2000 Pa, and a range with one end outside.
    for (low, high, said) in [
        ("2", "2", "a bulk modulus of 2 Pa does not fit"),
        ("2000", "2000", "a bulk modulus of 2000 Pa does not fit"),
        (
            "50000000",
            "2000000000",
            "a bulk modulus of 50000000 Pa does not fit",
        ),
        (
            "1000000000",
            "200000000000",
            "a bulk modulus of 200000000000 Pa does not fit",
        ),
    ] {
        let mut invalid_flags = flags;
        (invalid_flags[3], invalid_flags[4]) = (low, high);
        let record = success(&add_options(entanglement_command("1"), &invalid_flags));
        assert!(
            record.contains(r#""equilibrium_young":{"status":"refused""#),
            "{record}"
        );
        assert!(record.contains(said), "{record}");
        assert!(record.contains(r#""affine_permanent_shear":{"lo":"#));
    }
    flags[8] = "22";
    flags[9] = "32";
    let record = success(&add_options(entanglement_command("1"), &flags));
    assert!(record.contains(r#""equilibrium_young":{"status":"refused""#));
    assert!(record.contains("22 °C is 295.15 K"), "{record}");
}

#[test]
fn deformed_shear_uses_the_labelled_prestate_on_the_recipe_bound_network() {
    let mut flags = [
        "--deformed-shear",
        "phantom",
        "synthetic uniform network",
        "lab XYZ",
        "conditioned film",
        "measured dimensions",
        "1",
        "0",
        "0",
        "0",
        "1",
        "0",
        "0",
        "0",
        "3",
    ];
    let output = success(&add_options(entanglement_command("1"), &flags));
    assert!(output.contains(r#""deformed_shear":{"status":"estimated""#));
    assert!(
        output
            .contains(r#""dry_to_current_F":[["1","0","0"],["0","1","0"],["0","0","3"]],"J":"3""#)
    );
    assert!(output.contains(r#""frame":"lab XYZ","checkpoint":"conditioned film""#));
    assert_eq!(output.matches(r#""displacement_axis":"#).count(), 6);
    let pregel = success(&add_options(entanglement_command("0.5"), &flags));
    assert_eq!(
        pregel
            .matches(r#""tangent":{"lo":0,"hi":0,"unit":"Pa"}"#)
            .count(),
        6
    );

    for (index, invalid) in [(1, "trapped"), (2, "another phase"), (3, ""), (14, "-1")] {
        let saved = flags[index];
        flags[index] = invalid;
        let record = success(&add_options(entanglement_command("1"), &flags));
        assert!(
            record.contains(r#""deformed_shear":{"status":"refused""#),
            "{record}"
        );
        assert!(record.contains(r#""affine_permanent_shear":{"lo":"#));
        flags[index] = saved;
    }
    // The diagonal in percent, then both ends of what is possible.
    for (diagonal, said) in [
        (
            ["100", "100", "100"],
            Some("gives 1000000 times the volume of the dry network"),
        ),
        (["10", "10", "11"], Some("gives 1100 times")),
        (["10", "10", "10"], None),
        (["1", "1", "0.5"], None),
        (["1", "1", "0.4"], Some("gives 0.4 times")),
    ] {
        [flags[6], flags[10], flags[14]] = diagonal;
        let record = success(&add_options(entanglement_command("1"), &flags));
        let status = if said.is_some() {
            "refused"
        } else {
            "estimated"
        };
        assert!(
            record.contains(&format!(r#""deformed_shear":{{"status":"{status}""#)),
            "{record}"
        );
        assert!(
            record.contains(said.unwrap_or("dry_to_current_F")),
            "{record}"
        );
    }
}

#[test]
fn service_face_load_emits_labelled_nominal_and_current_stresses() {
    let gradient = [
        "--deformed-shear",
        "phantom",
        "synthetic uniform network",
        "lab XYZ",
        "conditioned film",
        "synthetic thickness",
        "1",
        "0",
        "0",
        "0",
        "1",
        "0",
        "0",
        "0",
        "3",
    ];
    let base = add_options(entanglement_command("1"), &gradient);
    let boundary = [
        "--face-normal-stress",
        "0",
        "0",
        "1",
        "-20",
        "-10",
        "illustrative",
        "service pressure",
        "lab XYZ",
        "conditioned film",
    ];
    let record = success(&add_options(base.clone(), &boundary));
    assert!(record.contains(r#""loaded_stress":{"status":"estimated""#));
    assert!(record.contains(r#""cauchy_per_current_area":[["#));
    assert!(record.contains(r#""first_piola_per_dry_area":[["#));
    assert!(record.contains(r#""traction_per_current_area":["#));
    assert!(record.contains("service pressure"));

    for (index, replacement) in [(8, "other frame"), (9, "other checkpoint"), (3, "0")] {
        let mut invalid = boundary;
        invalid[index] = replacement;
        let record = success(&add_options(base.clone(), &invalid));
        assert!(record.contains(r#""loaded_stress":{"status":"refused""#));
        assert!(record.contains(r#""deformed_shear":{"status":"estimated""#));
    }
    let absent = success(&add_options(entanglement_command("1"), &boundary));
    assert!(absent.contains(r#""deformed_shear":{"status":"refused""#));
    assert!(absent.contains("--deformed-shear"));
    assert!(!success(&base).contains("loaded_stress"));
}
