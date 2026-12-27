//! Real CLI, file digest, stdin, domain, schema and replay checks for finite cells.
#![forbid(unsafe_code)]
mod run;
use fchem_cli::json::Value;
use run::{Ran, assert_valid, fchem, fchem_input, validate};
use std::io::Write as _;

const PURE: &str = include_str!("../examples/inputs/levels.json");
const MIX: &str = include_str!("../examples/inputs/level-mixture.json");
const PURE_FILE: &str = "annex/fchem-cli/examples/inputs/levels.json";
const MIX_FILE: &str = "annex/fchem-cli/examples/inputs/level-mixture.json";
const INVALID: &str = "FCHEM-IO-SCHEMA-INVALID";
const DOMAIN: &str = "FCHEM-RUNG-OUT-OF-DOMAIN";
fn args<'a>(verb: &'a str, path: &'a str) -> [&'a str; 7] {
    [
        "screen",
        verb,
        path,
        "--origin",
        "synthetic",
        "--source",
        "invented cells",
    ]
}

fn pipe(verb: &str, data: &str) -> Ran {
    fchem_input(&args(verb, "-"), Some(data))
}

#[test]
fn same_questions_as_the_molar_screens_with_an_explicit_cell_inventory() {
    for (verb, file, doc, kind) in [
        ("fusion", PURE_FILE, PURE, "fchem.screen-cell-fusion.v1"),
        ("liquidus", MIX_FILE, MIX, "fchem.screen-cell-liquidus.v1"),
    ] {
        let a = fchem(&args(verb, file));
        let b = pipe(verb, doc);
        let extra = pipe(verb, &format!(" {doc}"));
        for r in [&a, &b, &extra] {
            assert_eq!(r.exit, 0, "{} ms: {}", r.elapsed_ms, r.line);
            assert_eq!(r.text("claim_class"), Some("Estimated"));
            assert_eq!(
                r.envelope.at("passport.authority.admitted"),
                Some(&Value::Null)
            );
            assert_eq!(
                r.envelope.get("writes_to_chemdb"),
                Some(&Value::Bool(false))
            );
            assert_eq!(r.text("payload.origin"), Some("synthetic"));
            assert_eq!(r.text("payload.source"), Some("invented cells"));
            assert_eq!(r.text("payload.schema"), Some(kind));
            assert_eq!(r.payload(), a.payload());
        }
        assert_eq!(b.text("inputs_blake3"), a.text("inputs_blake3"));
        assert_ne!(extra.text("inputs_blake3"), a.text("inputs_blake3"));
        if verb == "fusion" {
            assert_eq!(a.text("payload.tm_K.lo"), Some("334.835614"));
            assert_eq!(a.text("payload.tm_K.hi"), Some("334.835615"));
            assert_eq!(a.text("payload.possible_last.0.crystal"), Some("alpha"));
            assert_eq!(a.text("payload.possible_last.0.dTm_dP_K_MPa.lo"), Some("0"));
            assert_eq!(
                a.text("payload.possible_last.0.delta_V_cm3_mol.hi"),
                Some("0")
            );
        } else {
            assert_eq!(a.text("payload.best_liquidus_K.lo"), Some("198.167464"));
            assert_eq!(a.text("payload.best_liquidus_K.hi"), Some("198.167465"));
            assert_eq!(a.text("payload.at_target"), Some("supported"));
            for (row, cell) in a
                .payload()
                .get("recipe")
                .unwrap()
                .as_array()
                .unwrap()
                .iter()
                .zip(a.payload().get("cells").unwrap().as_array().unwrap())
            {
                assert_eq!(row.get("smiles"), cell.get("smiles"));
                let first = row.get("smiles").unwrap().as_str() == Some("CCO");
                assert_eq!(
                    cell.get("molecules_per_cell").unwrap().to_json(),
                    if first { "1" } else { "2" }
                );
                assert_eq!(
                    row.get("parts").unwrap().to_json(),
                    if first { "38" } else { "62" }
                );
            }
        }
        assert_valid(&[a.line, b.line, extra.line]);
    }
}

