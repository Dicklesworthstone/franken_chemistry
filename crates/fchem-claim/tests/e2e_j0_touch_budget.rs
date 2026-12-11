//! `BD-452.10`: End-to-end integration test driving `fchem-claim::budget` directly on the
//! `data/journeys/j-a-01-touch/` ingredient inputs (`J-A-01`, alias `J0-touch`) and writing
//! named sources and per-source contributions in §56.0 JSON-lines.
//!
//! - Reads `ingredients.toml`, `recipe.toml`, `cards/synthetic-gf-02a-pcm.toml`, and
//!   `cards/synthetic-matrix-pad.toml` directly (no journey receipt written per §56.0 rule 3 /
//!   G-SUB-06 / ADR-118).
//! - Compiles both the `known-answer` profile (stated PCM latent heat `200 kJ/kg`, `rel_half_width = 1/20`,
//!   weighted by `w_pcm = 3/10`, plus sensible/matrix sources) and the `real-anchor` profile
//!   (`fsri-memory-foam-pad-unconditioned-2022` `uncertainty_status = "unstated"` -> `BudgetStatus::NoClaim`).
//! - Verifies two-run determinism: identical JSON-lines apart from `ts`, `run`, `elapsed_ms`, and
//!   measured `budget` fields (lead ruling D1 Q-7).
//! - Records the hand-off to `BD-142` where the full `J0-touch` composition is recorded with `G-CLM-73`.

#![forbid(unsafe_code)]

mod support;

use fchem_claim::budget::{
    BudgetStatus, BudgetUnit, CompiledBudget, DerivedTerm, SensitivityRef, SourceContribution,
    SourceGraph, SourceNode, SourceScope, UncertaintyKind, UncertaintySourceId, compile_budget,
    compile_derived,
};
use std::path::{Path, PathBuf};
use std::time::Instant;
use support::{BudgetJourneyLine, b3, json_str, maybe_emit_bd452_log_line};

fn sid(name: &str) -> UncertaintySourceId {
    UncertaintySourceId::new(name).expect("valid UncertaintySourceId")
}

/// Parse `"num/den"` or decimal string from the journey TOML files into `f64` (exact for dyadic/short rationals).
fn parse_toml_number(raw: &str) -> f64 {
    if let Some((n, d)) = raw.split_once('/') {
        let num: f64 = n.trim().parse().expect("rational numerator");
        let den: f64 = d.trim().parse().expect("rational denominator");
        assert!(den > 0.0, "denominator must be positive");
        num / den
    } else {
        raw.trim().parse().expect("decimal number")
    }
}

/// Extract `key = "value"` from a simple TOML section or whole file (std-only, zero extra deps).
fn toml_quoted_value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let prefix = format!("{key} = \"");
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix(&prefix)
            && let Some(end) = rest.find('"')
        {
            return Some(&rest[..end]);
        }
    }
    None
}

#[derive(Debug)]
struct CardRow {
    property: String,
    value: f64,
    unit: String,
    stated: bool,
    rel_half_width: f64,
}

fn parse_card_rows(toml_text: &str) -> Vec<CardRow> {
    let mut rows = Vec::new();
    for block in toml_text.split("[[row]]").skip(1) {
        let property = toml_quoted_value(block, "property")
            .expect("row property")
            .to_owned();
        let value = parse_toml_number(toml_quoted_value(block, "value").expect("row value"));
        let unit = toml_quoted_value(block, "unit")
            .expect("row unit")
            .to_owned();
        let stated = toml_quoted_value(block, "uncertainty") == Some("stated");
        let rel_half_width =
            parse_toml_number(toml_quoted_value(block, "rel_half_width").expect("rel_half_width"));
        rows.push(CardRow {
            property,
            value,
            unit,
            stated,
            rel_half_width,
        });
    }
    rows
}

fn render_sources_json(budget: &CompiledBudget) -> String {
    let mut out = String::from("[");
    for (idx, c) in budget.contributions.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        let lin = c
            .linear_term
            .map_or_else(|| "null".to_owned(), |v| format!("{v:.6}"));
        out.push_str(&format!(
            "{{\"source\":{},\"kind\":{},\"unit\":{},\"net_sensitivity\":{:.6},\"linear_contribution\":{lin}}}",
            json_str(c.source.as_str()),
            json_str(c.kind.as_str()),
            json_str(c.source_unit.symbol()),
            c.net_sensitivity
        ));
    }
    out.push(']');
    out
}

