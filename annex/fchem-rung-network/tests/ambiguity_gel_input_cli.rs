//! Authored finite families through the native ambiguity command parser/solver.
//!
//! The companion process check exercises an already built command with stdin,
//! bounded reads and strict JSON decoding. No test nests a Cargo invocation.

#[allow(dead_code)]
#[path = "../examples/ambiguity_gel.rs"]
mod command;

use std::io::Cursor;

const DOCUMENT: &str = include_str!("../examples/inputs/ambiguity-gel.input");
const FILE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/examples/inputs/ambiguity-gel.input"
);

fn words(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn success(document: &str) -> String {
    let result = command::execute_document(document);
    assert_eq!(result.exit_code, 0, "{}", result.output);
    assert_eq!(result.output.lines().count(), 1, "{}", result.output);
    assert!(result.output.contains("\"input_mode\":\"authored\""));
    assert!(result.output.contains("\"synthetic\":null"));
    assert!(result.output.contains("\"colour\":\"Estimated\""));
    assert!(result.output.contains("\"admitted\":false"));
    assert!(result.output.contains("\"grants\":[]"));
    assert!(!result.output.contains("\"refusal\":"));
    result.output
}

fn refused(document: &str, reason: &str) -> String {
    let result = command::execute_document(document);
    assert_eq!(result.exit_code, 2, "{}", result.output);
    assert_eq!(result.output.lines().count(), 1, "{}", result.output);
    assert!(result.output.contains("\"refusal\":{"));
    assert!(result.output.contains("\"code\":\"FCHEM-"));
    assert!(result.output.contains(reason), "{}", result.output);
    assert!(!result.output.contains("\"threshold\":"));
    result.output
}

fn identity<'a>(record: &'a str, prefix: &str) -> &'a str {
    let remainder = record.split_once(prefix).expect("identity field present").1;
    remainder
        .split_once('"')
        .expect("complete ASCII identity")
        .0
}

#[test]
fn authored_families_drive_exact_bounds_and_preserve_every_source() {
    let record = success(DOCUMENT);
    for expected in [
        "\"schema\":\"fchem.network.ambiguity.v1\"",
        "\"run\":\"authored-polyol-functionality-ambiguity\"",
        "\"f_w_a\":[\"3\",\"10/3\"]",
        "\"f_w_b\":[\"2\",\"2\"]",
        "\"squared\":[\"3/7\",\"1/2\"]",
        "\"conversion_a\":\"7/10\",\"positive_gel\":\"SomeMembers\"",
        "\"input\":{\"schema\":\"fchem.ambiguity-gel.input.v1\"",
        "authored A-family control",
        "declared network precursor architecture",
        "explicit synthetic joint support",
        "only the three listed molar-mass/functionality pairs",
        "synthetic diol state",
        "synthetic triol state",
        "synthetic tetrol state",
        "exact synthetic number-average molar mass",
        "exact synthetic weight-average molar mass",
        "exact synthetic number-average functionality",
        "authored B-family control",
        "synthetic B state",
        "exact balanced A and B group counts",
        "explicit synthetic family independence",
        "every admissible A distribution may occur with every admissible B distribution",
        "declared A-group conversion with no inferred cure time",
    ] {
        assert!(record.contains(expected), "missing {expected}: {record}");
    }
}

#[test]
fn an_additional_measurement_or_exclusion_changes_the_bound_and_verdict() {
    let measured = format!(
        "{DOCUMENT}\nmoment | a | group-assay | group-functionality | 3 | 13/4 | measurement | authored independent group-functionality assay\n"
    );
    let record = success(&measured);
    assert!(record.contains("\"f_w_a\":[\"3\",\"13/4\"]"));
    assert!(record.contains("\"squared\":[\"4/9\",\"1/2\"]"));
    assert!(record.contains("\"positive_gel\":\"SomeMembers\""));
    assert!(record.contains("\"kind\":\"measurement\""));

    let excluded = format!("{DOCUMENT}\nexclude | a | tetrol | sourced tetrol absence\n");
    let record = success(&excluded);
    assert!(record.contains("\"f_w_a\":[\"3\",\"3\"]"));
    assert!(record.contains("\"squared\":[\"1/2\",\"1/2\"]"));
    assert!(record.contains("\"positive_gel\":\"NoMember\""));
    assert!(record.contains("\"population_id\":\"tetrol\",\"source\":\"sourced tetrol absence\""));
    assert!(
        record.contains("synthetic tetrol state"),
        "the original support is retained"
    );
}

#[test]
fn contradictory_moments_refuse_without_widening_or_partial_output() {
    let document = format!(
        "{DOCUMENT}\nmoment | a | contradictory-assay | number-functionality | 4 | 4 | measurement | incompatible independent assay\n"
    );
    let record = refused(&document, "no number-fraction distribution");
    assert!(record.contains("\"code\":\"FCHEM-IO-MWD-INVALID\""));
    assert!(record.contains("\"input_document\":"));
    assert!(record.contains("incompatible independent assay"));
}

