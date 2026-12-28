#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/recipe.rs"]
mod cli;
#[path = "recipe_cli/point.rs"]
mod point;
mod support;

use std::io::{self, Read};

use fchem_formulation::RecipeDecl;
use fchem_formulation::recipe::toml::MAX_DOCUMENT_BYTES;

const COATING: &str = include_str!("data/recipes/illustrative-2k-pu-a.toml");
const FOAM: &str = include_str!("data/recipes/illustrative-visco-pcm-b.toml");

fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| (*v).to_owned()).collect()
}

#[test]
fn coating_report_keeps_exact_command_ranges_and_achieved_index_separate() {
    let out = cli::execute_document(COATING);
    assert_eq!(out.exit_code, 0, "{}", out.output);
    assert!(!out.output.contains('\n'));
    assert!(out.output.contains("\"schema\":\"fchem.recipe.report.v1\""));
    assert!(out.output.contains("\"value\":\"87151535349/2098471270\",\"unit\":\"g\",\"mode\":\"from_index_at_labelled_nominals\""));
    assert!(out.output.contains("\"required_isocyanate_mass\":{\"lo\":\"16855035516/425469863\",\"hi\":\"90027893118/2069593225\",\"unit\":\"g\"}"));
    assert!(out.output.contains("\"achieved_index_nominal\":{\"quantity\":{\"lo\":\"105\",\"hi\":\"105\",\"unit\":\"index\"}"));
    assert!(
        out.output
            .contains("\"achieved_index_range\":{\"quantity\":")
    );
    assert!(out.output.contains("\"admitted\":false"));
    assert!(out.output.contains("\"authority\":\"unadmitted\""));
    assert!(out.output.contains("\"origin\":\"illustrative\""));
    assert!(out.output.contains("\"source_documents_verified\":false"));
    assert!(!out.output.contains("\"origin\":\"measurement\""));
}

#[test]
fn identities_and_recipe_bases_come_from_the_compiled_document() {
    let expected = RecipeDecl::from_toml(COATING).unwrap().compile().unwrap();
    let out = cli::execute_document(COATING);
    for identity in [
        expected.spec.id().display(),
        expected.route.as_ref().unwrap().id().display(),
        expected.candidate().unwrap().id().display(),
    ] {
        assert!(out.output.contains(&identity), "{identity}");
    }
    for (name, basis) in expected.spec.derived() {
        assert!(out.output.contains(&format!("\"{name}\":{{\"total\":")));
        for (slot, fraction) in basis.fractions() {
            assert!(out.output.contains(&format!("\"{slot}\":\"{fraction}\"")));
        }
    }
    assert!(out.output.contains("\"basis_steps\":[{"));
    assert!(out.output.contains("\"compilation_receipts\":[{"));
    assert!(out.output.contains("\"atomic_weight_pack_blake3\":"));
}

#[test]
fn foam_report_preserves_pphp_reference_capsule_inputs_and_molecular_identity() {
    let out = cli::execute_document(FOAM);
    assert_eq!(out.exit_code, 0, "{}", out.output);
    assert!(out.output.contains("\"kind\":\"pphp\""));
    assert!(
        out.output
            .contains("\"reference_slots\":[\"polyol_a\",\"polyol_b\"]")
    );
    assert!(
        out.output
            .contains("\"value\":\"1434706003860957/31374455730100\",\"unit\":\"pphp\"")
    );
    assert!(out.output.contains("\"capsule_core_fraction\":{\"quantity\":{\"lo\":\"4/5\",\"hi\":\"9/10\",\"unit\":\"1\"},\"nominal\":\"17/20\""));
    assert!(out.output.contains("\"count_amines\":true"));
    assert!(out.output.contains("fchem:molecule:"));
    assert!(
        out.output
            .contains("100 g of the declared polyol reference slots")
    );
}

#[test]
fn no_target_index_is_an_identity_report_not_a_fabricated_balance() {
    let text = "schema = \"fchem.recipe.v1\"\nvalues = \"specification\"\nconversions = \"PU-CONV-1\"\nentry_basis = \"mass_fraction\"\nslot = [{ name = \"ethanol\", role = \"solvent\", smiles = \"CCO\", volatile = false, amount = \"1\" }]\n";
    let out = cli::execute_document(text);
    assert_eq!(out.exit_code, 0, "{}", out.output);
    for field in [
        "route",
        "candidate_design_id",
        "target_index",
        "balance_nominal",
        "balance_range",
        "achieved_index_nominal",
        "achieved_index_range",
    ] {
        assert!(out.output.contains(&format!("\"{field}\":null")), "{field}");
    }
    assert!(out.output.contains("\"kind\":\"mass_fraction\""));
    assert!(out.output.contains("no physical batch size inferred"));
}