/// Strip non-deterministic timing/run fields (`ts`, `run`, `elapsed_ms`, `budget`) for D1 Q-7
/// two-run reproducibility comparison.
fn strip_ephemeral_fields(line: &str) -> String {
    let mut out = line.to_owned();
    for key in ["\"ts\":", "\"run\":", "\"elapsed_ms\":", "\"budget\":"] {
        if let Some(pos) = out.find(key) {
            let val_start = pos + key.len();
            let rest = &out[val_start..];
            let end_offset = if rest.starts_with('{') {
                rest.find('}').map(|i| i + 1).unwrap_or(rest.len())
            } else if let Some(stripped) = rest.strip_prefix('"') {
                stripped.find('"').map(|i| i + 2).unwrap_or(rest.len())
            } else {
                rest.find([',', '}']).unwrap_or(rest.len())
            };
            out.replace_range(val_start..(val_start + end_offset), "\"<REDACTED>\"");
        }
    }
    out
}

fn run_j0_touch_budget_once(journey_dir: &Path) -> (String, String) {
    let started_known = Instant::now();
    let ingredients_bytes =
        std::fs::read(journey_dir.join("ingredients.toml")).expect("read ingredients.toml");
    let recipe_bytes = std::fs::read(journey_dir.join("recipe.toml")).expect("read recipe.toml");
    let pcm_bytes = std::fs::read(journey_dir.join("cards/synthetic-gf-02a-pcm.toml"))
        .expect("read synthetic-gf-02a-pcm.toml");
    let matrix_bytes = std::fs::read(journey_dir.join("cards/synthetic-matrix-pad.toml"))
        .expect("read synthetic-matrix-pad.toml");

    let ingredients_text = String::from_utf8(ingredients_bytes.clone()).unwrap();
    let recipe_text = String::from_utf8(recipe_bytes.clone()).unwrap();
    let pcm_text = String::from_utf8(pcm_bytes.clone()).unwrap();
    let matrix_text = String::from_utf8(matrix_bytes.clone()).unwrap();

    let w_pcm = parse_toml_number(
        toml_quoted_value(&recipe_text, "w_pcm_rational").expect("w_pcm_rational"),
    );
    let w_matrix = parse_toml_number(
        toml_quoted_value(&recipe_text, "w_matrix_rational").expect("w_matrix_rational"),
    );
    assert!((w_pcm + w_matrix - 1.0).abs() < 1e-12);

    let pcm_rows = parse_card_rows(&pcm_text);
    let matrix_rows = parse_card_rows(&matrix_text);
    let l_pcm = pcm_rows
        .iter()
        .find(|r| r.property == "latent_heat")
        .expect("PCM latent_heat row");
    let cp_pcm = pcm_rows
        .iter()
        .find(|r| r.property == "specific_heat_capacity")
        .expect("PCM specific_heat_capacity row");
    let cp_matrix = matrix_rows
        .iter()
        .find(|r| r.property == "specific_heat_capacity")
        .expect("matrix specific_heat_capacity row");
    assert!(l_pcm.stated && cp_pcm.stated && cp_matrix.stated);

    // 1. Known-answer profile: enthalpy change budget (kJ/kg) over ΔT = 4 K (26–30 °C PCM window).
    //    ΔH_foam = w_pcm * L_pcm + w_pcm * cp_pcm * ΔT + w_matrix * cp_matrix * ΔT
    let delta_t_k = 4.0_f64;
    let kj_per_kg = BudgetUnit::parse("kJ/kg").unwrap();
    let kj_per_kg_k = BudgetUnit::parse("kJ/(kg*K)").unwrap();
    let j_per_kg_k = BudgetUnit::parse("J/(kg*K)").unwrap();

    let mut g_known = SourceGraph::new();
    let s_l_pcm = sid("j-a-01:synthetic-gf-02a-pcm:latent_heat");
    let s_cp_pcm = sid("j-a-01:synthetic-gf-02a-pcm:specific_heat_capacity");
    let s_cp_mat = sid("j-a-01:synthetic-matrix-pad:specific_heat_capacity");

    let u_l_pcm = l_pcm.value * l_pcm.rel_half_width; // 200 * 1/20 = 10 kJ/kg
    let u_cp_pcm = cp_pcm.value * cp_pcm.rel_half_width; // 2 * 1/50 = 0.04 kJ/(kg*K)
    let u_cp_mat = cp_matrix.value * cp_matrix.rel_half_width; // 1500 * 1/20 = 75 J/(kg*K)

    g_known
        .add_source(
            SourceNode::stated(
                s_l_pcm.clone(),
                SourceScope::IngredientLot,
                UncertaintyKind::StandardUncertainty,
                BudgetUnit::parse(&l_pcm.unit).unwrap(),
                u_l_pcm,
            )
            .unwrap(),
        )
        .unwrap();
    g_known
        .add_source(
            SourceNode::stated(
                s_cp_pcm.clone(),
                SourceScope::IngredientLot,
                UncertaintyKind::StandardUncertainty,
                BudgetUnit::parse(&cp_pcm.unit).unwrap(),
                u_cp_pcm,
            )
            .unwrap(),
        )
        .unwrap();
    g_known
        .add_source(
            SourceNode::stated(
                s_cp_mat.clone(),
                SourceScope::IngredientLot,
                UncertaintyKind::StandardUncertainty,
                BudgetUnit::parse(&cp_matrix.unit).unwrap(),
                u_cp_mat,
            )
            .unwrap(),
        )
        .unwrap();
    // Synthetic cards are independent fixtures; latent_heat and cp on the same PCM card have
    // unknown dependence (so the compiler keeps the conservative bound between them!).
    g_known
        .add_independent_pair(s_l_pcm.clone(), s_cp_mat.clone())
        .unwrap();
    g_known
        .add_independent_pair(s_cp_pcm.clone(), s_cp_mat.clone())
        .unwrap();

    // Exact unit-checked sensitivities:
    // - ∂ΔH/∂L_pcm = w_pcm (kJ/kg)/(kJ/kg)
    // - ∂ΔH/∂cp_pcm = w_pcm * ΔT (kJ/kg)/(kJ/(kg*K))
    // - ∂ΔH/∂cp_matrix = w_matrix * ΔT * 1e-3 (kJ/kg)/(J/(kg*K)) -> explicit J -> kJ scale!
    let known_budget = compile_derived(
        &g_known,
        &[
            DerivedTerm::new(
                "pcm-latent",
                w_pcm,
                vec![SourceContribution::new(
                    s_l_pcm,
                    SensitivityRef::unit_scale(1.0, kj_per_kg.clone()).unwrap(),
                    UncertaintyKind::StandardUncertainty,
                )],
            ),
            DerivedTerm::new(
                "pcm-sensible",
                w_pcm,
                vec![SourceContribution::new(
                    s_cp_pcm,
                    SensitivityRef::new(delta_t_k, kj_per_kg.clone(), kj_per_kg_k).unwrap(),
                    UncertaintyKind::StandardUncertainty,
                )],
            ),
            DerivedTerm::new(
                "matrix-sensible",
                w_matrix,
                vec![SourceContribution::new(
                    s_cp_mat,
                    SensitivityRef::new(delta_t_k * 1e-3, kj_per_kg.clone(), j_per_kg_k.clone())
                        .unwrap(),
                    UncertaintyKind::StandardUncertainty,
                )],
            ),
        ],
        &kj_per_kg,
    )
    .expect("known-answer J-A-01 budget compiles");

    assert_eq!(known_budget.status, BudgetStatus::Stated);
    assert_eq!(known_budget.contributions.len(), 3);
    // Latent contribution = 0.3 * 10 = 3.0 kJ/kg; PCM sensible = 0.3 * 4 * 0.04 = 0.048 kJ/kg;
    // Matrix sensible = 0.7 * 4 * 1e-3 * 75 = 0.21 kJ/kg.
    // PCM pair has unknown dependence -> (3.0 + 0.048)^2 + 0.21^2 = 9.334404 -> sqrt = 3.055225687...
    let expected_sd = ((3.0_f64 + 0.048).powi(2) + 0.21_f64.powi(2)).sqrt();
    let got_sd = known_budget.standard_sd().unwrap();
    assert!(
        (got_sd - expected_sd).abs() < 1e-12,
        "J-A-01 known-answer budget mismatch: got={got_sd:.12} expected={expected_sd:.12} sources={:?}",
        known_budget.contributions
    );

    let known_line = BudgetJourneyLine {
        bead: "BD-452.10",
        journey: "J-A-01",
        stage: "j-a-01-touch/budget/known-answer",
        inputs: vec![
            ("ingredients_toml".to_owned(), b3(&ingredients_bytes)),
            ("recipe_toml".to_owned(), b3(&recipe_bytes)),
            ("pcm_card".to_owned(), b3(&pcm_bytes)),
            ("matrix_card".to_owned(), b3(&matrix_bytes)),
        ],
        outcome: "Evaluated",
        refusal: None,
        colour: Some("Estimated"),
        extra: vec![
            ("output_unit".to_owned(), json_str("kJ/kg")),
            ("standard_sd_kj_per_kg".to_owned(), format!("{got_sd:.6}")),
            ("sources".to_owned(), render_sources_json(&known_budget)),
            (
                "handoff".to_owned(),
                json_str("BD-142 records J0-touch composition with G-CLM-73"),
            ),
        ],
        started: started_known,
    }
    .render();

    // 2. Real-anchor profile: fsri-memory-foam-pad-unconditioned-2022 has uncertainty_status = "unstated"
    //    -> MUST propagate to BudgetStatus::NoClaim (Indeterminate, no journey receipt written).
    let started_real = Instant::now();
    assert!(
        ingredients_text.contains("id = \"fsri-memory-foam-pad-unconditioned-2022\"")
            && ingredients_text.contains("uncertainty_status = \"unstated\""),
        "ingredients.toml must declare fsri-memory-foam-pad-unconditioned-2022 unstated"
    );
    let mut g_real = SourceGraph::new();
    let s_l_pcm_r = sid("j-a-01:synthetic-gf-02a-pcm:latent_heat");
    let s_fsri_cp = sid("j-a-01:fsri-memory-foam-pad-unconditioned-2022:specific_heat_capacity");
    g_real
        .add_source(
            SourceNode::stated(
                s_l_pcm_r.clone(),
                SourceScope::IngredientLot,
                UncertaintyKind::StandardUncertainty,
                kj_per_kg.clone(),
                u_l_pcm,
            )
            .unwrap(),
        )
        .unwrap();
    g_real
        .add_source(SourceNode::unstated(
            s_fsri_cp.clone(),
            SourceScope::Anchor,
            UncertaintyKind::StandardUncertainty,
            j_per_kg_k.clone(),
        ))
        .unwrap();
    let real_budget = compile_budget(
        &g_real,
        &[
            SourceContribution::new(
                s_l_pcm_r,
                SensitivityRef::unit_scale(w_pcm, kj_per_kg.clone()).unwrap(),
                UncertaintyKind::StandardUncertainty,
            ),
            SourceContribution::new(
                s_fsri_cp.clone(),
                SensitivityRef::new(w_matrix * delta_t_k * 1e-3, kj_per_kg.clone(), j_per_kg_k)
                    .unwrap(),
                UncertaintyKind::StandardUncertainty,
            ),
        ],
        &kj_per_kg,
    )
    .expect("real-anchor profile compiles to NoClaim");
    assert_eq!(
        real_budget.status,
        BudgetStatus::NoClaim {
            unstated_sources: vec![s_fsri_cp]
        },
        "unstated FSRI matrix card must yield NoClaim"
    );

    let real_line = BudgetJourneyLine {
        bead: "BD-452.10",
        journey: "J-A-01",
        stage: "j-a-01-touch/budget/real-anchor",
        inputs: vec![
            ("ingredients_toml".to_owned(), b3(&ingredients_bytes)),
            ("recipe_toml".to_owned(), b3(&recipe_bytes)),
            ("pcm_card".to_owned(), b3(&pcm_bytes)),
        ],
        outcome: "Indeterminate",
        refusal: None,
        colour: None,
        extra: vec![
            ("budget_status".to_owned(), json_str("NoClaim")),
            ("sources".to_owned(), render_sources_json(&real_budget)),
            (
                "handoff".to_owned(),
                json_str("BD-142 records J0-touch composition with G-CLM-73"),
            ),
        ],
        started: started_real,
    }
    .render();

    (known_line, real_line)
}

