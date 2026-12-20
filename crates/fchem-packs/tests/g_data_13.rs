//! BD-126.05: G-DATA-13 gate arm — PD-549 (an endpoint card missing a §30.5 mandatory axis, one per
//! M1 key family incl. DSC/DMA transition temperatures and probe tack) refuses `FCHEM-DATA-AXES-MISSING`;
//! complete cards pass (CGR-06; §36.6; §48.2).

mod support;

use fchem_packs::Rule;
use fchem_packs::lint::endpoint_axes::{DEFAULT_KEY_REGISTRY_PATH, KeyAxisRegistry};
use std::time::Instant;
use support::{Line, b3, emit, workspace};

struct FamilyFixture {
    family: &'static str,
    missing_axis: &'static str,
    planted_card: &'static str,
    honest_card: &'static str,
}

const FIXTURES: &[FamilyFixture] = &[
    FamilyFixture {
        family: "transition_temperatures_dsc",
        missing_axis: "heating_rate",
        planted_card: "\
card_id = \"pd549-dsc-no-heating-rate\"\n\
property = \"tg_dsc_midpoint\"\n\
cooling_rate = 10.0\n\
thermal_history = \"second_heat\"\n\
specimen_mass = 0.008\n",
        honest_card: "\
card_id = \"honest-dsc-midpoint\"\n\
property = \"tg_dsc_midpoint\"\n\
heating_rate = 10.0\n\
cooling_rate = 10.0\n\
thermal_history = \"second_heat\"\n\
specimen_mass = 0.008\n",
    },
    FamilyFixture {
        family: "transition_temperatures_dma",
        missing_axis: "frequency",
        planted_card: "\
card_id = \"pd549-dma-no-frequency\"\n\
property = \"tg_dma_tan_delta_peak\"\n\
heating_rate = 3.0\n\
strain_amplitude = 0.001\n\
deformation_mode = \"tension\"\n\
specimen_geometry = \"film_strip\"\n",
        honest_card: "\
card_id = \"honest-dma-tan-delta\"\n\
property = \"tg_dma_tan_delta_peak\"\n\
frequency = 1.0\n\
heating_rate = 3.0\n\
strain_amplitude = 0.001\n\
deformation_mode = \"tension\"\n\
specimen_geometry = \"film_strip\"\n",
    },
    FamilyFixture {
        family: "dynamic_modulus",
        missing_axis: "strain_amplitude",
        planted_card: "\
card_id = \"pd549-modulus-no-strain\"\n\
property = \"storage_modulus\"\n\
frequency = 1.0\n\
temperature = 305.15\n\
deformation_mode = \"shear\"\n",
        honest_card: "\
card_id = \"honest-storage-modulus\"\n\
property = \"storage_modulus\"\n\
frequency = 1.0\n\
temperature = 305.15\n\
deformation_mode = \"shear\"\n\
strain_amplitude = 0.005\n",
    },
    FamilyFixture {
        family: "pcm_calorics",
        missing_axis: "cycle_index",
        planted_card: "\
card_id = \"pd549-pcm-no-cycle\"\n\
property = \"latent_heat_fusion\"\n\
scan_rate = 5.0\n\
capsule_state = \"intact\"\n",
        honest_card: "\
card_id = \"honest-latent-heat\"\n\
property = \"latent_heat_fusion\"\n\
scan_rate = 5.0\n\
cycle_index = 2\n\
capsule_state = \"intact\"\n",
    },
    FamilyFixture {
        family: "contact",
        missing_axis: "contact_time",
        planted_card: "\
card_id = \"pd549-contact-no-time\"\n\
property = \"effusivity\"\n\
initial_temperatures = \"306K_295K\"\n\
contact_condition = \"dry\"\n\
contact_pressure = 2500.0\n\
compressive_strain = 0.15\n",
        honest_card: "\
card_id = \"honest-effusivity\"\n\
property = \"effusivity\"\n\
contact_time = 10.0\n\
initial_temperatures = \"306K_295K\"\n\
contact_condition = \"dry\"\n\
contact_pressure = 2500.0\n\
compressive_strain = 0.15\n",
    },
    FamilyFixture {
        family: "compression_set_iso1856",
        missing_axis: "basis",
        planted_card: "\
card_id = \"pd549-cs-iso1856-no-basis\"\n\
property = \"compression_set_iso1856\"\n\
method_variant = \"A\"\n\
strain = 0.50\n\
dwell_duration = 79200\n\
dwell_temperature = 343.15\n\
recovery_time = 1800\n\
recovery_temperature = 296.15\n",
        honest_card: "\
card_id = \"honest-cs-iso1856\"\n\
property = \"compression_set_iso1856\"\n\
method_variant = \"A\"\n\
basis_known = [0, 0]\n\
strain = 0.50\n\
dwell_duration = 79200\n\
dwell_temperature = 343.15\n\
recovery_time = 1800\n\
recovery_temperature = 296.15\n",
    },
    FamilyFixture {
        family: "compression_set_astm_d3574_d",
        missing_axis: "basis",
        planted_card: "\
card_id = \"pd549-cs-d3574d-no-basis\"\n\
property = \"compression_set_astm_d3574_d\"\n\
method_variant = \"Test_D\"\n\
strain = 0.90\n\
dwell_duration = 79200\n\
dwell_temperature = 343.15\n\
recovery_time = 1800\n\
recovery_temperature = 296.15\n",
        honest_card: "\
card_id = \"honest-cs-d3574d\"\n\
property = \"compression_set_astm_d3574_d\"\n\
method_variant = \"Test_D\"\n\
basis = \"original_thickness\"\n\
strain = 0.90\n\
dwell_duration = 79200\n\
dwell_temperature = 343.15\n\
recovery_time = 1800\n\
recovery_temperature = 296.15\n",
    },
    FamilyFixture {
        family: "probe_tack",
        missing_axis: "debond_rate",
        planted_card: "\
card_id = \"pd549-tack-no-debond\"\n\
property = \"probe_tack_max_stress\"\n\
probe_material = \"stainless_steel\"\n\
probe_geometry = \"flat_5mm\"\n\
probe_surface_finish = \"ra_0.4um\"\n\
contact_time = 1.0\n\
contact_pressure = 10000.0\n\
temperature = 305.15\n\
relative_humidity = 0.50\n\
film_thickness = 0.0001\n\
substrate = \"pc_abs\"\n\
contamination = \"none\"\n",
        honest_card: "\
card_id = \"honest-probe-tack\"\n\
property = \"probe_tack_max_stress\"\n\
probe_material = \"stainless_steel\"\n\
probe_geometry = \"flat_5mm\"\n\
probe_surface_finish = \"ra_0.4um\"\n\
contact_time = 1.0\n\
contact_pressure = 10000.0\n\
debond_rate = 0.001\n\
temperature = 305.15\n\
relative_humidity = 0.50\n\
film_thickness = 0.0001\n\
substrate = \"pc_abs\"\n\
contamination = \"none\"\n",
    },
];