#[test]
fn a_molar_ingredient_and_a_cell_share_one_mole_basis() {
    // gamma has ΔG = 12000 - 40T per mole. The cell has two molecules.
    // At 235 K the two ideal solubility caps floor to 26 and 74.
    let phase = r#"{"pressure_Pa":100000,"grid_K":[100,480],
        "liquid":{"g_ref_J_mol":[8000,8000],"h_J_mol":[[12000,12000],[12000,12000]]},
        "crystals":{"gamma":{"g_ref_J_mol":[0,0],"h_J_mol":[[0,0],[0,0]]}}}"#;
    let mix = Value::parse(MIX).unwrap();
    let first = mix.at("inputs.components.0.phase_data").unwrap().to_json();
    let request = mix
        .to_json()
        .replacen(&first, phase, 1)
        .replace("199", "235");
    let base = pipe("liquidus", &request);
    let cold = pipe("liquidus", &request.replace("235", "234"));
    let wide = pipe("liquidus", &request.replace("[8000,8000]", "[7800,8200]"));
    for (r, status, low, high, chosen, sufficient, necessary) in [
        (
            &base,
            "supported",
            "234.374114",
            "234.374115",
            "26",
            "26",
            "26",
        ),
        (
            &cold,
            "excluded",
            "234.374114",
            "234.374115",
            "26",
            "25",
            "25",
        ),
        (
            &wide,
            "unresolved",
            "228.206187",
            "240.64635",
            "24",
            "20",
            "33",
        ),
    ] {
        assert_eq!(r.exit, 0, "{}", r.line);
        assert_eq!(r.text("payload.at_target"), Some(status));
        assert_eq!(r.text("payload.best_liquidus_K.lo"), Some(low));
        assert_eq!(r.text("payload.best_liquidus_K.hi"), Some(high));
        let p = r.payload();
        assert_eq!(p.get("cells").unwrap().as_array().unwrap().len(), 1);
        assert_eq!(r.text("payload.cells.0.smiles"), Some("CCCO"));
        assert_eq!(p.at("cells.0.molecules_per_cell").unwrap().to_json(), "2");
        let molecule = p
            .get("recipe")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v.get("smiles").and_then(Value::as_str) == Some("CCO"))
            .unwrap();
        for (key, expected) in [
            ("parts", chosen),
            ("sufficient_cap", sufficient),
            ("necessary_cap", necessary),
        ] {
            assert_eq!(molecule.get(key).unwrap().to_json(), expected);
        }
        assert_eq!(
            molecule.at("possible_last.0").and_then(Value::as_str),
            Some("gamma")
        );
    }
    assert_eq!(
        wide.text("payload.recipe_liquidus_K.lo"),
        Some("239.865847")
    );
    assert_valid(&[base.line, cold.line, wide.line]);
}

#[test]
fn a_count_is_an_integer_and_a_cell_cannot_borrow_another_reference() {
    let mut lines = Vec::new();
    for (from, to, why) in [
        (r#""molecules_per_cell": 1,"#, "", INVALID),
        (
            r#""molecules_per_cell": 1"#,
            r#""molecules_per_cell": 1.5"#,
            INVALID,
        ),
        (
            r#""molecules_per_cell": 1"#,
            r#""molecules_per_cell": 0"#,
            INVALID,
        ),
        (r#""degeneracy": 2"#, r#""degeneracy": true"#, INVALID),
        (r#""degeneracy": 1"#, r#""degeneracy": -1"#, INVALID),
        (
            r#""degeneracy": 2"#,
            r#""degeneracy": 1000000000001"#,
            DOMAIN,
        ),
        ("0.02", "\"0.02\"", INVALID),
        ("0.04", "0.040000000000000000001", DOMAIN),
        ("volume_A3", "volume_cm3", INVALID),
        (r#""volume_A3": 100"#, r#""volume_A3": 0"#, DOMAIN),
        (
            r#""energy_eV":"#,
            r#""g_ref_J_mol":[0,1],"energy_eV":"#,
            INVALID,
        ),
        ("100, 480", "100, 211", DOMAIN),
        ("0.02", "-0.08", DOMAIN),
    ] {
        let other = PURE.replacen(from, to, 1);
        assert_ne!(other, PURE);
        let r = pipe("fusion", &other);
        assert_eq!(r.code(), why, "{other}: {}", r.line);
        assert_eq!(r.payload(), &Value::Null);
        lines.push(r.line);
    }
    let cold = pipe("liquidus", &MIX.replace("199", "197"));
    assert_eq!(cold.text("payload.at_target"), Some("excluded"));
    lines.push(cold.line);
    let pressure = pipe("liquidus", &MIX.replacen("100000", "100001", 1));
    assert_eq!(pressure.code(), DOMAIN);
    lines.push(pressure.line);
    let absent = pipe("liquidus", &MIX.replace("molecules_per_cell", "particles"));
    assert_eq!(absent.code(), INVALID);
    assert!(absent.text("refusal.fix").unwrap().contains("levels.json"));
    lines.push(absent.line);
    assert_valid(&lines);
}

#[test]
fn the_cell_branches_have_checked_payloads_and_replay_recomputes_the_limits() {
    let base = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(base).unwrap();
    let tag = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let mut lines = Vec::new();
    for (verb, file, change, bad) in [
        ("fusion", PURE_FILE, "334.835614", r#""delta_V_cm3_mol":"#),
        ("liquidus", MIX_FILE, "198.167464", r#""cells":"#),
    ] {
        let a = fchem(&args(verb, file));
        assert_eq!(a.exit, 0, "{}", a.line);
        let replay = |suffix: &str, data: &str| {
            let path = base.join(format!(
                "cell-{verb}-{}-{tag}-{suffix}.json",
                std::process::id()
            ));
            std::fs::File::create_new(&path)
                .unwrap()
                .write_all(data.as_bytes())
                .unwrap();
            fchem(&["replay", path.to_str().unwrap()])
        };
        let b = replay("same", &a.line);
        assert_eq!(b.exit, 0, "{}", b.line);
        let edited = a.line.replacen(change, "101", 1);
        assert_ne!(edited, a.line);
        let c = replay("altered", &edited);
        assert_eq!(c.code(), "FCHEM-GYM-REPLAY-DIFFERS", "{}", c.line);
        for (from, to) in [
            (bad, r#""not_a_field":"#),
            (r#""molecules_per_cell":"#, r#""omitted":"#),
            ("fchem.screen-cell-", "fchem.screen-"),
        ] {
            let malformed = a.line.replacen(from, to, 1);
            assert_ne!(malformed, a.line);
            assert!(validate(&[malformed]).is_err());
        }
        lines.extend([a.line, b.line, c.line]);
    }
    assert_valid(&lines);
}
