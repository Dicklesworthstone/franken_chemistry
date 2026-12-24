//! Authored before/after plateau queries preserve the chemical history.
use fchem_durability::cli::migrant_ledger as command;

const INPUT: &str = include_str!("../examples/inputs/network-plateau.ledger");
const BASELINE: &str = include_str!("../examples/inputs/network-scission.ledger");

fn stage<'a>(output: &'a str, name: &str) -> Vec<&'a str> {
    let marker = format!("\"stage\":\"{name}\"");
    output
        .lines()
        .filter(|line| line.contains(&marker))
        .collect()
}

fn interval(record: &str, field: &str) -> (f64, f64) {
    let tail = record
        .split_once(&format!("\"{field}\":{{\"lo\":"))
        .unwrap()
        .1;
    let (lo, hi) = tail.split_once(",\"hi\":").unwrap();
    (
        lo.parse().unwrap(),
        hi.split_once('}').unwrap().0.parse().unwrap(),
    )
}

fn assert_contains(record: &str, field: &str, value: f64) {
    let (lo, hi) = interval(record, field);
    assert!(
        lo <= value && value <= hi,
        "{field} [{lo}, {hi}] misses {value}"
    );
}

fn refused(input: &str, reason: &str) -> command::CliOutcome {
    let result = command::execute_document(input);
    assert_eq!(result.exit_code, 2, "{}", result.output);
    assert!(result.output.contains(reason), "{}", result.output);
    assert!(stage(&result.output, "complete").is_empty());
    result
}

#[test]
fn authored_checkpoint_queries_show_loss_of_permanent_shear_and_preserve_chemical_state() {
    let result = command::execute_document(INPUT);
    assert_eq!(result.exit_code, 0, "{}", result.output);
    let reports = stage(&result.output, "plateau");
    assert_eq!(reports.len(), 3);
    let rt_per_volume = 8.314_462_618_153_24 * 300.0 * 1000.0;
    for (report, step, action, strands, phantom) in [
        (reports[0], 0, 1, 3.0, 1.0),
        (reports[1], 1, 3, 8.0 / 9.0, 8.0 / 27.0),
        (reports[2], 2, 5, 0.0, 0.0),
    ] {
        assert_contains(report, "affine", strands * rt_per_volume);
        assert_contains(report, "phantom", phantom * rt_per_volume);
        assert!(report.contains(&format!("\"action_index\":{action},\"after_steps\":{step}")));
        assert!(report.contains("\"applied\":false"));
        assert!(
            report.contains("\"colour\":\"Estimated\",\"authority\":\"unadmitted\",\"grants\":[]")
        );
        assert!(report.contains("\"temperature_k\":{\"bounds\":{\"lo\":\"250\",\"hi\":\"260\"},\"unit\":\"K\",\"kind\":\"Measurement\""));
    }
    for value in [
        "dry-film-quarter-cleaved",
        "synthetic dry-volume control at quarter-cleaved",
        "synthetic plateau applicability for quarter-cleaved",
        "DMA tan-delta peak",
        "independently declared synthetic dry mass",
        "same damaged participating phase",
        "\"initial_conversion_a\":{\"value\":\"1\"",
        "\"lost_fraction\":\"1/4\"",
        "\"transition_id\":\"first-quarter-cleaved\"",
        "\"selected_law\":",
        "\"initial_precursor_mass_g\":\"900\"",
    ] {
        assert!(
            reports[1].contains(value),
            "missing {value}: {}",
            reports[1]
        );
    }
    assert!(reports[0].contains("\"retained_dry_mass\":null"));
    assert!(reports[0].contains("\"mass_kg_m3\":null"));
    assert!(reports[2].contains("\"strand_molar_mass\":{\"status\":\"no-network\"}"));
    let complete = stage(&result.output, "complete")[0];
    assert!(complete.contains("\"steps\":2,\"actions\":5"));
    let baseline = command::execute_document(BASELINE);
    assert_eq!(baseline.exit_code, 0, "{}", baseline.output);
    assert_eq!(
        complete.split_once("\"state\":").unwrap().1,
        stage(&baseline.output, "complete")[0]
            .split_once("\"state\":")
            .unwrap()
            .1
    );
}

