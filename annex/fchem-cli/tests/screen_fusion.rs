//! Fixed-pressure phase competition through the real staged executable.
#![forbid(unsafe_code)]
mod run;
use fchem_cli::json::Value;
use run::{Ran, assert_valid, fchem, validate};
use std::io::Write;

const FILE: &str = "annex/fchem-cli/examples/inputs/two-solids.json";
const SAMPLE: &str = include_str!("../examples/inputs/two-solids.json");
const DOMAIN: &str = "FCHEM-RUNG-OUT-OF-DOMAIN";
const SCHEMA: &str = "FCHEM-IO-SCHEMA-INVALID";

fn args(path: &str) -> [&str; 7] {
    [
        "screen",
        "fusion",
        path,
        "--origin",
        "synthetic",
        "--source",
        "invented phases",
    ]
}

fn pipe(doc: &str) -> Ran {
    run::fchem_input(&args("-"), Some(doc))
}

#[test]
fn one_graph_and_one_pressure_preserve_the_last_heat_and_file_identity() {
    let file = fchem(&args(FILE));
    let piped = pipe(SAMPLE);
    let reversed = fchem(&[
        "screen",
        "fusion",
        FILE,
        "--source",
        "invented phases",
        "--origin",
        "synthetic",
    ]);
    for r in [&file, &piped, &reversed] {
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
        assert_eq!(r.text("payload.target.smiles"), Some("CCCCCC(=O)O"));
        assert_eq!(r.text("payload.tm_K.lo"), Some("312.5"));
        assert_eq!(r.text("payload.tm_K.hi"), Some("312.5"));
        assert_eq!(r.text("payload.possible_last.0.crystal"), Some("beta"));
        assert_eq!(r.text("payload.earlier.0"), Some("alpha"));
        assert_eq!(r.text("payload.fusion_J_mol.lo"), Some("7500"));
        assert_eq!(r.text("payload.fusion_J_mol.hi"), Some("7500"));
        assert_eq!(r.payload(), file.payload());
        assert_eq!(
            r.text("passport.provenance"),
            file.text("passport.provenance")
        );
    }
    assert_eq!(piped.text("inputs_blake3"), file.text("inputs_blake3"));
    assert_ne!(reversed.text("inputs_blake3"), file.text("inputs_blake3"));
    let tied = pipe(&SAMPLE.replace("[500, 500]", "[750, 750]"));
    assert_eq!(tied.text("payload.tm_K.hi"), Some("300"));
    assert_eq!(tied.text("payload.fusion_J_mol.hi"), Some("12000"));
    assert_eq!(tied.text("payload.possible_last.1.crystal"), Some("beta"));
    assert_ne!(file.text("inputs_blake3"), tied.text("inputs_blake3"));
    let relabel = fchem(&[
        "screen",
        "fusion",
        FILE,
        "--origin",
        "computed",
        "--source",
        "model input",
    ]);
    assert_ne!(file.text("inputs_blake3"), relabel.text("inputs_blake3"));
    assert_eq!(relabel.text("payload.origin"), Some("computed"));
    assert_valid(&[
        file.line,
        piped.line,
        reversed.line,
        tied.line,
        relabel.line,
    ]);
}

