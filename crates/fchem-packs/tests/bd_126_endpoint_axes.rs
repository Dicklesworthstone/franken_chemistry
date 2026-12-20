//! BD-126.02: Endpoint mandatory-axes lint driven from the §30.5 key registry file (G-DATA-13).

mod support;

use fchem_packs::Rule;
use fchem_packs::lint::endpoint_axes::{DEFAULT_KEY_REGISTRY_PATH, KeyAxisRegistry, KeyAxisSpec};
use std::collections::BTreeSet;
use std::time::Instant;
use support::{CASES, Line, Rng, b3, case_seed, emit, master_seed, workspace};

const SEED_BD_126_02: u64 = 0xBD12_6002_2026_1220;

fn load_registry() -> KeyAxisRegistry {
    KeyAxisRegistry::load(&workspace().join(DEFAULT_KEY_REGISTRY_PATH))
        .expect("registries/property_keys.toml loads")
}

fn complete_card_lines(spec: &KeyAxisSpec, use_known_zero: bool) -> Vec<(String, String)> {
    let mut lines = vec![
        ("card_id".to_owned(), format!("\"m1-{}\"", spec.name)),
        ("property".to_owned(), format!("\"{}\"", spec.name)),
    ];
    for axis in &spec.mandatory_axes {
        let forbid_unknown = spec.no_unknown_axes.iter().any(|a| a == axis);
        if axis.ends_with("_known") {
            lines.push((axis.clone(), "[0, 0]".to_owned()));
        } else if use_known_zero && !forbid_unknown {
            lines.push((format!("{axis}_known"), "[0, 0]".to_owned()));
        } else if axis == "heating_rate" || axis == "scan_rate" || axis == "frequency" {
            lines.push((axis.clone(), "10.0".to_owned()));
        } else {
            lines.push((axis.clone(), "\"stated_value\"".to_owned()));
        }
    }
    for group in &spec.any_of_axes {
        if let Some(first) = group.first() {
            lines.push((first.clone(), "0.5".to_owned()));
        }
    }
    lines
}

fn render(lines: &[(String, String)]) -> String {
    lines.iter().map(|(k, v)| format!("{k} = {v}\n")).collect()
}

fn assert_no_query_code(code: Option<&str>, ctx: &str) {
    assert_ne!(code, Some("FCHEM-ID-MISSING-AXIS"), "{ctx}");
    assert_ne!(code, Some("FCHEM-ID-REFERENCE-SCOPE"), "{ctx}");
}