#[test]
fn file_and_stdin_use_the_same_compiler_and_document_identity() {
    let path = format!(
        "{}/tests/data/recipes/illustrative-2k-pu-a.toml",
        env!("CARGO_MANIFEST_DIR")
    );
    let file = cli::execute(&[path], &mut io::empty());
    let stdin = cli::execute(&args(&["-"]), &mut COATING.as_bytes());
    assert_eq!(file.exit_code, 0, "{}", file.output);
    assert_eq!(file.output, stdin.output);
    assert_eq!(stdin.output, cli::execute_document(COATING).output);
}

#[test]
fn commanded_ratio_has_exactly_one_denominator() {
    let with_amount =
        |amount: &str| COATING.replace("amount = \"70\"", &format!("amount = \"{amount}\""));
    let ordinary = RecipeDecl::from_toml(COATING).unwrap().compile().unwrap();
    for amount in ["140 / 2", "105.0/1.5", "70"] {
        let parsed = RecipeDecl::from_toml(&with_amount(amount))
            .unwrap()
            .compile()
            .unwrap();
        assert_eq!(parsed.spec.id(), ordinary.spec.id());
        assert_eq!(parsed.balance_range, ordinary.balance_range);
    }
    // 35/(1/2) and 1/(2/3) are silently meaningful if a denominator is parsed
    // by another ratio reader. The recipe grammar allows only a decimal there.
    for amount in ["35/1/2", "1/2/3", "140/2/1", "70/1/1/1", "70/0"] {
        let out = cli::execute_document(&with_amount(amount));
        assert_eq!(out.exit_code, 2, "accepted {amount}");
        assert!(out.output.contains("FCHEM-ID-COMPOSITION-UNCLOSED"));
        assert!(!out.output.contains("formulation_id"));
    }
}

#[test]
fn core_and_shell_cannot_drop_provenance_from_a_non_grade_identity() {
    for part in ["core", "shell"] {
        for field in ["supplier", "spec", "spec_revision", "tier"] {
            let declaration = FOAM
                .lines()
                .find(|line| line.starts_with(&format!("{part} = ")))
                .unwrap();
            let replacement = format!(r#"{part} = {{ smiles = "CC", {field} = "T-QUARANTINE" }}"#);
            let rejected = cli::execute_document(&FOAM.replace(declaration, &replacement));
            assert_eq!(rejected.exit_code, 2, "{part} silently dropped {field}");
            assert!(rejected.output.contains("FCHEM-ID-COMPOSITION-UNCLOSED"));
            assert!(rejected.output.contains(part) && rejected.output.contains(field));
            assert!(!rejected.output.contains("formulation_id"));
        }
    }
}

#[test]
fn recipe_semantic_refusals_survive_the_command_boundary() {
    for changed in [
        COATING.replace("count_water = true", "count_water = false"),
        COATING.replace("role = \"water\",", "role = \"water\", smiles = \"CC\","),
        COATING.replace("amount = \"70\"", "amount = 70"),
        COATING.replace(", nominal = 112", ""),
    ] {
        let expected = RecipeDecl::from_toml(&changed)
            .and_then(|r| r.compile())
            .unwrap_err();
        let out = cli::execute_document(&changed);
        assert_eq!(out.exit_code, 2, "{}", out.output);
        assert!(
            out.output
                .contains(&format!("\"code\":\"{}\"", expected.code))
        );
        assert!(out.output.contains("\"next_actions\":["));
        assert!(!out.output.contains("\"formulation_id\":"));
    }
}

#[test]
fn invalid_utf8_and_read_errors_return_single_line_typed_refusals() {
    struct Broken;
    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("broken\ninput"))
        }
    }
    for out in [
        cli::execute(&args(&["-"]), &mut &[255_u8][..]),
        cli::execute(&args(&["-"]), &mut Broken),
    ] {
        assert_eq!(out.exit_code, 2);
        assert!(out.output.contains("FCHEM-ID-COMPOSITION-UNCLOSED"));
        assert!(!out.output.contains('\n'));
    }
}