#[test]
fn coupling_supplies_reference_uncertainty_not_a_fitted_point() {
    let s=SAMPLE.replacen(r#""g_ref_J_mol": [2000, 2000]"#,
        r#""linear_coupling": {"g0_J_mol":[1000,1000],"lambda":[0,0.5,1],"mean_delta_u_J_mol":[[1100,1100],[1000,1000],[900,900]]}"#,1);
    let r = pipe(&s);
    assert_eq!(r.exit, 0, "{}", r.line);
    assert_eq!(r.text("payload.liquid.method"), Some("linear coupling"));
    assert_eq!(r.text("payload.liquid.g_ref_J_mol.lo"), Some("1950"));
    assert_eq!(r.text("payload.liquid.g_ref_J_mol.hi"), Some("2050"));
    assert_eq!(r.text("payload.tm_K.lo"), Some("309.917355"));
    assert_eq!(r.text("payload.tm_K.hi"), Some("315.126051"));
    let bad = pipe(&s.replace("[900,900]", "[1111,1111]"));
    assert_eq!(bad.code(), DOMAIN, "{}", bad.line);
    assert_valid(&[r.line, bad.line]);
}

#[test]
fn no_unresolved_identity_partial_grid_or_second_energy_route() {
    let mut lines = Vec::new();
    for (old, new, expected) in [
        ("CCCCCC(=O)O", "CC.O", DOMAIN),
        ("CCCCCC(=O)O", "CC(O)C(=O)O", "FCHEM-IO-SMILES-STEREO-AMBIG"),
        ("CCCCCC(=O)O", "C(", "FCHEM-IO-SMILES-SYNTAX"),
        ("[250, 450]", "[450, 250]", DOMAIN),
        ("[250, 450]", "[250, 300, 450]", DOMAIN),
        ("[250, 450]", "[250, 250]", DOMAIN),
        ("[250, 450]", "[250, 275]", DOMAIN),
        ("101325", "0", DOMAIN),
        ("101325", "101325.0000001", DOMAIN),
        ("101325", "true", SCHEMA),
        ("[500, 500]", "[500, -500]", SCHEMA),
        ("[2000, 2000]", "[0, 0]", DOMAIN),
        ("[12000, 12000]", "[3000, 3000]", DOMAIN),
        (r#""phase_data":"#, r#""tm_K":300,"phase_data":"#, SCHEMA),
        (r#""beta":"#, r#""alpha":"#, SCHEMA),
        (
            r#""g_ref_J_mol":"#,
            r#""linear_coupling":{},"g_ref_J_mol":"#,
            SCHEMA,
        ),
    ] {
        let changed = SAMPLE.replacen(old, new, 1);
        assert_ne!(changed, SAMPLE);
        let r = pipe(&changed);
        assert_eq!(r.code(), expected, "{old} to {new}: {}", r.line);
        assert_eq!(r.payload(), &Value::Null);
        lines.push(r.line);
    }
    for flags in [
        ["--source", "phases", "--origin", "unknown"],
        ["--origin", "computed", "--source", " "],
        ["--source", "one", "--source", "two"],
    ] {
        let r = fchem(&[&["screen", "fusion", "-"][..], &flags[..]].concat());
        assert_eq!(r.code(), SCHEMA);
        lines.push(r.line);
    }
    assert_valid(&lines);
}

#[test]
fn replay_rechecks_every_crystal_and_duty_rejects_the_wrong_endpoint() {
    let result = fchem(&args(FILE));
    assert_eq!(result.exit, 0, "{}", result.line);
    let base = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(base).unwrap();
    let key = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let save = |kind: &str, data: &str| {
        let path = base.join(format!("fusion-{}-{key}-{kind}.json", std::process::id()));
        std::fs::File::create_new(&path)
            .unwrap()
            .write_all(data.as_bytes())
            .unwrap();
        path
    };
    let path = save("reference", &result.line);
    let name = path.to_str().unwrap();
    let replay = fchem(&["replay", name]);
    assert_eq!(replay.exit, 0, "{}", replay.line);
    let duty = fchem(&["decide", "touch", "joint", "--screen", name]);
    assert_eq!(duty.code(), SCHEMA, "{}", duty.line);
    let changed = result.line.replacen(r#""beta""#, r#""gamma""#, 1);
    assert_ne!(changed, result.line);
    let bad = save("changed", &changed);
    let altered = fchem(&["replay", bad.to_str().unwrap()]);
    assert_eq!(
        altered.code(),
        "FCHEM-GYM-REPLAY-DIFFERS",
        "{}",
        altered.line
    );
    for (from, to) in [
        (r#""possible_last":"#, r#""stale":"#),
        (r#""pressure_Pa":"101325""#, r#""pressure_Pa":101325"#),
        (r#""312.5""#, r#""-1""#),
        (r#""origin":"synthetic""#, r#""origin":"invented""#),
    ] {
        let bad = result.line.replacen(from, to, 1);
        assert_ne!(bad, result.line);
        assert!(validate(&[bad]).is_err());
    }
    assert_valid(&[result.line, replay.line, duty.line, altered.line]);
}
