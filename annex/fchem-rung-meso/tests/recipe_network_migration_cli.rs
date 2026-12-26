//! User-recipe identities, physical masses and explicit transport assumptions
//! survive the complete PU -> network -> inventory -> migration path.

use std::path::Path;

use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::RecipeDecl;
use fchem_rung_meso::cli::recipe_network_migration as cli;
use fchem_rung_meso::migration::{MobileOrigin, SinkModel};

const COATING: &str =
    include_str!("../../../crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml");
const RATIO: &str = include_str!("data/recipe-network-migration/illustrative-ratio.toml");
const STATE: &str = "declared nonreacting control state";
const DIOL_EQ: &str = "32/229";
const TRIOL_EQ: &str = "660/11221";
const NCO_EQ: &str = "2074197/9626015";

fn r(value: &str) -> Rational {
    value.parse().unwrap()
}

fn bounds(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(r(lo), r(hi)).unwrap()
}

fn words(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn path(relative: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(relative)
        .to_str()
        .unwrap()
        .to_owned()
}

fn transport() -> Vec<String> {
    words(&[
        "--film-basis",
        "retained-batch",
        "synthetic closed batch; all charged mass retained without evaporation or gas escape",
        "--inventory-source",
        "selected network precursor shares plus declared physical-slot mobility",
        "--model",
        "finite-slab",
        "--area-m2",
        "1",
        "--thickness-m",
        "0.001",
        "--temperature-k",
        "300",
        "--time-s",
        "1000",
        "--state",
        STATE,
        "--face",
        "top",
        "--fixed-domain",
        "1",
        "1",
        "1",
        "0",
        "synthetic fixed nonswelling film",
        "--experiment-source",
        "uniform film; top perfect sink and sealed substrate",
        "--diffusion-semantics",
        "fick-mutual",
        "polymer",
        "mass-per-current-volume",
    ])
}

fn bin_details(args: &mut Vec<String>, bin: &str) {
    args.extend(words(&[
        "--bin-support",
        bin,
        "290",
        "310",
        "0",
        "10000",
        STATE,
        "synthetic constant mutual-D support through depletion",
        "--bin-assumption",
        bin,
        "independent transport pseudobin; molecular fragments are not identified",
        "no reaction or stoichiometric binding after the declared state",
    ]));
}

fn network_bin(args: &mut Vec<String>, slot: &str, functionality: &str, bin: &str, d: &str) {
    args.extend(words(&[
        "--network-bin",
        slot,
        functionality,
        bin,
        d,
        d,
        "illustrative",
        "synthetic mutual diffusion declaration",
    ]));
    bin_details(args, bin);
}

/// This complete invocation is also the process-level JSON smoke-test control.
fn coating_command() -> Vec<String> {
    let mut args = transport();
    args.extend(words(&[
        "--conversion",
        "0.95",
        "1",
        "illustrative",
        "independent conversion support; route not simulated",
        "--functionality",
        "polyester_diol",
        "2",
        "illustrative diol functionality",
        "--functionality",
        "triol",
        "3",
        "illustrative triol functionality",
        "--functionality",
        "hdi_trimer",
        "3",
        "illustrative HDI-trimer functionality",
        "--select-equivalents",
        "polyester_diol",
        DIOL_EQ,
        "--select-equivalents",
        "triol",
        TRIOL_EQ,
        "--select-equivalents",
        "hdi_trimer",
        NCO_EQ,
        "--water-network",
        "bifunctional-linker",
    ]));
    network_bin(
        &mut args,
        "polyester_diol",
        "2",
        "diol-sol",
        "1/10000000000000",
    );
    network_bin(&mut args, "triol", "3", "triol-sol", "1/1000000000000000");
    network_bin(&mut args, "hdi_trimer", "3", "iso-sol", "1/10000000000000");
    args.extend(words(&[
        "--water-bin",
        "water-sol",
        "1/1000000000000000",
        "1/1000000000000000",
        "illustrative",
        "synthetic water-attribution diffusivity",
    ]));
    bin_details(&mut args, "water-sol");
    args.extend(words(&[
        "--excluded-bin",
        "solvent",
        "solvent-mobile",
        "20",
        "40",
        "1/1000000000000",
        "1/1000000000000",
        "illustrative",
        "synthetic solvent mutual diffusivity",
        "--immobile-remainder",
        "solvent",
        "unassigned solvent mass is retained and immobile in this control",
        "--immobile-remainder",
        "catalyst",
        "catalyst retained with no mobile fraction in this control",
    ]));
    bin_details(&mut args, "solvent-mobile");
    args.extend(words(&["--bound-pu", "--recipe"]));
    args.push(path(
        "../../crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml",
    ));
    args.extend(words(&[
        "--residual-water-g",
        "0",
        "0",
        "illustrative",
        "explicitly no additional moisture",
        "--exclude",
        "solvent",
        "no participating PU sites in this selected model",
        "--exclude",
        "catalyst",
        "no participating PU sites in this selected model",
    ]));
    args
}

fn option(args: &[String], flag: &str) -> usize {
    args.iter().position(|value| value == flag).unwrap()
}

fn named_option(args: &[String], flag: &str, key: &str) -> usize {
    args.windows(2)
        .position(|values| values[0] == flag && values[1] == key)
        .unwrap()
}

fn set(args: &mut [String], flag: &str, offset: usize, value: &str) {
    let index = option(args, flag);
    args[index + offset] = value.to_owned();
}

fn remove(args: &mut Vec<String>, flag: &str, count: usize) {
    let index = option(args, flag);
    args.drain(index..index + count + 1);
}

fn remove_named(args: &mut Vec<String>, flag: &str, key: &str, count: usize) {
    let index = named_option(args, flag, key);
    args.drain(index..index + count + 1);
}

fn with_scission(mut args: Vec<String>, lo: &str, hi: &str) -> Vec<String> {
    args.splice(
        0..0,
        words(&[
            "--scission",
            lo,
            hi,
            "illustrative",
            "independently declared bond-loss support",
            "--scission-model",
            "uniform-independent-ab",
        ]),
    );
    args
}

fn refused(args: &[String], reason: &str) -> String {
    let result = cli::execute(args);
    assert_eq!(result.exit_code, 2, "{}", result.output);
    assert_eq!(result.output.lines().count(), 1);
    assert!(
        result
            .output
            .contains(r#""schema":"fchem.refusal.v1","ok":false"#)
    );
    assert!(
        result.output.contains(reason),
        "{reason}: {}",
        result.output
    );
    assert!(result.output.contains(r#""next_actions":["#));
    assert!(!result.output.contains(r#""next_actions":[]"#));
    assert!(!result.output.contains(r#""transferred_mass""#));
    result.output
}

#[test]
fn original_recipe_candidate_and_full_physical_batch_survive_every_stage() {
    let original = RecipeDecl::from_toml(COATING).unwrap().compile().unwrap();
    let args = coating_command();
    let prepared = cli::prepare(&args).unwrap();
    let bound = prepared.bridge.bound();
    assert_eq!(bound.pu().formulation(), &original.spec);
    assert_eq!(bound.pu().slot_masses_g(), original.spec.amounts());
    match &prepared.route {
        cli::bound_pu::InputRoute::Recipe(route) => assert_eq!(route, &original.route),
        _ => panic!("typed recipe route was replaced"),
    }
    assert_eq!(bound.selected_equivalents()["polyester_diol"], r(DIOL_EQ));
    assert_eq!(bound.selected_equivalents()["triol"], r(TRIOL_EQ));
    assert_eq!(bound.selected_equivalents()["hdi_trimer"], r(NCO_EQ));
    assert_eq!(
        prepared.bridge.solution().conversion_a(),
        bounds("0.95", "1")
    );
    assert_eq!(prepared.bridge.assignments().len(), 4);
    assert!(
        prepared
            .bridge
            .assignments()
            .contains_key("participating-water")
    );
    let full_mass = bound.pu().batch_mass_g().checked_div(r("1000")).unwrap();
    assert_eq!(prepared.bridge.inventory().film_mass_kg(), full_mass);
    assert_eq!(prepared.bridge.inventory(), prepared.result.inventory());
    assert_eq!(
        bound
            .input()
            .total_mass_g()
            .checked_add(r("40.05"))
            .unwrap(),
        bound.pu().batch_mass_g()
    );
    assert!(prepared.bridge.inventory().is_underidentified());
    assert!(prepared.result.is_underidentified());
    assert_eq!(prepared.result.experiment().model(), SinkModel::FiniteSlab);

    let output = cli::execute(&args);
    assert_eq!(output.exit_code, 0, "{}", output.output);
    assert_eq!(output.output.lines().count(), 1);
    for retained in [
        original.spec.id().display(),
        original.route.as_ref().unwrap().id().display(),
        original.candidate().unwrap().id().display(),
        r#""schema":"fchem.recipe-network-migration.v1""#.into(),
        r#""model_status":"Estimated","authority":"unadmitted","admitted":false,"grants":[]"#
            .into(),
        r#""input_mode":"recipe-file""#.into(),
        r#""route_executed":false"#.into(),
        r#""conversion_from_route":false"#.into(),
        r#""film_basis":"retained-batch""#.into(),
        "synthetic water-attribution diffusivity".into(),
        "outer relaxation".into(),
        "ILLUSTRATIVE-ESTER-DIOL".into(),
        "source_documents_verified".into(),
    ] {
        assert!(
            output.output.contains(&retained),
            "{retained}: {}",
            output.output
        );
    }
    assert_eq!(output.output, cli::execute(&args).output);
}

#[test]
fn excluded_slot_mobility_and_immobile_remainder_close_to_its_own_mass() {
    let args = coating_command();
    let prepared = cli::prepare(&args).unwrap();
    let solvent = prepared
        .excluded_slots
        .iter()
        .find(|row| row.slot == "solvent")
        .unwrap();
    assert_eq!(solvent.retained_mass_g, r("40"));
    assert_eq!(solvent.mobile_mass_g, bounds("20", "40"));
    assert_eq!(solvent.immobile_remainder_g, bounds("0", "20"));
    assert!(
        solvent
            .immobile_source
            .as_ref()
            .unwrap()
            .contains("retained and immobile")
    );
    let supplement = &prepared.bridge.declared_non_sol()[0];
    assert_eq!(supplement.id(), "solvent-mobile");
    assert_eq!(supplement.origin(), MobileOrigin::Additive);
    assert_eq!(supplement.bulk_mass_kg(), bounds("0.02", "0.04"));
    assert_eq!(prepared.bridge.declared_non_sol().len(), 1);

    let mut missing = args.clone();
    remove_named(&mut missing, "--immobile-remainder", "solvent", 2);
    refused(
        &missing,
        "chemical inactivity does not establish immobility",
    );
    let mut missing = args.clone();
    remove_named(&mut missing, "--immobile-remainder", "catalyst", 2);
    refused(&missing, "catalyst");
    let mut excess = args.clone();
    set(&mut excess, "--excluded-bin", 4, "41");
    refused(&excess, "exceeds its retained physical recipe mass");
    let mut reactive = args.clone();
    set(&mut reactive, "--excluded-bin", 1, "polyester_diol");
    refused(&reactive, "outside the network-excluded mass inventory");

    let mut fully_mobile = args;
    set(&mut fully_mobile, "--excluded-bin", 3, "40");
    remove_named(&mut fully_mobile, "--immobile-remainder", "solvent", 2);
    let fully_mobile = cli::prepare(&fully_mobile).unwrap();
    let solvent = fully_mobile
        .excluded_slots
        .iter()
        .find(|row| row.slot == "solvent")
        .unwrap();
    assert_eq!(solvent.immobile_remainder_g, bounds("0", "0"));
    assert!(solvent.immobile_source.is_none());
}

/// The plan's coating after its solvent has left: declared so, or from a recipe file without the solvent line.
fn dry_coating(declared: bool) -> Vec<String> {
    let mut args = coating_command();
    remove_named(&mut args, "--excluded-bin", "solvent", 8);
    remove_named(&mut args, "--bin-support", "solvent-mobile", 7);
    remove_named(&mut args, "--bin-assumption", "solvent-mobile", 3);
    remove_named(&mut args, "--immobile-remainder", "solvent", 2);
    if declared {
        set(&mut args, "--film-basis", 1, "dried-batch");
        let at = option(&args, "--bound-pu");
        args.splice(
            at..at,
            words(&["--evaporated", "solvent", "flash and cure"]),
        );
        return args;
    }
    remove_named(&mut args, "--exclude", "solvent", 2);
    let without: Vec<&str> = COATING
        .lines()
        .filter(|line| !line.contains("role = \"solvent\""))
        .collect();
    assert_eq!(without.len() + 1, COATING.lines().count());
    let file = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("no-solvent-{}.toml", std::process::id()));
    std::fs::write(&file, without.join("\n")).unwrap();
    set(&mut args, "--recipe", 1, file.to_str().unwrap());
    args
}

#[test]
fn an_evaporated_solvent_leaves_the_same_film_as_a_recipe_without_it() {
    let dried = cli::prepare(&dry_coating(true)).unwrap();
    let never = cli::prepare(&dry_coating(false)).unwrap();
    let batch_g = dried.bridge.bound().pu().batch_mass_g();
    let film_kg = batch_g
        .checked_sub(r("40"))
        .and_then(|left| left.checked_div(r("1000")))
        .unwrap();
    assert_eq!(dried.bridge.inventory().film_mass_kg(), film_kg);
    assert_eq!(dried.bridge.inventory(), never.bridge.inventory());
    assert_eq!(
        never.bridge.bound().pu().batch_mass_g(),
        batch_g.checked_sub(r("40")).unwrap()
    );
    let [gone] = &dried.evaporated_slots[..] else {
        panic!("one ingredient evaporated")
    };
    assert_eq!((gone.slot.as_str(), gone.mass_g), ("solvent", r("40")));
    assert_eq!(gone.source, "flash and cure");
    assert!(never.evaporated_slots.is_empty());
    // The catalyst is still in the film and still needs its account.
    assert_eq!(dried.excluded_slots.len(), 1);
    assert_eq!(dried.excluded_slots[0].slot, "catalyst");
    let mut unaccounted = dry_coating(true);
    remove_named(&mut unaccounted, "--immobile-remainder", "catalyst", 2);
    let said = refused(&unaccounted, "retained mass in excluded slot");
    assert!(
        said.contains("evaporated: --evaporated catalyst SOURCE. If")
            && said.contains("The batch holds 0.05 g of it."),
        "{said}"
    );

    let transport = |declared| {
        let said = cli::execute(&dry_coating(declared));
        assert_eq!(said.exit_code, 0, "{}", said.output);
        let (_, result) = said.output.split_once(r#""transport":"#).unwrap();
        let (result, scope) = result.split_once(r#""scope_limits":"#).unwrap();
        assert_eq!(scope.contains("declared to have left completely"), declared);
        assert_eq!(
            scope.contains("whole physical recipe batch remains"),
            !declared
        );
        result.to_owned()
    };
    assert!(transport(true).contains(r#""film_density":"#));
    assert_eq!(transport(true), transport(false));
}

#[test]
fn every_precursor_including_water_needs_its_own_complete_assignment() {
    let mut missing_water = coating_command();
    remove(&mut missing_water, "--water-bin", 5);
    remove_named(&mut missing_water, "--bin-support", "water-sol", 7);
    remove_named(&mut missing_water, "--bin-assumption", "water-sol", 3);
    refused(
        &missing_water,
        "participating water requires an explicit --water-bin",
    );

    let mut missing_diol = coating_command();
    remove_named(&mut missing_diol, "--network-bin", "polyester_diol", 7);
    remove_named(&mut missing_diol, "--bin-support", "diol-sol", 7);
    remove_named(&mut missing_diol, "--bin-assumption", "diol-sol", 3);
    refused(&missing_diol, "missing --network-bin for slot");

    let mut wrong_functionality = coating_command();
    set(&mut wrong_functionality, "--network-bin", 2, "3");
    refused(&wrong_functionality, "functionality 2");
    let mut duplicate = coating_command();
    set(&mut duplicate, "--water-bin", 1, "diol-sol");
    refused(&duplicate, "mobile-bin identifier");
    let mut orphan = coating_command();
    set(&mut orphan, "--bin-support", 1, "invented-bin");
    refused(&orphan, "--bin-support for");
    let mut no_fragment = coating_command();
    set(&mut no_fragment, "--bin-assumption", 2, "");
    refused(&no_fragment, "fragment-bin assumption");
    let mut reacting = coating_command();
    set(&mut reacting, "--bin-assumption", 3, "");
    refused(&reacting, "nonreacting network-bin premise");
}

#[test]
fn diffusion_semantics_and_full_state_support_remain_mandatory() {
    let mut raw_tracer = coating_command();
    set(&mut raw_tracer, "--diffusion-semantics", 1, "self-tracer");
    let output = refused(&raw_tracer, "FCHEM-RUNG-DIFFUSION-KIND");
    assert!(!output.contains(r#""model_status":"Estimated""#));

    let mut missing = coating_command();
    remove(&mut missing, "--diffusion-semantics", 3);
    refused(&missing, "--diffusion-semantics");
    let mut unsupported_temperature = coating_command();
    set(&mut unsupported_temperature, "--temperature-k", 1, "320");
    refused(
        &unsupported_temperature,
        "320 K is outside the constant-D declaration, which covers",
    );
    let mut wrong_state = coating_command();
    set(
        &mut wrong_state,
        "--state",
        1,
        "a different conversion state",
    );
    refused(
        &wrong_state,
        "is outside the constant-D declaration, which is for",
    );
    let mut unsupported_concentration = coating_command();
    set(&mut unsupported_concentration, "--bin-support", 5, "0");
    refused(&unsupported_concentration, "concentration");
    let mut negative_d = coating_command();
    set(&mut negative_d, "--network-bin", 4, "-1");
    refused(&negative_d, "diffusivity");
}

#[test]
fn omitted_or_incompatible_mass_recipe_and_model_premises_refuse() {
    let mut missing_mass = coating_command();
    remove(&mut missing_mass, "--film-basis", 2);
    refused(&missing_mass, "--film-basis retained-batch SOURCE");
    let mut missing_mass = dry_coating(true);
    remove(&mut missing_mass, "--film-basis", 2);
    refused(&missing_mass, "--film-basis dried-batch SOURCE");
    let mut hidden_drying = coating_command();
    set(&mut hidden_drying, "--film-basis", 1, "dry-network");
    refused(&hidden_drying, "retained-batch");
    let mut missing_moisture = coating_command();
    remove(&mut missing_moisture, "--residual-water-g", 4);
    refused(&missing_moisture, "--residual-water-g");
    let mut inferred_conversion = coating_command();
    remove(&mut inferred_conversion, "--conversion", 4);
    refused(&inferred_conversion, "--conversion");
    let mut bad_equivalents = coating_command();
    set(&mut bad_equivalents, "--select-equivalents", 2, "10");
    refused(&bad_equivalents, "outside the bound property support");
    let mut stale_id = coating_command();
    let other = RecipeDecl::from_toml(RATIO).unwrap().compile().unwrap();
    stale_id.extend(words(&["--expect-formulation", &other.spec.id().display()]));
    refused(&stale_id, "expected formulation identity");

    let mut cutoff_with_finite = coating_command();
    cutoff_with_finite.splice(0..0, words(&["--max-fourier-number", "0.01"]));
    refused(&cutoff_with_finite, "applies only to --model early-time");
    let mut no_early_cutoff = coating_command();
    set(&mut no_early_cutoff, "--model", 1, "early-time");
    refused(&no_early_cutoff, "--max-fourier-number");
    let mut changed_total = coating_command();
    changed_total.extend(words(&["--batch-g", "100"]));
    refused(&changed_total, "mass_g recipe commands");
}

fn ratio_command(batch: &str, area: &str) -> Vec<String> {
    let mut args = transport();
    set(&mut args, "--area-m2", 1, area);
    let original = RecipeDecl::from_toml(RATIO).unwrap().compile().unwrap();
    let scale = r(batch)
        .checked_div(original.spec.basis_total("feed").unwrap())
        .unwrap();
    // Independent nominal PU-CONV-1 reduction: 100 parts * 330 OH / 56105.
    let equivalents = r("6600/11221").checked_mul(scale).unwrap().to_string();
    args.extend(words(&[
        "--conversion",
        "0.95",
        "1",
        "illustrative",
        "declared ratio-recipe conversion support",
        "--functionality",
        "polyol",
        "3",
        "illustrative triol population",
        "--functionality",
        "isocyanate",
        "3",
        "illustrative trimer population",
        "--select-equivalents",
        "polyol",
        &equivalents,
        "--select-equivalents",
        "isocyanate",
        &equivalents,
    ]));
    network_bin(&mut args, "polyol", "3", "polyol-sol", "1/10000000000000");
    network_bin(
        &mut args,
        "isocyanate",
        "3",
        "isocyanate-sol",
        "1/1000000000000000",
    );
    args.extend(words(&["--bound-pu", "--recipe"]));
    args.push(path(
        "tests/data/recipe-network-migration/illustrative-ratio.toml",
    ));
    args.extend(words(&[
        "--batch-g",
        batch,
        "--residual-water-g",
        "0",
        "0",
        "illustrative",
        "explicitly dry ratio recipe",
    ]));
    args
}

#[test]
fn a_film_in_the_wrong_units_is_refused() {
    // 300 g on 1 m² with a thickness of 0.001 m has 300 kg/m³. The limits are 10 and 25,000 kg/m³, both included.
    for (thickness, fits) in [
        ("3/100", true),
        ("31/1000", false),
        ("3/250000", true),
        ("1/100000", false),
    ] {
        let mut args = ratio_command("300", "1");
        set(&mut args, "--thickness-m", 1, thickness);
        if fits {
            let report = cli::execute(&args);
            assert_eq!(report.exit_code, 0, "{thickness}: {}", report.output);
        } else {
            refused(
                &args,
                "--batch-g, --area-m2 and --thickness-m do not fit together",
            );
        }
    }
    let mut celsius = ratio_command("300", "1");
    set(&mut celsius, "--temperature-k", 1, "27");
    for bin in ["polyol-sol", "isocyanate-sol"] {
        let at = named_option(&celsius, "--bin-support", bin);
        celsius[at + 2] = "17".to_owned();
        celsius[at + 3] = "37".to_owned();
    }
    refused(&celsius, "--temperature-k: 27 K lies wholly below 150 K");
}

#[test]
fn labelled_assays_follow_physical_batch_scaling_into_migration() {
    for (batch, area) in [("300", "1"), ("600", "2")] {
        let mut args = ratio_command(batch, area);
        let manual = cli::prepare(&args).unwrap();
        for slot in ["polyol", "isocyanate"] {
            remove_named(&mut args, "--select-equivalents", slot, 2);
        }
        args.insert(0, "--select-nominals".to_owned());
        let selected = cli::prepare(&args).unwrap();
        assert!(selected.bridge.bound().used_labelled_nominals());
        assert_eq!(selected.bridge.bound().pu(), manual.bridge.bound().pu());
        assert_eq!(
            selected.bridge.bound().selected_equivalents(),
            manual.bridge.bound().selected_equivalents()
        );
        assert_eq!(selected.bridge.inventory(), manual.bridge.inventory());
        assert_eq!(selected.result, manual.result);
        let report = cli::execute(&args);
        assert_eq!(report.exit_code, 0, "{}", report.output);
        assert!(
            report
                .output
                .contains(r#""equivalent_selection":"labelled-assay-nominals""#)
        );
    }
}

#[test]
fn another_recipe_uses_its_explicit_physical_batch_without_inheriting_fixture_water() {
    let one = cli::prepare(&ratio_command("300", "1")).unwrap();
    let two = cli::prepare(&ratio_command("600", "2")).unwrap();
    assert_eq!(one.bridge.bound().pu().batch_mass_g(), r("300"));
    assert_eq!(two.bridge.bound().pu().batch_mass_g(), r("600"));
    assert_eq!(one.bridge.inventory().film_mass_kg(), r("0.3"));
    assert_eq!(two.bridge.inventory().film_mass_kg(), r("0.6"));
    assert_eq!(
        one.bridge.bound().pu().formulation().id(),
        two.bridge.bound().pu().formulation().id()
    );
    assert_eq!(one.bridge.assignments().len(), 2);
    assert!(!one.bridge.assignments().contains_key("participating-water"));
    assert!(one.excluded_slots.is_empty());
    for (name, amount) in one.bridge.bound().selected_equivalents() {
        assert_eq!(
            two.bridge.bound().selected_equivalents()[name],
            amount.checked_mul(r("2")).unwrap()
        );
    }
    let a = one.result.accumulation_kg_m2();
    let b = two.result.accumulation_kg_m2();
    assert!(a.lo() <= b.hi() && b.lo() <= a.hi());
    assert!((a.lo() - b.lo()).abs() <= a.hi() * 1e-10);
    assert!((a.hi() - b.hi()).abs() <= a.hi() * 1e-10);
    let mut no_scale = ratio_command("300", "1");
    remove(&mut no_scale, "--batch-g", 1);
    refused(&no_scale, "batch");
}

#[test]
fn mixed_functionality_populations_use_slot_and_functionality_selectors() {
    let mut args = ratio_command("300", "1");
    remove_named(&mut args, "--functionality", "polyol", 3);
    args.splice(
        0..0,
        words(&[
            "--functionality-mixture",
            "polyol",
            "2",
            "synthetic mixed triol/tetraol population",
            "3",
            "1/2",
            "1/2",
            "4",
            "1/2",
            "1/2",
        ]),
    );
    let mut extra = Vec::new();
    network_bin(
        &mut extra,
        "polyol",
        "4",
        "polyol-f4-sol",
        "1/100000000000000",
    );
    args.splice(0..0, extra);
    let prepared = cli::prepare(&args).unwrap();
    assert_eq!(prepared.bridge.assignments().len(), 3);
    let bound = prepared.bridge.bound();
    let polyol_populations = bound
        .input()
        .a()
        .iter()
        .filter(|population| {
            bound
                .species_slots()
                .get(population.name())
                .is_some_and(|slot| slot == "polyol")
        })
        .collect::<Vec<_>>();
    assert_eq!(polyol_populations.len(), 2);
    for population in polyol_populations {
        let bin = prepared.bridge.assignments()[population.name()].bin_id();
        assert_eq!(
            bin,
            if population.functionality() == 3 {
                "polyol-sol"
            } else {
                "polyol-f4-sol"
            }
        );
    }
    let mut unused = ratio_command("300", "1");
    let mut extra = Vec::new();
    network_bin(&mut extra, "polyol", "4", "absent-f4", "1/100000000000000");
    unused.splice(0..0, extra);
    refused(&unused, "no generated precursor population");
}

#[test]
fn conversion_and_time_are_consumed_without_altering_the_commanded_recipe() {
    let args = coating_command();
    let baseline = cli::prepare(&args).unwrap();
    let mut zero_time = args.clone();
    set(&mut zero_time, "--time-s", 1, "0");
    let zero = cli::prepare(&zero_time).unwrap();
    assert_eq!(zero.result.transferred_mass_kg().lo(), 0.0);
    assert_eq!(zero.result.transferred_mass_kg().hi(), 0.0);
    let mut no_conversion = args.clone();
    set(&mut no_conversion, "--conversion", 1, "0");
    set(&mut no_conversion, "--conversion", 2, "0");
    let ungelled = cli::prepare(&no_conversion).unwrap();
    assert!(ungelled.bridge.solution().sol_fraction().hi() >= 1.0);
    assert!(
        ungelled.bridge.inventory().chemical_sol_mass_kg().lo()
            > baseline.bridge.inventory().chemical_sol_mass_kg().hi()
    );
    assert_eq!(
        ungelled.bridge.bound().pu().formulation().id(),
        baseline.bridge.bound().pu().formulation().id()
    );
    let mut late = args.clone();
    set(&mut late, "--time-s", 1, "10000000000");
    let late = cli::prepare(&late).unwrap();
    assert!(late.result.transferred_mass_kg().lo() > baseline.result.transferred_mass_kg().hi());
    assert!(late.result.bulk_mass_kg().hi() > 0.0);
    let mut point = args;
    point.splice(0..0, words(&["--point"]));
    refused(&point, "FCHEM-RUNG-SOURCE-UNRESOLVED");
}

#[test]
fn uncertain_residual_water_requires_explicit_selection_through_transport() {
    let baseline = cli::prepare(&coating_command()).unwrap();
    let mut ranged = coating_command();
    set(&mut ranged, "--residual-water-g", 2, "0.1");
    set(
        &mut ranged,
        "--residual-water-g",
        4,
        "uncertain additional moisture support",
    );
    refused(&ranged, "explicit per-slot residual-water selection");

    let mut dry = ranged.clone();
    dry.splice(0..0, words(&["--residual-water", "solvent", "0"]));
    let selected_dry = cli::prepare(&dry).unwrap();
    assert_eq!(
        selected_dry
            .bridge
            .bound()
            .binding()
            .residual_water_by_slot_g["solvent"],
        Rational::ZERO
    );
    assert_eq!(
        selected_dry.bridge.bound().input(),
        baseline.bridge.bound().input()
    );
    assert_eq!(selected_dry.bridge.inventory(), baseline.bridge.inventory());
    let dry_output = cli::execute(&dry);
    assert_eq!(dry_output.exit_code, 0, "{}", dry_output.output);
    assert!(
        dry_output
            .output
            .contains(r#""attributed_residual_water_g":{"solvent":"0"}"#)
    );
    assert!(
        dry_output
            .output
            .contains("uncertain additional moisture support")
    );

    let mut wet = ranged;
    wet.splice(0..0, words(&["--residual-water", "solvent", "0.05"]));
    // Water is drawn from the retained solvent carrier, not added to the batch.
    set(&mut wet, "--excluded-bin", 4, "39.95");
    let selected_wet = cli::prepare(&wet).unwrap();
    assert_eq!(selected_wet.bridge.bound().water_mass_g(), r("0.11"));
    assert_eq!(
        selected_wet.bridge.bound().excluded_mass_g()["solvent"],
        r("39.95")
    );
    assert_eq!(
        selected_wet.bridge.inventory().film_mass_kg(),
        baseline.bridge.inventory().film_mass_kg()
    );
    assert_eq!(
        selected_wet.bridge.bound().pu().formulation().id(),
        baseline.bridge.bound().pu().formulation().id()
    );
}

#[test]
fn zero_scission_preserves_recipe_inventory_and_transport_but_retains_its_declaration() {
    let original_args = coating_command();
    let original = cli::prepare(&original_args).unwrap();
    let args = with_scission(original_args.clone(), "0", "0");
    let unchanged = cli::prepare(&args).unwrap();
    assert_eq!(unchanged.bridge.bound(), original.bridge.bound());
    assert_eq!(unchanged.design_record, original.design_record);
    assert_eq!(unchanged.bridge.inventory(), original.bridge.inventory());
    assert_eq!(unchanged.result, original.result);
    assert!(original.bridge.scission().is_none());
    let scission = unchanged.bridge.scission().unwrap();
    assert_eq!(scission.initial(), original.bridge.bound().input());
    assert_eq!(scission.scission().fraction().bounds(), bounds("0", "0"));
    assert_eq!(
        scission.initial().conversion_a().bounds(),
        bounds("0.95", "1")
    );
    let output = cli::execute(&args);
    assert_eq!(output.exit_code, 0, "{}", output.output);
    for retained in [
        r#""model":"uniform-independent-ab""#,
        r#""state_basis":"surviving connectivity after declared scission; original chemical conversion retained in binding""#,
        r#""endpoint_numerics":[{"occupied_bond_probability_a":"#,
        r#""service_time":null"#,
        "independent conversion support; route not simulated",
        "independently declared bond-loss support",
        "no continuing scission during transport",
    ] {
        assert!(
            output.output.contains(retained),
            "{retained}: {}",
            output.output
        );
    }
    let original_output = cli::execute(&original_args);
    assert!(
        original_output
            .output
            .contains(r#""scission":{"status":"absent""#)
    );
    assert!(
        original_output
            .output
            .contains(r#""endpoint_numerics":[{"conversion_a":"#)
    );
}

#[test]
fn complete_scission_keeps_the_physical_recipe_and_all_original_precursor_masses() {
    let original = cli::prepare(&coating_command()).unwrap();
    let args = with_scission(coating_command(), "1", "1");
    let released = cli::prepare(&args).unwrap();
    let bound = released.bridge.bound();
    let mass = bound.input().total_mass_g().checked_div(r("1000")).unwrap();
    assert!(
        released
            .bridge
            .inventory()
            .chemical_sol_mass_kg()
            .contains(mass)
    );
    assert_eq!(
        released.bridge.inventory().chemical_sol_mass_kg().hi(),
        mass
    );
    assert_eq!(
        released.bridge.inventory().film_mass_kg(),
        original.bridge.inventory().film_mass_kg()
    );
    assert_eq!(released.bridge.bound(), original.bridge.bound());
    assert_eq!(released.design_record, original.design_record);
    assert_eq!(
        released.bridge.declared_non_sol(),
        original.bridge.declared_non_sol()
    );
    assert_eq!(released.bridge.assignments(), original.bridge.assignments());
    assert!(
        released.bridge.inventory().chemical_sol_mass_kg().lo()
            > original.bridge.inventory().chemical_sol_mass_kg().hi()
    );
    for precursor in bound.input().a().iter().chain(bound.input().b()) {
        let bin_id = released.bridge.assignments()[precursor.name()].bin_id();
        let bin = released
            .bridge
            .inventory()
            .species()
            .iter()
            .find(|bin| bin.id() == bin_id)
            .unwrap();
        let expected = precursor.mass_g().checked_div(r("1000")).unwrap();
        assert!(bin.bulk_mass_kg().contains(expected));
        assert_eq!(bin.bulk_mass_kg().hi(), expected);
    }
    let output = cli::execute(&args);
    assert_eq!(output.exit_code, 0, "{}", output.output);
    let recipe = RecipeDecl::from_toml(COATING).unwrap().compile().unwrap();
    for identity in [
        recipe.spec.id().display(),
        recipe.route.as_ref().unwrap().id().display(),
        recipe.candidate().unwrap().id().display(),
    ] {
        assert!(output.output.contains(&identity));
    }
    assert!(output.output.contains(
        r#""model_status":"Estimated","authority":"unadmitted","admitted":false,"grants":[]"#
    ));
}

#[test]
fn a3_b3_damage_and_transport_match_independent_closed_forms() {
    let mut args = ratio_command("300", "1");
    set(&mut args, "--conversion", 1, "1");
    set(&mut args, "--conversion", 2, "1");
    set(&mut args, "--model", 1, "early-time");
    set(&mut args, "--time-s", 1, "100");
    args.splice(0..0, words(&["--max-fourier-number", "0.01"]));
    let undamaged = cli::prepare(&args).unwrap();
    let args = with_scission(args, "1/4", "1/4");
    let damaged = cli::prepare(&args).unwrap();
    // Equal A3/B3 group counts at initial conversion 1, then s=1/4:
    // surviving bond probability p=3/4 and the finite-branch root is
    // u=(1-p)/p=1/3, so each precursor's soluble fraction is u^3=1/27.
    let sol_mass = r("0.3").checked_div(r("27")).unwrap();
    assert!(
        damaged
            .bridge
            .inventory()
            .chemical_sol_mass_kg()
            .contains(sol_mass)
    );
    assert!(
        damaged.bridge.inventory().chemical_sol_mass_kg().lo()
            > undamaged.bridge.inventory().chemical_sol_mass_kg().hi()
    );
    let scission = damaged.bridge.scission().unwrap();
    assert_eq!(scission.occupied_bond_probability_a(), bounds("3/4", "3/4"));
    assert_eq!(scission.initial().conversion_a().bounds(), bounds("1", "1"));
    let as_f64 = |value: Rational| value.numerator() as f64 / value.denominator() as f64;
    let mut expected_transport = 0.0;
    for precursor in damaged
        .bridge
        .bound()
        .input()
        .a()
        .iter()
        .chain(damaged.bridge.bound().input().b())
    {
        let assignment = &damaged.bridge.assignments()[precursor.name()];
        let expected_mass = precursor.mass_g().checked_div(r("27000")).unwrap();
        let bin = damaged
            .bridge
            .inventory()
            .species()
            .iter()
            .find(|bin| bin.id() == assignment.bin_id())
            .unwrap();
        assert!(bin.bulk_mass_kg().contains(expected_mass));
        let d = as_f64(assignment.diffusion().d_m2_s().bounds().lo());
        expected_transport +=
            as_f64(expected_mass) * 2.0 * (d * 100.0 / std::f64::consts::PI).sqrt() / 0.001;
    }
    assert!(
        damaged
            .result
            .transferred_mass_kg()
            .contains(expected_transport),
        "{:?} / {expected_transport}",
        damaged.result.transferred_mass_kg()
    );
}

#[test]
fn conversion_and_scission_ranges_retain_interior_physical_realizations() {
    let mut args = ratio_command("300", "1");
    set(&mut args, "--conversion", 1, "3/5");
    set(&mut args, "--conversion", 2, "9/10");
    let args = with_scission(args, "1/10", "2/5");
    let ranged = cli::prepare(&args).unwrap();
    assert!(ranged.bridge.inventory().is_underidentified());
    assert!(ranged.result.is_underidentified());
    assert_eq!(
        ranged.bridge.solution().conversion_a(),
        bounds("9/25", "81/100")
    );
    assert_eq!(
        ranged.bridge.bound().input().conversion_a().bounds(),
        bounds("3/5", "9/10")
    );
    for p0 in ["3/5", "3/4", "9/10"] {
        for s in ["1/10", "1/4", "2/5"] {
            let occupied = r(p0)
                .checked_mul(Rational::ONE.checked_sub(r(s)).unwrap())
                .unwrap();
            let fraction = if occupied <= r("1/2") {
                Rational::ONE
            } else {
                let root = Rational::ONE
                    .checked_sub(occupied)
                    .unwrap()
                    .checked_div(occupied)
                    .unwrap();
                root.checked_mul(root).unwrap().checked_mul(root).unwrap()
            };
            let expected_total = r("0.3").checked_mul(fraction).unwrap();
            assert!(
                ranged
                    .bridge
                    .inventory()
                    .chemical_sol_mass_kg()
                    .contains(expected_total)
            );
            for precursor in ranged
                .bridge
                .bound()
                .input()
                .a()
                .iter()
                .chain(ranged.bridge.bound().input().b())
            {
                let expected = precursor
                    .mass_g()
                    .checked_div(r("1000"))
                    .unwrap()
                    .checked_mul(fraction)
                    .unwrap();
                let bin_id = ranged.bridge.assignments()[precursor.name()].bin_id();
                let bin = ranged
                    .bridge
                    .inventory()
                    .species()
                    .iter()
                    .find(|bin| bin.id() == bin_id)
                    .unwrap();
                assert!(
                    bin.bulk_mass_kg().contains(expected),
                    "{p0} / {s} / {}",
                    precursor.name()
                );
            }
        }
    }
    let mut point = args;
    point.splice(0..0, words(&["--point"]));
    refused(&point, "FCHEM-RUNG-SOURCE-UNRESOLVED");
}

#[test]
fn scission_requires_a_sourced_fraction_and_explicit_supported_model() {
    let valid = with_scission(coating_command(), "0.1", "0.2");
    let mut missing_model = valid.clone();
    remove(&mut missing_model, "--scission-model", 1);
    refused(&missing_model, "--scission-model");
    let mut missing_fraction = valid.clone();
    remove(&mut missing_fraction, "--scission", 4);
    refused(&missing_fraction, "--scission");
    let mut selective = valid.clone();
    set(&mut selective, "--scission-model", 1, "hydrolysis");
    refused(
        &selective,
        "selective cleavage requires a bond-resolved provider",
    );
    for (lo, hi) in [("-0.1", "0.2"), ("0.1", "1.1")] {
        let mut unsupported = valid.clone();
        set(&mut unsupported, "--scission", 1, lo);
        set(&mut unsupported, "--scission", 2, hi);
        refused(&unsupported, "fraction of initially formed bonds cleaved");
    }
    let mut command = valid.clone();
    set(&mut command, "--scission", 3, "command");
    refused(&command, "kind");
    let mut unsourced = valid.clone();
    set(&mut unsourced, "--scission", 4, "");
    refused(&unsourced, "source");
    let mut duplicate = valid.clone();
    duplicate.splice(
        0..0,
        words(&[
            "--scission",
            "0",
            "0",
            "illustrative",
            "another damage support",
        ]),
    );
    refused(&duplicate, "--scission");
    let mut missing_water = valid.clone();
    remove(&mut missing_water, "--water-bin", 5);
    remove_named(&mut missing_water, "--bin-support", "water-sol", 7);
    remove_named(&mut missing_water, "--bin-assumption", "water-sol", 3);
    refused(
        &missing_water,
        "participating water requires an explicit --water-bin",
    );
    let mut unsupported_state = valid;
    set(
        &mut unsupported_state,
        "--state",
        1,
        "a different damaged state",
    );
    refused(&unsupported_state, "state");
}

#[test]
fn help_is_bounded_and_flag_shaped_sources_are_consumed_as_values() {
    let help = cli::execute(&words(&["--help"]));
    assert_eq!(help.exit_code, 0);
    assert_eq!(help.output.lines().count(), 1);
    for flag in [
        "--network-bin",
        "--water-bin",
        "--excluded-bin",
        "--immobile-remainder",
        "--recipe",
        "retained-batch",
        "dried-batch",
        "--evaporated",
        "--scission",
        "--scission-model",
    ] {
        assert!(help.output.contains(flag));
    }
    let mut args = coating_command();
    set(&mut args, "--network-bin", 7, "--bound-pu");
    set(&mut args, "--film-basis", 2, "--recipe");
    let output = cli::execute(&args);
    assert_eq!(output.exit_code, 0, "{}", output.output);
    assert!(output.output.contains(r#""source":"--bound-pu""#));
    assert!(output.output.contains(r#""mass_premise":"--recipe""#));
    refused(&words(&["--network-bin", "slot"]), "--network-bin");
}