fn reg() -> KeyAxisRegistry {
    KeyAxisRegistry::load(&workspace().join(DEFAULT_KEY_REGISTRY_PATH))
        .expect("registries/property_keys.toml loads")
}

/// Shared G-DATA-13 gate predicate: returns Err if a lint function admits any PD-549 card.
fn run_pd549_gate(lint_fn: impl Fn(&str) -> fchem_packs::Result<()>) -> Result<(), String> {
    for fx in FIXTURES {
        match lint_fn(fx.planted_card) {
            Ok(()) => {
                return Err(format!(
                    "planted defect not detected (CGR-06): family={} missing={} admitted card:\n{}",
                    fx.family, fx.missing_axis, fx.planted_card
                ));
            }
            Err(err) => {
                if err.rule != Rule::AxesMissing
                    || err.code() != Some("FCHEM-DATA-AXES-MISSING")
                    || !err.reason.contains(fx.missing_axis)
                {
                    return Err(format!(
                        "family={} expected FCHEM-DATA-AXES-MISSING naming {}, got: {err}",
                        fx.family, fx.missing_axis
                    ));
                }
            }
        }
    }
    Ok(())
}

#[test]
fn g_data_13_pd_549_planted_missing_endpoint_axes_refuse() {
    let started = Instant::now();
    let registry = reg();
    // Prove the gate predicate fails a planted PD-549 lint variant that admits missing-axis cards.
    let planted_fail = run_pd549_gate(|_| Ok(())).expect_err("planted PD-549 variant must fail gate");
    assert!(planted_fail.contains("planted defect not detected (CGR-06)"));

    // Prove the honest lint refuses every PD-549 card across all M1 §30.5 key families.
    run_pd549_gate(|card| registry.lint_text(card)).expect("honest lint catches every PD-549 card");

    let mut logs = Vec::new();
    for fx in FIXTURES {
        let err = registry.lint_text(fx.planted_card).expect_err(fx.family);
        logs.push(
            Line::check("BD-126.05", format!("g-data-13/pd549/{}", fx.family), started)
                .input("card", b3(fx.planted_card.as_bytes()))
                .refused(&err)
                .render(),
        );
    }
    emit("bd126_05_g_data_13_planted.jsonl", &logs);
}

#[test]
fn g_data_13_honest_complete_endpoint_cards_pass() {
    let started = Instant::now();
    let registry = reg();
    let mut logs = Vec::new();
    for fx in FIXTURES {
        registry.lint_text(fx.honest_card).unwrap_or_else(|e| {
            panic!("family={} expected PASS, got {e}\ncard:\n{}", fx.family, fx.honest_card)
        });
        logs.push(
            Line::check("BD-126.05", format!("g-data-13/honest/{}", fx.family), started)
                .input("card", b3(fx.honest_card.as_bytes()))
                .render(),
        );
    }
    emit("bd126_05_g_data_13_honest.jsonl", &logs);
}

#[test]
fn g_data_13_contract_entry_names_pd549_and_existing_tests() {
    let contract = std::fs::read_to_string(workspace().join("crates/fchem-packs/CONTRACT.md"))
        .expect("read CONTRACT.md");
    let row = contract
        .lines()
        .find(|l| l.starts_with("| G-DATA-13 (BD-126.05) |"))
        .expect("CONTRACT.md missing G-DATA-13 (BD-126.05) conformance row");
    assert!(row.contains("PD-549"), "row must name PD-549: {row}");
    let src = include_str!("g_data_13.rs");
    for test_fn in [
        "g_data_13_pd_549_planted_missing_endpoint_axes_refuse",
        "g_data_13_honest_complete_endpoint_cards_pass",
    ] {
        assert!(row.contains(&format!("`tests/g_data_13.rs::{test_fn}`")), "missing {test_fn} in {row}");
        assert!(src.contains(&format!("fn {test_fn}()")), "missing fn {test_fn}");
        assert!(!src.contains(&format!("#[ignore]\nfn {test_fn}()")), "{test_fn} ignored");
    }
}