#[test]
fn zero_group_denominators_refuse_but_jointly_declared_exclusions_can_resolve_them() {
    let document = DOCUMENT
        .replace(
            "population | a | diol | 2000 | 2",
            "population | a | diol | 2000 | 0",
        )
        .lines()
        .filter(|line| !line.starts_with("moment | a | number-functionality |"))
        .collect::<Vec<_>>()
        .join("\n");
    refused(&document, "zero-denominator member");
    // All supplied constraints and exclusions belong to one closed set. The
    // source order must not attempt an undefined intermediate f_w calculation.
    let resolved = format!(
        "{document}\nmoment | a | supported-groups | group-functionality | 3 | 4 | measurement | independent group assay\nexclude | a | diol | independently established absence of the inert state\n"
    );
    let record = success(&resolved);
    assert!(record.contains("\"f_w_a\":[\"3\",\"4\"]"));
    assert!(record.contains("independently established absence of the inert state"));
    let reversed = resolved.lines().rev().collect::<Vec<_>>().join("\n");
    assert!(success(&reversed).contains("\"f_w_a\":[\"3\",\"4\"]"));
}

#[test]
fn source_quotes_backslashes_tabs_and_unicode_are_preserved_in_one_record() {
    let document = DOCUMENT.replace("authored A-family control", "lot \"A\"\\conditioned\tΔ");
    let record = success(&document);
    assert!(record.contains("lot \\\"A\\\"\\\\conditioned\\tΔ"));
    assert!(!record.contains('\t'));
    assert!(!record.contains('\n'));
}

#[test]
fn document_identity_tracks_authored_provenance_outside_core_model_identity() {
    let baseline = success(DOCUMENT);
    let document_id = identity(&baseline, "\"document_id\":\"");
    assert!(document_id.starts_with("fchem:ambiguity-gel-document:"));
    for changed in [
        DOCUMENT.replace(
            "synthetic diol state",
            "independently documented diol state",
        ),
        DOCUMENT.replace(
            "| illustrative | exact synthetic number-average molar mass",
            "| measurement | exact synthetic number-average molar mass",
        ),
        format!("# separately annotated authored input\n{DOCUMENT}"),
    ] {
        let record = success(&changed);
        assert_ne!(identity(&record, "\"document_id\":\""), document_id);
        for family in ["\"family_a\":{\"id\":\"", "\"family_b\":{\"id\":\""] {
            assert_eq!(identity(&record, family), identity(&baseline, family));
        }
        assert!(record.contains("\"squared\":[\"3/7\",\"1/2\"]"));
    }
}

#[test]
fn missing_or_duplicate_required_declarations_and_unknown_rows_refuse() {
    for prefix in [
        "schema |",
        "run |",
        "family | a |",
        "architecture | a |",
        "support | a |",
        "group-ratio |",
        "family-product |",
        "conversion |",
    ] {
        let row = DOCUMENT
            .lines()
            .find(|line| line.starts_with(prefix))
            .unwrap();
        refused(&format!("{DOCUMENT}\n{row}\n"), "duplicate");
        if prefix != "conversion |" {
            let missing = DOCUMENT
                .lines()
                .filter(|line| *line != row)
                .collect::<Vec<_>>()
                .join("\n");
            let expected = match prefix {
                "family | a |" | "architecture | a |" | "support | a |" => "family a needs",
                "schema |" => "missing schema declaration",
                _ => "missing",
            };
            refused(&missing, expected);
        }
    }
    refused(
        &format!("{DOCUMENT}\nfitted-distribution | lognormal\n"),
        "unknown authored ambiguity row",
    );
    refused(
        &DOCUMENT.replace(
            "family-product | independent-cartesian",
            "family-product | inferred",
        ),
        "independent-cartesian",
    );
    refused(
        &format!("{DOCUMENT}\nexclude | a | not-a-population | unknown state\n"),
        "unknown population",
    );
    refused(
        &format!("{DOCUMENT}\nfamily | c | third family | unsupported family\n"),
        "family must be a or b",
    );
}

#[test]
fn duplicate_population_coordinates_ids_and_constraint_ids_refuse() {
    refused(
        &format!("{DOCUMENT}\npopulation | a | another-triol | 2000 | 3 | duplicate coordinate\n"),
        "duplicate joint",
    );
    refused(
        &format!("{DOCUMENT}\npopulation | a | triol | 2500 | 3 | duplicate identifier\n"),
        "duplicate population identifier",
    );
    refused(
        &format!(
            "{DOCUMENT}\nmoment | a | number-mass | mn | 2000 | 2000 | measurement | repeated identifier\n"
        ),
        "duplicate moment identifier",
    );
    refused(
        &format!("{DOCUMENT}\nexclude | a | tetrol | first\nexclude | a | tetrol | second\n"),
        "duplicate exclusion identifier",
    );
}

