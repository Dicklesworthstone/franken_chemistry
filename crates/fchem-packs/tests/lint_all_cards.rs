//! BD-126.07: Non-journey CI lint over every card at HEAD plus the three gate fixture sets,
//! emitting one §56.0 JSON-lines record per card, never emitting query-time refusal codes
//! `FCHEM-ID-MISSING-AXIS` or `FCHEM-ID-REFERENCE-SCOPE`, and deterministic across two runs.

mod support;

use fchem_packs::lint::durability_axes::lint_durability_text;
use fchem_packs::lint::endpoint_axes::{DEFAULT_KEY_REGISTRY_PATH, KeyAxisRegistry};
use fchem_packs::lint::reference_budget::lint_reference_text;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;
use support::{Line, b3, emit, json_str, workspace};

fn collect_journey_cards(ws: &Path) -> Vec<PathBuf> {
    let mut cards = Vec::new();
    let root = ws.join("data/journeys");
    if let Ok(journeys) = std::fs::read_dir(&root) {
        for j in journeys.flatten() {
            let cdir = j.path().join("cards");
            if let Ok(entries) = std::fs::read_dir(&cdir) {
                for e in entries.flatten() {
                    let p = e.path();
                    if p.extension().and_then(|s| s.to_str()) == Some("toml") {
                        cards.push(p);
                    }
                }
            }
        }
    }
    cards.sort();
    cards
}

fn collect_chemdb_property_files(ws: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let root = ws.join("data/chemdb");
    if let Ok(packs) = std::fs::read_dir(&root) {
        for p in packs.flatten() {
            let props = p.path().join("properties.tsv");
            if props.is_file() {
                files.push(props);
            }
        }
    }
    files.sort();
    files
}

fn strip_volatile_fields(line: &str) -> String {
    // Strip ts, run, elapsed_ms, budget values while preserving deterministic structural fields.
    let mut out = String::new();
    for segment in line.split(',') {
        let trimmed = segment.trim_start_matches('{');
        if trimmed.starts_with("\"ts\":")
            || trimmed.starts_with("\"run\":")
            || trimmed.starts_with("\"elapsed_ms\":")
            || trimmed.starts_with("\"budget\":")
            || trimmed.starts_with("\"rss_mib\":")
            || trimmed.starts_with("\"cores\":")
        {
            continue;
        }
        out.push_str(segment);
        out.push(',');
    }
    out
}

