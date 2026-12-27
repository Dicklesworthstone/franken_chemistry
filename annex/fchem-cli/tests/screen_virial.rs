//! Real molecular identities and full command records, compared with the issued study.
#![forbid(unsafe_code)]
mod run;
use fchem_cli::json::Value;
use run::{Ran, assert_valid, fchem, validate};

fn read(smiles: &str, t: &str) -> Ran {
    fchem(&["screen", "virial", smiles, "--kelvin", t])
}

fn number(value: &Value, path: &str) -> f64 {
    value.at(path).unwrap().to_json().parse().unwrap()
}

fn close(got: f64, want: f64) {
    assert!(
        (got - want).abs() < 2e-10 * want.abs().max(1.0),
        "{got} != {want}"
    );
}

#[test]
fn matches_the_issued_and_counterfactual_panels_without_admission() {
    let mut lines = Vec::new();
    for (s, history, root) in [
        (
            "N#N",
            include_str!("../../../docs/delivery/BD-554/origin/frozen/N2/forecast.json"),
            418.713_348_640_086_7,
        ),
        (
            "[H][H]",
            include_str!("../../../docs/delivery/BD-554/origin/frozen/H2/forecast.json"),
            72.187_003_558_936_5,
        ),
    ] {
        let issued = Value::parse(history).unwrap();
        for t in ["100", "150", "200", "250", "300", "400"] {
            let r = read(s, t);
            assert_eq!(r.exit, 0, "{} ms {}", r.elapsed_ms, r.line);
            assert_eq!(r.text("claim_class"), Some("Estimated"));
            assert_eq!(
                r.text("passport.value.path"),
                Some("payload.primary.B2_cm3_mol")
            );
            assert_eq!(
                r.text("passport.properties.numerical"),
                Some("EmpiricalEstimate")
            );
            assert_eq!(r.text("passport.properties.replay"), Some("same-isa"));
            assert_eq!(
                r.envelope.at("passport.authority.admitted"),
                Some(&Value::Null)
            );
            assert_eq!(r.envelope.get("admitted"), Some(&Value::Bool(false)));
            assert_eq!(
                r.envelope.get("writes_to_chemdb"),
                Some(&Value::Bool(false))
            );
            assert_eq!(
                r.envelope.get("grants").unwrap().as_array().unwrap().len(),
                0
            );
            let p = r.payload();
            assert_eq!(r.text("payload.target.smiles"), Some(s));
            close(number(p, "T_K"), t.parse().unwrap());
            close(number(p, "primary.Boyle_K"), root);
            close(number(p, "quadrature_32.Boyle_K"), root);
            assert!(number(p, "sensitivity.mean_energy_first_shift_cm3_mol") > 0.0);
            assert_eq!(p.at("hf.Boyle_K"), Some(&Value::Null));
            for tag in ["primary", "basis", "angular", "hf", "quadrature_32"] {
                let v = p.get(tag).unwrap();
                let b2 = number(v, "B2_cm3_mol");
                close(
                    b2,
                    number(&issued, &format!("predictions.{tag}.B2_cm3_mol.{t}")),
                );
                close(
                    b2,
                    number(v, "repulsion_cm3_mol") - number(v, "attraction_magnitude_cm3_mol"),
                );
            }
            lines.push(r.line);
        }
    }
    assert_valid(&lines);
}

#[test]
fn graph_not_spelling_selects_the_computation() {
    let mut lines = Vec::new();
    for (plain, other, t) in [("N#N", "[N]#[N]", "400"), ("[H][H]", "[H]-[H]", "30")] {
        let a = read(plain, t);
        let b = read(other, t);
        let c = fchem(&["screen", "virial", "--kelvin", t, plain]);
        let mol = fchem(&["structure", "inspect", other]);
        assert_eq!(a.exit, 0, "{}", a.line);
        assert_eq!(a.payload(), b.payload());
        assert_eq!(a.payload(), c.payload());
        assert_eq!(a.text("passport.provenance"), c.text("passport.provenance"));
        assert_ne!(a.text("inputs_blake3"), b.text("inputs_blake3"));
        assert_eq!(
            a.text("payload.target.molecule_id"),
            mol.text("payload.molecule")
        );
        assert_eq!(
            a.text("payload.sensitivity.sign"),
            Some(if plain == "N#N" {
                "sensitive to basis or orientation rule"
            } else {
                "negative across MP2 controls"
            })
        );
        lines.extend([a.line, b.line, c.line, mol.line]);
    }
    let tie = read("N#N", "418.7133486400867");
    assert_eq!(
        tie.text("payload.sensitivity.sign"),
        Some("unresolved at radial precision")
    );
    lines.push(tie.line);
    assert_valid(&lines);
}

