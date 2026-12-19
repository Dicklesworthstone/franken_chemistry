//! BD-554.09: the illustrative foam recipe, end to end. It reads the recipe file, builds its realized composition,
//! carries the CO2 and core-share ranges through, and logs every basis with its receipts (§31.8, §56.0).
//!
//! Every recipe value is illustrative, so the logged ranges describe no real foam. BD-170 reruns this check in J-A-03.
#[path = "support/batches.rs"]
mod batches;
mod support;

use batches::{FOAM, gas, range, section_31_6, spec};
use fchem_formulation::basis::FINAL_AFTER_CO2;
use fchem_formulation::basis::joint::RealizedComposition;
use std::time::Instant;
use support::{Log, input_of, json_str};

/// Every basis of a batch, as the log's own fields.
fn report(batch: &RealizedComposition) -> Vec<(String, String)> {
    let mut out = vec![(
        "reference".to_owned(),
        json_str(&batch.reference().to_string()),
    )];
    for (basis, map) in batch.bases() {
        let mut shares = Vec::new();
        for (stream, receipt) in map.enclosures() {
            shares.push(format!(
                "{}:{{\"bounds\":{},\"method\":{},\"cells\":{},\"status\":{},\"gap\":{}}}",
                json_str(stream),
                json_str(&receipt.bounds().to_string()),
                json_str(receipt.method().as_str()),
                receipt.method().cells(),
                json_str(&format!("{:?}", receipt.status())),
                json_str(&receipt.residual_gap().to_string()),
            ));
        }
        let total = json_str(&map.denom_lower_bound().minimum_g().to_string());
        let class = json_str(map.class().as_str());
        out.push((
            format!("basis {basis}"),
            format!(
                "{{\"class\":{class},\"least_total_g\":{total},\"shares\":{{{}}}}}",
                shares.join(",")
            ),
        ));
    }
    out
}

#[test]
fn the_illustrative_foam_logs_its_realized_composition() {
    let recipe = spec();
    let nominal = || RealizedComposition::bind(&recipe, section_31_6()).unwrap();
    let datasheet = || RealizedComposition::from_foam(&gas(range("0", "0.25"))).unwrap();
    let mut log = Log::new("e2e_realized_foam.jsonl", "BD-554.09");
    for (assays, build) in [
        (
            "nominal OH and NCO",
            &nominal as &dyn Fn() -> RealizedComposition,
        ),
        ("datasheet OH and NCO ranges", &datasheet),
    ] {
        let started = Instant::now();
        let batch = build();
        assert_eq!(batch.commanded(), recipe.id(), "{assays}");
        assert!(batch.bases().contains_key(FINAL_AFTER_CO2), "{assays}");
        let mut detail = vec![("assays".to_owned(), json_str(assays))];
        detail.extend(report(&batch));
        // A second run from the recipe file gives the same report and the same reference.
        assert_eq!(detail[1..], report(&build()), "{assays}");
        log.record(
            "illustrative-visco-pcm-b",
            vec![("recipe".into(), input_of(FOAM))],
            detail,
            "PASS",
            None,
            started,
        );
    }
    log.emit();
}