/// `BD-452.10`: Drives `fchem-claim::budget` directly on `data/journeys/j-a-01-touch/` ingredient
/// inputs, verifies named sources & contributions, proves two-run reproducibility apart from
/// `ts`/`run`/`elapsed_ms`/measured `budget` fields, and writes no journey receipt.
#[test]
fn e2e_j0_touch_ingredient_budget_logs_named_sources_and_reproduces() {
    let crate_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let journey_dir: PathBuf = crate_root
        .parent()
        .and_then(Path::parent)
        .expect("workspace root")
        .join("data/journeys/j-a-01-touch");

    let (known_1, real_1) = run_j0_touch_budget_once(&journey_dir);
    let (known_2, real_2) = run_j0_touch_budget_once(&journey_dir);

    assert_eq!(
        strip_ephemeral_fields(&known_1),
        strip_ephemeral_fields(&known_2),
        "BD-452.10 known-answer log drifted across two runs at one revision"
    );
    assert_eq!(
        strip_ephemeral_fields(&real_1),
        strip_ephemeral_fields(&real_2),
        "BD-452.10 real-anchor log drifted across two runs at one revision"
    );
    assert!(known_1.contains("\"sources\":[") && real_1.contains("\"sources\":["));
    assert!(known_1.contains("j-a-01:synthetic-gf-02a-pcm:latent_heat"));
    assert!(real_1.contains("j-a-01:fsri-memory-foam-pad-unconditioned-2022:specific_heat_capacity"));

    maybe_emit_bd452_log_line(&known_1);
    maybe_emit_bd452_log_line(&real_1);
}