#[test]
fn refuse_extra_inputs_wrong_graphs_and_rounded_outside_temperatures() {
    let mut lines = Vec::new();
    for s in [
        "[2H][2H]",
        "[15N]#[15N]",
        "[H+].[H-]",
        "NN",
        "N=N",
        "N.N",
        "N#N.N#N",
        "C#N",
        "[N+]#[N-]",
        "N#",
        "N2",
        "*",
    ] {
        let r = read(s, "150");
        assert_eq!(r.exit, 2, "{s}: {}", r.line);
        assert!(r.code().starts_with("FCHEM-IO-") || r.code() == "FCHEM-RUNG-OUT-OF-DOMAIN");
        assert_eq!(r.payload(), &Value::Null);
        lines.push(r.line);
    }
    for (s, t) in [
        ("N#N", "19.999999999999999999"),
        ("N#N", "-1"),
        ("[H][H]", "0"),
        ("[H][H]", "5000.00000000000001"),
    ] {
        let r = read(s, t);
        assert_eq!(r.code(), "FCHEM-RUNG-OUT-OF-DOMAIN", "{}", r.line);
        lines.push(r.line);
    }
    for bad in [
        "N#N",
        "--kelvin 100",
        "N#N --kelvin",
        "N#N --kelvin 20 --kelvin 30",
        "N#N --kelvin 100 [H][H]",
        "N#N --kelvin NaN",
        "N#N --kelvin 1e2",
        "N#N --kelvin 200/1",
        "N#N --kelvin 300 --reference 2",
    ] {
        let mut argv = vec!["screen", "virial"];
        argv.extend(bad.split_ascii_whitespace());
        let r = fchem(&argv);
        assert_eq!(r.exit, 1, "{}", r.line);
        assert_eq!(r.code(), "FCHEM-IO-SCHEMA-INVALID");
        lines.push(r.line);
    }
    for (s, t) in [("N#N", "20"), ("[H][H]", "8"), ("[H][H]", "5000")] {
        let r = read(s, t);
        assert_eq!(r.exit, 0, "{}", r.line);
        lines.push(r.line);
    }
    assert_valid(&lines);
}

#[test]
fn replay_protects_the_answer_and_schema_protects_the_grid_binding() {
    use std::io::Write;
    let result = read("N#N", "150");
    assert_eq!(result.exit, 0, "{}", result.line);
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(dir).unwrap();
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let replay = |tag: &str, line: &str| {
        let output = dir.join(format!("virial-{}-{stamp}-{tag}.json", std::process::id()));
        std::fs::File::create_new(&output)
            .unwrap()
            .write_all(line.as_bytes())
            .unwrap();
        fchem(&["replay", output.to_str().unwrap()])
    };
    let yes = replay("yes", &result.line);
    assert_eq!(yes.exit, 0, "{}", yes.line);
    let t = result.payload().at("primary.Boyle_K").unwrap().to_json();
    let altered = result
        .line
        .replacen(&format!(r#""Boyle_K":{t}"#), r#""Boyle_K":422"#, 1);
    assert_ne!(altered, result.line);
    let no = replay("no", &altered);
    assert_eq!(no.code(), "FCHEM-GYM-REPLAY-DIFFERS", "{}", no.line);
    for (from, to) in [
        (r#""formula":"N2""#, r#""formula":"H2""#),
        ("N2/primary.cp.json", "H2/primary.cp.json"),
        ("b3:601f239e", "b3:701f239e"),
        (r#""range_K":[20,5000]"#, r#""range_K":[8,5000]"#),
        (r#""repulsion_cm3_mol":"#, r#""repulsion_m3_mol":"#),
        (r#""Boyle_K":null"#, r#""Boyle_K":300"#),
    ] {
        let bad = result.line.replacen(from, to, 1);
        assert_ne!(bad, result.line);
        assert!(validate(&[bad]).is_err(), "{from}");
    }
    assert_valid(&[result.line, yes.line, altered, no.line]);
}