#[test]
fn bd_126_02_unit_every_section_30_5_family_open_id_01_02_and_live_registry_edit() {
    let started = Instant::now();
    let reg = load_registry();
    let mut families = BTreeSet::new();
    let mut logs = Vec::new();

    for spec in reg.entries() {
        families.insert(spec.family.clone());
        let full = render(&complete_card_lines(spec, false));
        reg.lint_text(&full)
            .unwrap_or_else(|e| panic!("complete card for `{}` failed: {e}\n{full}", spec.name));

        // Every non-no_unknown mandatory axis is satisfied by `*_known [0,0]`.
        let with_unknown = render(&complete_card_lines(spec, true));
        reg.lint_text(&with_unknown).unwrap_or_else(|e| {
            panic!("*_known [0,0] card for `{}` failed: {e}\n{with_unknown}", spec.name)
        });

        // Dropping the first mandatory axis refuses FCHEM-DATA-AXES-MISSING naming that axis.
        if let Some(axis) = spec.mandatory_axes.first() {
            let dropped: Vec<_> = complete_card_lines(spec, false)
                .into_iter()
                .filter(|(k, _)| k != axis)
                .collect();
            let text = render(&dropped);
            let err = reg
                .lint_text(&text)
                .expect_err(&format!("key `{}` missing `{axis}` must refuse", spec.name));
            assert_eq!(err.rule, Rule::AxesMissing);
            assert_eq!(err.code(), Some("FCHEM-DATA-AXES-MISSING"));
            assert_no_query_code(err.code(), &spec.name);
            assert!(
                err.reason.contains(axis),
                "refusal for `{}` must name `{axis}`: {}",
                spec.name,
                err.reason
            );
            logs.push(
                Line::check("BD-126.02", format!("endpoint/missing/{}/{axis}", spec.name), started)
                    .input("card", b3(text.as_bytes()))
                    .refused(&err)
                    .render(),
            );
        }
    }
    for required_family in [
        "transition_temperatures_dsc",
        "transition_temperatures_dma",
        "dynamic_modulus",
        "pcm_calorics",
        "contact",
        "compression_set",
        "probe_tack",
        "network",
    ] {
        assert!(
            families.contains(required_family),
            "registry missing §30.5 family `{required_family}`"
        );
    }

    // OPEN-ID-02: both compression_set_iso1856 and compression_set_astm_d3574_d require `basis`
    // and accept `basis_known [0,0]`.
    for cs_key in ["compression_set_iso1856", "compression_set_astm_d3574_d"] {
        let spec = reg.get(cs_key).expect(cs_key);
        let no_basis: Vec<_> = complete_card_lines(spec, false)
            .into_iter()
            .filter(|(k, _)| k != "basis")
            .collect();
        let err = reg.lint_text(&render(&no_basis)).expect_err("missing basis must refuse");
        assert_eq!(err.code(), Some("FCHEM-DATA-AXES-MISSING"));
        assert!(err.reason.contains("basis"), "{cs_key}: {}", err.reason);

        let mut with_basis_known = no_basis;
        with_basis_known.push(("basis_known".to_owned(), "[0, 0]".to_owned()));
        reg.lint_text(&render(&with_basis_known))
            .unwrap_or_else(|e| panic!("{cs_key} with basis_known [0,0] must pass: {e}"));
    }

    // OPEN-ID-01: DSC card without `heating_rate` (or with heating_rate_known [0,0]) refuses.
    let dsc = reg.get("tg_dsc_midpoint").expect("tg_dsc_midpoint");
    let no_hr: Vec<_> = complete_card_lines(dsc, false)
        .into_iter()
        .filter(|(k, _)| k != "heating_rate")
        .collect();
    let hr_err = reg.lint_text(&render(&no_hr)).expect_err("DSC without heating_rate must refuse");
    assert_eq!(hr_err.code(), Some("FCHEM-DATA-AXES-MISSING"));
    assert!(hr_err.reason.contains("heating_rate"));
    let mut hr_unknown = no_hr;
    hr_unknown.push(("heating_rate_known".to_owned(), "[0, 0]".to_owned()));
    let hr_unk_err = reg
        .lint_text(&render(&hr_unknown))
        .expect_err("DSC with heating_rate_known [0,0] must refuse (OPEN-ID-01)");
    assert_eq!(hr_unk_err.code(), Some("FCHEM-DATA-AXES-MISSING"));

    // Dynamic registry check: editing the registry data changes the verdict with ZERO code change.
    let raw = std::fs::read_to_string(workspace().join(DEFAULT_KEY_REGISTRY_PATH)).unwrap();
    let edited = raw.replace(
        "mandatory_axes = [\"scan_rate\", \"cycle_index\", \"capsule_state\"]",
        "mandatory_axes = [\"scan_rate\", \"cycle_index\", \"capsule_state\", \"crucible_seal_type\"]",
    );
    let edited_reg = KeyAxisRegistry::parse(&edited).expect("edited registry parses");
    let pcm_card = render(&complete_card_lines(reg.get("latent_heat_fusion").unwrap(), false));
    reg.lint_text(&pcm_card).expect("passes original registry");
    let edited_err = edited_reg
        .lint_text(&pcm_card)
        .expect_err("fails when registry adds crucible_seal_type");
    assert_eq!(edited_err.code(), Some("FCHEM-DATA-AXES-MISSING"));
    assert!(edited_err.reason.contains("crucible_seal_type"));

    emit("bd126_02_unit.jsonl", &logs);
}

#[test]
fn bd_126_02_property_remove_any_mandatory_axis_optional_fields_and_order_invariance() {
    let started = Instant::now();
    let reg = load_registry();
    let specs: Vec<&KeyAxisSpec> = reg
        .entries()
        .filter(|s| !s.mandatory_axes.is_empty())
        .collect();
    let master = master_seed(SEED_BD_126_02);
    for i in 0..CASES {
        let seed = case_seed(master, i);
        let mut rng = Rng::new(seed);
        let spec = specs[rng.index(specs.len())];
        let mut lines = complete_card_lines(spec, rng.chance(35));
        if rng.chance(50) {
            lines.push(("optional_memo".to_owned(), format!("\"m_{seed:016x}\"")));
        }
        rng.shuffle(&mut lines);
        let pass_text = render(&lines);
        reg.lint_text(&pass_text).unwrap_or_else(|e| {
            panic!("seed={seed} key={} complete card failed: {e}\ncard:\n{pass_text}", spec.name)
        });

        let drop_axis = &spec.mandatory_axes[rng.index(spec.mandatory_axes.len())];
        let known_name = format!("{drop_axis}_known");
        let dropped: Vec<_> = lines
            .into_iter()
            .filter(|(k, _)| k != drop_axis && k != &known_name)
            .collect();
        let fail_text = render(&dropped);
        let Err(err) = reg.lint_text(&fail_text) else {
            panic!(
                "seed={seed} key={} missing `{drop_axis}` unexpectedly passed:\n{fail_text}",
                spec.name
            );
        };
        assert_eq!(err.code(), Some("FCHEM-DATA-AXES-MISSING"), "seed={seed}");
        assert_no_query_code(err.code(), &spec.name);
        assert!(
            err.reason.contains(drop_axis),
            "seed={seed} key={} refusal omitted `{drop_axis}`: {}",
            spec.name,
            err.reason
        );
    }
    let line = Line::check("BD-126.02", "endpoint/property/256", started)
        .input("seed", b3(format!("{master:016x}").as_bytes()))
        .extra("seed", format!("\"0x{master:016x}\""))
        .extra("cases", CASES.to_string())
        .render();
    emit("bd126_02_property.jsonl", &[line]);
}