#[test]
fn oversized_stream_reads_no_more_than_one_byte_past_the_limit() {
    struct Endless {
        read: usize,
    }
    impl Read for Endless {
        fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
            bytes.fill(b' ');
            self.read += bytes.len();
            Ok(bytes.len())
        }
    }
    let mut stream = Endless { read: 0 };
    let out = cli::execute(&args(&["-"]), &mut stream);
    assert_eq!(out.exit_code, 2);
    assert_eq!(stream.read, MAX_DOCUMENT_BYTES + 1);
    assert!(out.output.contains("exceeds 262144 bytes"));
}

#[test]
fn help_and_bad_arguments_never_read_stdin() {
    struct NoRead;
    impl Read for NoRead {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            panic!("unexpected input read")
        }
    }
    let help = cli::execute(&args(&["--help"]), &mut NoRead);
    assert_eq!(help.exit_code, 0);
    assert!(help.output.contains("fchem.recipe.help.v1"));
    for input in [
        vec![],
        args(&["--unknown"]),
        args(&["--help", "extra"]),
        vec!["x".repeat(4097)],
    ] {
        assert_eq!(cli::execute(&input, &mut NoRead).exit_code, 2);
    }
}

#[test]
fn missing_file_and_user_labels_are_escaped_without_corrupting_json_lines() {
    let missing = cli::execute(
        &args(&["/nonexistent/recipe-\"\\\n.toml"]),
        &mut io::empty(),
    );
    assert_eq!(missing.exit_code, 2);
    assert!(!missing.output.contains('\n'));
    let escaped = COATING.replace("illustrative-r1", "illustrative-\\\"r1\\\\source");
    let out = cli::execute_document(&escaped);
    assert_eq!(out.exit_code, 0, "{}", out.output);
    assert!(out.output.contains("illustrative-\\\"r1\\\\source"));
    assert!(!out.output.contains('\n'));
}

fn batch_record() -> String {
    let recipe = RecipeDecl::from_toml(COATING).unwrap().compile().unwrap();
    let mut text = format!(
        concat!(
            "schema = \"fchem.weighing.v1\"\norigin = \"illustrative\"\n",
            "formulation_id = \"{}\"\nprogrammed_total_g = \"{}\"\n",
            "source = \"test batch 1\"\ncalibration_source = \"test balance 2\"\n",
            "scale = [\"0.99\", \"1.01\"]\noffset_g = \"0\"\n[indicated_g]\n"
        ),
        recipe.spec.id().display(), recipe.spec.basis_total("feed").unwrap(),
    );
    for name in recipe.spec.slots().keys() {
        text.push_str(&format!("{name} = \"1\"\n"));
    }
    text
}

#[test]
fn weighed_command_binds_the_record_and_preserves_common_scale() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/recipes/illustrative-2k-pu-a.toml");
    let text = batch_record();
    let out = cli::execute(&args(&["weighed", path, "-"]), &mut text.as_bytes());
    assert_eq!(out.exit_code, 0, "{}", out.output);
    assert!(out.output.contains("\"schema\":\"fchem.weighed-feed.v1\""));
    assert!(out.output.contains("\"admitted\":false"));
    assert!(out.output.contains("\"corrected_total\":{\"lo\":\"297/50\",\"hi\":\"303/50\",\"unit\":\"g\"}"));
    assert_eq!(out.output.matches("\"fraction_projection\":{\"lo\":\"1/6\",\"hi\":\"1/6\"").count(), 6);
    assert!(out.output.contains("\"programmed_g\":\"70\""));
    assert!(!out.output.contains('\n'));

    for bad in [
        text.replace("programmed_total_g =", "wrong_field ="),
        text.replace("offset_g = \"0\"", "offset_g = \"-2\""),
        text.replace("triol = \"1\"", "extra = \"1\""),
        text.replace("calibration_source", "uncited_calibration"),
        text.replace("origin = \"illustrative\"", "origin = \"verified\""),
    ] {
        let out = cli::execute(&args(&["weighed", path, "-"]), &mut bad.as_bytes());
        assert_eq!(out.exit_code, 2, "{}", out.output);
        assert!(out.output.contains("\"ok\":false"));
    }
    assert_eq!(cli::execute(&args(&["weighed", "-", "-"]), &mut io::empty()).exit_code, 2);
}