fn run_head_lint_pass(ws: &Path, reg: &KeyAxisRegistry) -> Vec<String> {
    let started = Instant::now();
    let mut lines = Vec::new();

    // 1. Every journey card at HEAD (`data/journeys/*/cards/*.toml`).
    for path in collect_journey_cards(ws) {
        let bytes = std::fs::read(&path).expect("read journey card");
        let text = String::from_utf8_lossy(&bytes);
        let rel = path.strip_prefix(ws).unwrap().to_string_lossy().replace('\\', "/");
        // Check every `property = "..."` row against the §30.5 key registry (M0 cards use non-§30.5 keys).
        let mut first_refusal = None;
        for line in text.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("property")
                && let Some(rhs) = rest.trim_start().strip_prefix('=')
            {
                let key = rhs.trim().trim_matches('"');
                let synthetic = format!("card_id = \"{rel}\"\nproperty = \"{key}\"\n");
                if let Err(r) = reg.lint_text(&synthetic) {
                    first_refusal = Some(r);
                    break;
                }
            }
        }
        let mut l = Line::check("BD-126.07", format!("head-card/{rel}"), started)
            .input("card", b3(&bytes))
            .extra("card_path", json_str(&rel));
        if let Some(ref r) = first_refusal {
            l = l.refused(r);
        }
        lines.push(l.render());
    }

    // 2. Every sealed `data/chemdb/*/properties.tsv` pack card at HEAD.
    for path in collect_chemdb_property_files(ws) {
        let bytes = std::fs::read(&path).expect("read chemdb properties.tsv");
        let text = String::from_utf8_lossy(&bytes);
        let rel = path.strip_prefix(ws).unwrap().to_string_lossy().replace('\\', "/");
        let mut seen_keys = BTreeMap::new();
        for row in text.lines() {
            let cols: Vec<&str> = row.split('\t').collect();
            if cols.first() == Some(&"scalar") && cols.len() >= 4 {
                seen_keys.entry(cols[3].to_owned()).or_insert(());
            }
        }
        let mut first_refusal = None;
        for key in seen_keys.keys() {
            let synthetic = format!("card_id = \"{rel}\"\nproperty = \"{key}\"\n");
            if let Err(r) = reg.lint_text(&synthetic) {
                first_refusal = Some(r);
                break;
            }
        }
        let mut l = Line::check("BD-126.07", format!("head-pack/{rel}"), started)
            .input("pack_properties", b3(&bytes))
            .extra("card_path", json_str(&rel));
        if let Some(ref r) = first_refusal {
            l = l.refused(r);
        }
        lines.push(l.render());
    }

    // 3. The three gate fixture sets (G-ID-03, G-DATA-13, G-ID-04 lint arm).
    let g_id_03_card = "card_id = \"ci-g-id-03\"\nproperty = \"compression_set_iso7214\"\nskin_oil_exposure = \"none\"\nsebum_condition_known = [0, 0]\nrecovery_time = 1800\ncounterface_class = \"steel\"\nradiant_dose_known = \"dark\"\noxygen_availability = \"air\"\ncleaner_exposure_known = \"no-cleaner\"\n";
    lint_durability_text(g_id_03_card).expect("G-ID-03 honest fixture");
    lines.push(
        Line::check("BD-126.07", "gate-fixture/g-id-03/honest", started)
            .input("card", b3(g_id_03_card.as_bytes()))
            .render(),
    );

    let g_data_13_card = "card_id = \"ci-g-data-13\"\nproperty = \"tg_dsc_midpoint\"\nheating_rate = 10.0\ncooling_rate = 10.0\nthermal_history = \"second_heat\"\nspecimen_mass = 0.008\n";
    reg.lint_text(g_data_13_card).expect("G-DATA-13 honest fixture");
    lines.push(
        Line::check("BD-126.07", "gate-fixture/g-data-13/honest", started)
            .input("card", b3(g_data_13_card.as_bytes()))
            .render(),
    );

    let g_id_04_card = "card_id = \"ci-g-id-04\"\nmethod = \"dsc\"\nreference_scope = \"same_lab\"\noffered_for = \"ER-V\"\nrepeatability = 0.99\ncalibration = 1.00\nspecimen_heterogeneity = 0.45\nsystematic = 0.20\n";
    let rec = lint_reference_text(g_id_04_card).expect("G-ID-04 honest fixture");
    assert!(rec.admitted_for_er_v());
    lines.push(
        Line::check("BD-126.07", "gate-fixture/g-id-04-lint/honest", started)
            .input("card", b3(g_id_04_card.as_bytes()))
            .render(),
    );

    lines
}

#[test]
fn bd_126_07_ci_lint_over_every_card_at_head_is_reproducible_and_emits_no_query_codes() {
    let ws = workspace();
    let reg = KeyAxisRegistry::load(&ws.join(DEFAULT_KEY_REGISTRY_PATH))
        .expect("registries/property_keys.toml loads");

    let run1 = run_head_lint_pass(&ws, &reg);
    let run2 = run_head_lint_pass(&ws, &reg);
    assert!(
        run1.len() >= 12,
        "expected >=12 cards (5 journey cards + 4 chemdb packs + 3 gate fixtures), got {}",
        run1.len()
    );
    assert_eq!(run1.len(), run2.len());
    for (idx, (a, b)) in run1.iter().zip(run2.iter()).enumerate() {
        assert!(a.contains("\"bead\":\"BD-126.07\""), "line {idx} missing bead BD-126.07: {a}");
        assert!(a.contains("\"journey\":null"), "line {idx} must have journey=null: {a}");
        assert!(a.contains("\"crate\":\"fchem-packs\""), "line {idx} missing crate: {a}");
        assert!(
            !a.contains("FCHEM-ID-MISSING-AXIS") && !a.contains("FCHEM-ID-REFERENCE-SCOPE"),
            "line {idx} illegally emitted query-time code: {a}"
        );
        assert_eq!(
            strip_volatile_fields(a),
            strip_volatile_fields(b),
            "two runs at HEAD diverged at line {idx}:\nrun1={a}\nrun2={b}"
        );
    }
    emit("bd126_07_ci_lint_all_cards.jsonl", &run1);
}