#[test]
fn numeric_and_schema_errors_never_select_defaults() {
    for token in ["NaN", "inf", "1e3", "1/0"] {
        let document = DOCUMENT.replace("group-ratio | 1 |", &format!("group-ratio | {token} |"));
        refused(&document, "FCHEM-");
    }
    refused(
        &DOCUMENT.replace("group-ratio | 1 |", "group-ratio | 0 |"),
        "must be positive",
    );
    refused(
        &DOCUMENT.replace("group-ratio | 1 |", "group-ratio | 2 |"),
        "stoichiometric interval",
    );
    refused(
        &DOCUMENT.replace("conversion | 7/10 |", "conversion | 11/10 |"),
        "must lie in [0,1]",
    );
    refused(
        &DOCUMENT.replace(
            "group-ratio | 1 | illustrative",
            "group-ratio | 1 | command",
        ),
        "quantity kind",
    );
    refused(
        &DOCUMENT.replace(
            "fchem.ambiguity-gel.input.v1",
            "fchem.ambiguity-gel.input.v2",
        ),
        "unsupported authored ambiguity schema",
    );
    // A support interval is not an exact conversion or fixed group ratio.
    refused(
        &DOCUMENT.replace("conversion | 7/10 |", "conversion | 1/2 | 3/4 |"),
        "requires 4 nonempty fields",
    );
    for row in [
        "population",
        "moment | a",
        "architecture",
        "support | a",
        "group-ratio",
    ] {
        refused(&format!("{DOCUMENT}\n{row}\n"), "FCHEM-");
    }
}

#[test]
fn bounded_intake_refuses_excess_work_and_text_before_solving() {
    let mut too_many = DOCUMENT.to_owned();
    for index in 0..6 {
        too_many.push_str(&format!(
            "population | a | extra-{index} | {} | 3 | additional authored state\n",
            3000 + index
        ));
    }
    refused(&too_many, "at most eight authored populations");
    let too_many_lines = format!("{}\n{DOCUMENT}", "# comment\n".repeat(513));
    refused(&too_many_lines, "512 lines");
    refused(
        &format!("{DOCUMENT}\n#{}", "x".repeat(2049)),
        "2048 bytes per line",
    );
    refused(
        &DOCUMENT.replace("authored A-family control", &"x".repeat(513)),
        "1..=512 bytes",
    );
    refused(&"x".repeat(65_537), "64 KiB");

    // Eight moments plus five distinct exclusions exceeds the combined record
    // cap even though each individual table is inside its own bound.
    let mut combined = DOCUMENT.to_owned();
    for index in 0..5 {
        combined.push_str(&format!(
            "population | a | extra-{index} | {} | 3 | extra finite state\n",
            3000 + index
        ));
        combined.push_str(&format!("moment | a | extra-moment-{index} | mn | 2000 | 5000 | measurement | independent loose mass bound\n"));
        combined.push_str(&format!(
            "exclude | a | extra-{index} | independently excluded state\n"
        ));
    }
    refused(&combined, "twelve combined moment and exclusion records");
}

#[test]
fn file_and_reader_paths_share_the_authored_solver_and_bounded_utf8_reads() {
    let document = command::execute_document(DOCUMENT);
    let file = command::execute(&words(&["--input", FILE]));
    assert_eq!(file.exit_code, 0, "{}", file.output);
    assert_eq!(file.output, document.output);
    let reader = command::execute_reader(Cursor::new(DOCUMENT.as_bytes()));
    assert_eq!(reader.output, document.output);

    for (bytes, reason) in [(vec![b'x'; 65_537], "64 KiB"), (vec![0xff], "UTF-8")] {
        let result = command::execute_reader(Cursor::new(bytes));
        assert_eq!(result.exit_code, 2, "{}", result.output);
        assert_eq!(result.output.lines().count(), 1);
        assert!(result.output.contains(reason));
    }
    for args in [
        words(&["--input"]),
        words(&["--input", FILE, "--exclude-tetrol"]),
        words(&["--ratio", "1", "--input", FILE]),
    ] {
        let result = command::execute(&args);
        assert_eq!(result.exit_code, 2, "{}", result.output);
        assert!(result.output.contains("--input PATH|-"));
    }
}

#[test]
fn optional_query_and_help_preserve_the_existing_synthetic_entrypoint() {
    let no_query = DOCUMENT
        .lines()
        .filter(|line| !line.starts_with("conversion |"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(success(&no_query).contains("\"query\":null"));
    let synthetic = command::execute(&words(&["--conversion", "7/10"]));
    assert_eq!(synthetic.exit_code, 0, "{}", synthetic.output);
    assert!(synthetic.output.contains("\"synthetic\":true"));
    assert!(synthetic.output.contains("\"squared\":[\"3/7\",\"1/2\"]"));
    let help = command::execute(&words(&["--help"]));
    assert_eq!(help.exit_code, 0, "{}", help.output);
    assert!(help.output.contains("--input PATH|-"));
    assert!(help.output.contains("finite joint"));
}