#[test]
fn weighed_command_reports_achieved_pu_index_only_with_batch_chemistry() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/recipes/illustrative-2k-pu-a.toml");
    let record = batch_record();
    let plain = cli::execute(&args(&["weighed", path, "-"]), &mut record.as_bytes());
    assert_eq!(plain.exit_code, 0, "{}", plain.output);
    assert!(!plain.output.contains("\"pu\":"));
    let declared = format!(
        "{record}\n[pu]\nresidual_water_g = \"0\"\nresidual_water_source = \"dry assumption\"\n[pu.inactive]\nsolvent = \"no active sites\"\ncatalyst = \"no active sites\"\n"
    );
    let report = cli::execute(&args(&["weighed", path, "-"]), &mut declared.as_bytes());
    assert_eq!(report.exit_code, 0, "{}", report.output);
    assert!(report.output.contains("\"method\":\"shared-calibration-linear-fractional-extrema\""));
    assert!(report.output.contains("\"programmed_mass_index\":{"));
    assert!(report.output.contains("\"achieved_index\":{"));
    assert!(report.output.contains("\"admitted\":false"));
    for invalid in [
        declared.replace("residual_water_source", "undeclared_source"),
        declared.replace("solvent = \"no active sites\"", "unexpected = \"no active sites\""),
        declared.replace("residual_water_g = \"0\"", "residual_water_g = \"7\""),
    ] {
        let refusal = cli::execute(&args(&["weighed", path, "-"]), &mut invalid.as_bytes());
        assert_eq!(refusal.exit_code, 2, "{}", refusal.output);
        assert!(!refusal.output.contains("\"achieved_index\":"));
    }
}

fn run_weighed(path: &str, record: &str) -> cli::CliOutcome {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let mut child = Command::new("cargo")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["run", "--locked", "--quiet", "-j1"])
        .args(["--example", "recipe", "--"])
        .args(["weighed", path, "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run recipe example");
    child
        .stdin
        .take()
        .expect("piped stdin")
        .write_all(record.as_bytes())
        .expect("send observations");
    let out = child.wait_with_output().expect("recipe report");
    eprint!("{}", String::from_utf8_lossy(&out.stderr));
    let mut output = String::from_utf8(out.stdout).expect("UTF-8 recipe report");
    assert_eq!(output.pop(), Some('\n'), "missing report terminator");
    cli::CliOutcome {
        output,
        exit_code: out.status.code().expect("recipe exit").try_into().unwrap(),
    }
}

#[test]
fn weighed_command_reconciles_a_whole_article_and_its_retained_components() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/recipes/illustrative-2k-pu-a.toml");
    let record = batch_record() + r#"