#[test]
fn reusing_a_damaged_state_card_after_another_transition_refuses_at_the_query() {
    let invalid = INPUT.replace(
        "plateau | at-reverse-gel | reverse-gel",
        "plateau | stale-card | quarter-cleaved",
    );
    let result = refused(&invalid, "belongs after 1 physical steps");
    assert_eq!(stage(&result.output, "transition").len(), 2);
    assert_eq!(stage(&result.output, "plateau").len(), 2);
    let refusal = result.output.lines().last().unwrap();
    assert!(refusal.contains("\"step\":null,\"action_index\":5"));
}

#[test]
fn incomplete_duplicate_or_mismatched_material_cards_refuse_before_any_action() {
    let missing = INPUT
        .lines()
        .filter(|line| !line.starts_with("plateau-tg | quarter-cleaved"))
        .collect::<Vec<_>>()
        .join("\n");
    let missing = refused(&missing, "requires plateau-tg");
    assert!(stage(&missing.output, "input").is_empty());
    refused(
        &INPUT.replace(
            "plateau-state | original | film",
            "plateau-state | original | other-network",
        ),
        "matching declared network",
    );
    let duplicate = INPUT.replacen("plateau | before-cleavage", "plateau-volume | original | 1/1000 | 1/1000 | illustrative | duplicate\nplateau | before-cleavage", 1);
    refused(&duplicate, "duplicate plateau dry volume");
    refused(
        &INPUT.replace(
            "plateau | before-cleavage | original",
            "plateau | before-cleavage | unknown",
        ),
        "unknown plateau card",
    );
}

#[test]
fn out_of_domain_margin_and_unmapped_mass_cannot_be_silently_accepted() {
    refused(
        &INPUT.replace(
            "plateau-domain | quarter-cleaved | 290 | 320 | 1 | 10",
            "plateau-domain | quarter-cleaved | 290 | 299 | 1 | 10",
        ),
        "FCHEM-RUNG-PLATEAU-PREMISE",
    );
    refused(
        &INPUT.replace(
            "plateau-domain | quarter-cleaved | 290 | 320 | 1 | 10",
            "plateau-domain | quarter-cleaved | 290 | 320 | 2 | 10",
        ),
        "FCHEM-RUNG-PLATEAU-PREMISE",
    );
    refused(
        &INPUT.replace(
            "plateau-tg | quarter-cleaved | 250 | 260",
            "plateau-tg | quarter-cleaved | 270 | 280",
        ),
        "FCHEM-RUNG-PLATEAU-PREMISE",
    );
    refused(
        &INPUT.replace(
            "plateau-dry-mass | quarter-cleaved | 600 | 600",
            "plateau-dry-mass | quarter-cleaved | 901 | 901",
        ),
        "retained dry mass exceeds",
    );
    // The 900 g of the network, typed with a volume in cm³ and with the mass of a cut piece.
    refused(
        &INPUT.replace(
            "plateau-volume | quarter-cleaved | 1/1000 | 1/1000",
            "plateau-volume | quarter-cleaved | 1000 | 1000",
        ),
        "a dry volume of 1000 m³ does not fit the batch: its 900 g of reactants would weigh 0.0009 kg per m³",
    );
    refused(
        &INPUT.replace(
            "plateau-dry-mass | quarter-cleaved | 600 | 600",
            "plateau-dry-mass | quarter-cleaved | 6 | 6",
        ),
        "a dry mass of 6 g does not fit the batch",
    );
    refused(
        &INPUT.replace(
            "same damaged participating phase; not computed from group masses or precursor sol",
            "",
        ),
        "every field must contain",
    );
}

#[test]
fn file_and_stdin_document_reader_share_the_authored_query_path() {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("examples/inputs/network-plateau.ledger");
    let result = command::execute(&["--input".into(), file.to_string_lossy().into_owned()]);
    assert_eq!(result.exit_code, 0, "{}", result.output);
    let stdin_document = command::read_document(std::io::Cursor::new(INPUT)).unwrap();
    assert_eq!(command::execute_document(&stdin_document).exit_code, 0);
    assert_eq!(stage(&result.output, "plateau").len(), 3);
}