[pu]
residual_water_g = "0"
residual_water_source = "illustrative dry assumption"
[pu.inactive]
solvent = "no active sites"
catalyst = "no active sites"
[article]
feed_source = "test batch 1"
calibration_source = "test balance 2"
source = "whole coating at checkpoint C"
indicated_g = "5"
[article.retained]
catalyst = "synthetic retained tracer assumption"
triol = "synthetic fully retained input mass"
"#;
    let run = |text: &str| cli::execute(&args(&["weighed", path, "-"]), &mut text.as_bytes());
    let out = run_weighed(path, &record);
    assert_eq!(out.exit_code, 0, "{}", out.output);
    let compiled = RecipeDecl::from_toml(COATING).unwrap().compile().unwrap();
    assert!(out.output.contains(&compiled.spec.id().display()));
    assert!(out.output.contains(r#""programmed_mass_index":{"lo":"#));
    assert!(out.output.contains(r#""achieved_index":{"lo":"#));
    assert!(out.output.contains(r#""corrected_total":{"lo":"297/50","hi":"303/50","unit":"g"}"#));
    assert!(out.output.contains(r#""article":{"basis":"whole-finished-article","admitted":false"#));
    assert!(out.output.contains(r#""unassigned_net_loss":{"lo":"99/100","hi":"101/100","unit":"g"}"#));
    assert!(out.output.contains(r#""remainder_fraction_projection":{"lo":"3/5","hi":"3/5","unit":"1"}"#));
    assert_eq!(out.output.matches(r#""fraction_projection":{"lo":"1/5","hi":"1/5""#).count(), 2);
    assert_eq!(out.output, run(&record).output);
    let impossible = record.replace("indicated_g = \"5\"", "indicated_g = \"7\"");
    let refused = run_weighed(path, &impossible);
    assert_eq!(refused.exit_code, 2);
    assert_eq!(refused.output, run(&impossible).output);
    for bad in [
        record.replace("whole coating at checkpoint C", ""),
        record.replace("feed_source = \"test batch 1\"", "feed_source = \"another batch\""),
        record.replace("indicated_g = \"5\"", "indicated_g = \"7\""),
        record.replace("indicated_g = \"5\"", "indicated_g = \"1\""),
        record.replace("[article.retained]", "[article.unknown]"),
    ] {
        let failure = run(&bad);
        assert_eq!(failure.exit_code, 2, "{}", failure.output);
        assert!(failure.output.contains("FCHEM-DATA-COMPOSITION-ENCLOSURE"));
        assert!(!failure.output.contains("\"unassigned_net_loss\""));
    }
}

fn check_recharge_balance(doc: &str, run: impl Fn(&str) -> cli::CliOutcome) {
    use fchem_formulation::recipe::weighed::{WeighedBatchInput, WeighedLatentInput};

    let recipe = RecipeDecl::from_toml(FOAM).unwrap();
    let inventory = |text: &str| WeighedLatentInput::from_toml(&recipe, text);
    let plain = inventory(doc).unwrap();
    let with_pu = format!(
        r#"{doc}
[pu]
residual_water_g = "0"
residual_water_source = "synthetic participating moisture"
[pu.inactive]
surfactant = "synthetic inactive"
catalysts = "synthetic inactive"
mpcm = "synthetic intact capsules"
"#
    );
    assert_eq!(run(&with_pu).exit_code, 0);
    assert_eq!(
        inventory(&with_pu).unwrap().compiled.id(),
        plain.compiled.id()
    );
    for (label, bad) in [
        (
            "pu.inactive",
            with_pu.replace(r#""synthetic inactive""#, "false"),
        ),
        (
            "article.retained",
            with_pu.replace(r#""assumed complete retention in control""#, "false"),
        ),
    ] {
        assert!(inventory(&bad).unwrap_err().reason.contains(label));
    }

    // 66 g fits the 80 g command. At the low weighing corner there are only
    // 68 g outside the water slot, of which 3.15 g can already be NCO groups.
    let wet = with_pu.replace(r#"residual_water_g = "0""#, r#"residual_water_g = "66""#);
    let batch = WeighedBatchInput::from_toml(&recipe, &wet).unwrap();
    let expected = batch
        .feed
        .achieved_pu_index(batch.pu.as_ref().unwrap().bound())
        .unwrap_err();
    assert!(expected.reason.contains("exceed"));
    let report = run(&wet);
    assert_ne!(report.exit_code, 0);
    assert!(report.output.contains(expected.code.as_str()));
    assert_eq!(inventory(&wet).unwrap_err(), expected);
}

#[test]
fn weighed_pcm_record_reports_scan_specific_capacity_on_the_finished_article() {
    use fchem_formulation::IngredientRef;

    let spec = RecipeDecl::from_toml(FOAM).unwrap().compile().unwrap().spec;
    let IngredientRef::PcmSubassembly { core, shell, .. } = spec.slots()["mpcm"].ingredient() else {
        panic!("expected the control's core/shell population");
    };
    let doc = format!(r#"schema = "fchem.weighing.v1"
origin = "illustrative"
formulation_id = "{}"
programmed_total_g = "80"
source = "synthetic batch"
calibration_source = "shared test scale"
scale = ["1", "2"]
offset_g = ["0", "1"]
[indicated_g]
polyol_a = "10"
polyol_b = "10"
water = "10"
deoa = "10"
surfactant = "10"
catalysts = "10"
mpcm = ["8", "10"]
pmdi = "10"
[article]
feed_source = "synthetic batch"
calibration_source = "shared test scale"
source = "entire finished specimen"
indicated_g = ["50", "60"]
[article.retained]
mpcm = "assumed complete retention in control"
[article.latent]
capsule_slot = "mpcm"
branch = "melting"
core_retention_source = "synthetic intact core and unchanged loading"
enthalpy_transfer_source = "synthetic complete second heating; same additive heat at all loadings"
[article.latent.dsc]
core_ingredient_id = "{}"
document_blake3 = "blake3:{}"
revision = "synthetic-r1"
tier = "T-OPEN"
basis = "J/g-core"
source = "synthetic measurement-format control"
enthalpy = ["180", "200"]
branch = "melting"
scan_rate_k_per_min = "5"
cycle_index = "2"
thermal_history = "second heating after full crystallization"
"#, spec.id().display(), core.id().display(), fs_blake3::hash_bytes(b"synthetic scan").to_hex());
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/recipes/illustrative-visco-pcm-b.toml");
    let run = |text: &str| cli::execute(&args(&["weighed", path, "-"]), &mut text.as_bytes());
    let out = run(&doc);
    assert_eq!(out.exit_code, 0, "{}", out.output);
    assert!(out.output.contains(r#""total":{"lo":"1152","hi":"3780","unit":"J/article"}"#));
    assert!(out.output.contains(r#""per_finished_mass":{"lo":"96/5","hi":"660/17","unit":"J/g-finished-article"}"#));
    assert!(out.output.contains("second heating after full crystallization"));
    assert!(out.output.contains(r#""core_mass_fraction_in_capsule":{"lo":"4/5","hi":"9/10""#));
    check_recharge_balance(&doc, run);
    let trace_doc = doc.replace("enthalpy = [\"180\", \"200\"]", "") + r#"
[article.latent.dsc.trace]
sign_convention = "endotherm-positive"
sample_mass_mg = "1"
correction_gain = "1"
window_correction_mj = "0"
reduction_source = "synthetic instrument calibration, core mass and piecewise-linear baseline"
samples = [["0","1","1"], ["10","16","2"], ["20","7","3"]]
[article.latent.dsc.trace.tail]
method = "first-order-return"
source = "synthetic equilibrated onset and complete event input by 20 s"
tau_s = ["5","10"]
"#;
    let from_trace = run(&trace_doc);
    assert_eq!(from_trace.exit_code, 0, "{}", from_trace.output);
    assert!(from_trace.output.contains(r#""window":{"lo":"160","hi":"160","unit":"J/g-core"}"#));
    assert!(from_trace.output.contains(r#""omitted":{"lo":"20","hi":"40","unit":"J/g-core"}"#));
    assert!(from_trace.output.contains(r#""origin":"derived""#));
    assert!(from_trace.output.contains(r#""total":{"lo":"1152","hi":"3780","unit":"J/article"}"#));
    let terminal_uncertainty = trace_doc.replace("tau_s = [\"5\",\"10\"]",
        "tau_s = \"10\"\nterminal_correction_mw = [\"-1\",\"1\"]");
    let terminal = run(&terminal_uncertainty);
    assert_eq!(terminal.exit_code, 0, "{}", terminal.output);
    assert!(terminal.output.contains(r#""omitted":{"lo":"30","hi":"50","unit":"J/g-core"}"#));
    let first = trace_doc.replace("tau_s = [\"5\",\"10\"]", "tau_s = \"5\"")
        .replace("correction_gain = \"1\"", "correction_gain = [\"1\",\"2\"]")
        .replace("sample_mass_mg = \"1\"", "sample_mass_mg = [\"1\",\"3\"]");
    let (_, scan_fields) = first.split_once("[article.latent.dsc]").unwrap();
    let second = scan_fields.replace("article.latent.dsc.", "article.latent.repeat.dsc.")
        .replace("cycle_index = \"2\"", "cycle_index = \"3\"")
        .replace("second heating after full crystallization", "third heating after the specified rest")
        .replace("[\"10\",\"16\",\"2\"]", "[\"10\",\"9\",\"2\"]")
        .replace("[\"20\",\"7\",\"3\"]", "[\"20\",\"5\",\"3\"]");
    let pair = first + r#"
[article.latent.repeat]
duration_s = "1800"
temperature_k = ["289","291"]
matching_source = "one sealed core aliquot on the same weighing and power calibration"
conditioning_source = "full first melt then 30 min at specimen temperature before reheating"
[article.latent.repeat.dsc]"# + &second;
    let paired = run(&pair);
    assert_eq!(paired.exit_code, 0, "{}", paired.output);
    assert!(paired.output.contains(r#""repeat_over_reference":{"lo":"1/2","hi":"1/2","unit":"1"}"#));
    let wrong_cycle = pair.replace("cycle_index = \"3\"", "cycle_index = \"1\"");
    assert_ne!(run(&wrong_cycle).exit_code, 0);
    let no_tail = trace_doc.split("[article.latent.dsc.trace.tail]").next().unwrap();
    assert!(run(no_tail).output.contains("FCHEM-PROT-TAIL-UNBOUNDED"));
    let doubled = trace_doc.replace("[article.latent.dsc.trace]", "enthalpy = \"190\"\n[article.latent.dsc.trace]");
    assert_ne!(run(&doubled).exit_code, 0);
    let cooling = doc.replace("branch = \"melting\"", "branch = \"crystallization\"");
    assert_eq!(run(&cooling).exit_code, 0);

    for invalid in [
        doc.replacen("branch = \"melting\"", "branch = \"crystallization\"", 1),
        doc.replace(&core.id().display(), &shell.id().display()),
        doc.replace("mpcm = \"assumed complete retention in control\"", ""),
        doc.replace("basis = \"J/g-core\"", "basis = \"J/g-capsule\""),
        doc.replace("core_retention_source =", "unknown_source ="),
        doc.replace("synthetic complete second heating; same additive heat at all loadings", ""),
    ] {
        let out = run(&invalid);
        assert_eq!(out.exit_code, 2, "{}", out.output);
        assert!(!out.output.contains("\"latent_capacity\":"));
    }

    // fc-bd-001-5i6xu: percentage scale/gain, g-in-mg mass, °C rest temp, and >3000 J/g-core slips refuse.
    for (case, bad, needle) in [
        (
            "percent-balance-scale",
            doc.replace(r#"scale = ["1", "2"]"#, r#"scale = "100""#),
            "scale",
        ),
        (
            "low-balance-scale",
            doc.replace(r#"scale = ["1", "2"]"#, r#"scale = "0.49""#),
            "scale",
        ),
        (
            "percent-dsc-gain",
            trace_doc.replace(
                r#"correction_gain = "1""#,
                r#"correction_gain = ["99", "101"]"#,
            ),
            "correction_gain",
        ),
        (
            "low-dsc-gain",
            trace_doc.replace(r#"correction_gain = "1""#, r#"correction_gain = "0.49""#),
            "correction_gain",
        ),
        (
            "grams-in-mg-sample-mass",
            trace_doc.replace(
                r#"sample_mass_mg = "1""#,
                r#"sample_mass_mg = ["0.001", "0.00101"]"#,
            ),
            "sample_mass_mg",
        ),
        (
            "celsius-repeat-temperature",
            pair.replace(r#"temperature_k = ["289","291"]"#, r#"temperature_k = ["16","18"]"#),
            "temperature_k",
        ),
        (
            "j-per-kg-direct-enthalpy",
            doc.replace(r#"enthalpy = ["180", "200"]"#, r#"enthalpy = "200000""#),
            "3000 J/g-core",
        ),
        (
            "20mg-in-grams-trace-mass",
            trace_doc.replace(r#"sample_mass_mg = "1""#, r#"sample_mass_mg = "0.02""#),
            "3000 J/g-core",
        ),
        (
            "uw-as-mw-trace-power",
            trace_doc.replace(
                r#"samples = [["0","1","1"], ["10","16","2"], ["20","7","3"]]"#,
                r#"samples = [["0","1000","1000"], ["10","16000","2000"], ["20","7000","3000"]]"#,
            ),
            "3000 J/g-core",
        ),
    ] {
        let out = run(&bad);
        assert_eq!(out.exit_code, 2, "{case}: {}", out.output);
        assert!(out.output.contains("\"ok\":false"), "{case}: {}", out.output);
        assert!(out.output.contains(needle), "{case}: {}", out.output);
        assert!(!out.output.contains("\"latent_capacity\":"), "{case}: {}", out.output);
    }

    // Valid inclusive boundaries remain accepted.
    let boundary_direct = doc
        .replace(r#"scale = ["1", "2"]"#, r#"scale = ["0.5", "2"]"#)
        .replace(r#"enthalpy = ["180", "200"]"#, r#"enthalpy = "3000""#);
    assert_eq!(run(&boundary_direct).exit_code, 0);
    let boundary_pair = pair
        .replace(r#"correction_gain = ["1","2"]"#, r#"correction_gain = ["0.5","2"]"#)
        .replace(r#"temperature_k = ["289","291"]"#, r#"temperature_k = ["100","291"]"#);
    assert_eq!(run(&boundary_pair).exit_code, 0);
}
