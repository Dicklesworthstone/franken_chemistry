//! fc-bd-001-6tw2a: every refusal code that a verb says it may give can be explained. That includes the codes the
//! contract proposes because the plan's §29.6 catalogue does not list them yet, such as FCHEM-IO-SCHEMA-INVALID.

mod common;
mod run;

use fchem_cli::json::{self, Value};
use fchem_cli::verbs::VERBS;
use run::{Ran, assert_valid, fchem};

fn log(ran: &Ran, stage: &str, detail: String, ok: bool) {
    let digest = json::string(ran.text("inputs_blake3").unwrap_or(""));
    common::Line {
        bead: "BD-107",
        stage,
        detail: format!("\"issue\":\"fc-bd-001-6tw2a\",{detail}"),
        inputs: format!("{{\"arguments\":{digest}}}"),
        outcome: if ok { "PASS" } else { "FAIL" },
        refusal: ran.text("refusal.code"),
        git_rev: ran.text("git_rev"),
        elapsed_ms: ran.elapsed_ms,
    }
    .print();
}

#[test]
fn every_code_a_verb_may_give_can_be_explained() {
    let mut codes: Vec<String> = Vec::new();
    for verb in VERBS {
        let help = fchem(&[verb.path, &["--help"]].concat());
        assert_eq!(help.exit, 0, "{}", help.line);
        let declared = help
            .payload()
            .get("refusal_codes")
            .and_then(Value::as_array);
        let declared = declared.unwrap_or_else(|| panic!("{:?}: {}", verb.path, help.line));
        codes.extend(
            declared
                .iter()
                .map(|code| code.as_str().unwrap().to_owned()),
        );
    }
    codes.sort();
    codes.dedup();
    assert!(codes.len() > 90, "{} codes: {codes:?}", codes.len());
    assert!(codes.iter().any(|code| code == "FCHEM-IO-SCHEMA-INVALID"));
    let mut lines = Vec::new();
    for code in &codes {
        let ran = fchem(&["explain", code]);
        let ok = ran.exit == 0 && ran.text("payload.code") == Some(code.as_str());
        log(
            &ran,
            "explain-code",
            format!("\"code\":{}", json::string(code)),
            ok,
        );
        assert!(ok, "{code}: {}", ran.line);
        lines.push(ran.line);
    }

    // A proposed code says so, and a catalogued one does not.
    let usage = fchem(&["explain", "FCHEM-IO-SCHEMA-INVALID"]);
    assert_eq!(usage.text("payload.area"), Some("IO"), "{}", usage.line);
    assert!(
        usage.text("payload.summary").unwrap().contains("malformed"),
        "{}",
        usage.line
    );
    assert!(
        usage.text("payload.note").unwrap().starts_with("Proposed:"),
        "{}",
        usage.line
    );
    let catalogued = fchem(&["explain", "FCHEM-DUR-SERVICE-LIFE"]);
    assert!(
        !catalogued.line.contains("Proposed:"),
        "{}",
        catalogued.line
    );

    // A saved usage refusal is explained with the contract's row.
    let refused = fchem(&["meso", "foam-thermal", "--no-such-flag"]);
    assert_eq!(
        (refused.exit, refused.code()),
        (1, "FCHEM-IO-SCHEMA-INVALID"),
        "{}",
        refused.line
    );
    let saved =
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("explain-usage-refusal.json");
    std::fs::write(&saved, &refused.line).unwrap();
    let explained = fchem(&["explain", saved.to_str().unwrap()]);
    let ok = explained.exit == 0
        && explained.text("payload.catalogue.code") == Some("FCHEM-IO-SCHEMA-INVALID")
        && explained
            .text("payload.catalogue.note")
            .is_some_and(|note| note.starts_with("Proposed:"));
    log(
        &explained,
        "explain-saved",
        "\"code\":\"FCHEM-IO-SCHEMA-INVALID\"".to_owned(),
        ok,
    );
    assert!(ok, "{}", explained.line);

    // A typo of a proposed code suggests it.
    let typo = fchem(&["explain", "FCHEM-IO-SCHEMA-INVLAID"]);
    assert_eq!(
        (typo.exit, typo.code()),
        (1, "FCHEM-IO-SCHEMA-INVALID"),
        "{}",
        typo.line
    );
    assert!(
        typo.text("refusal.fix")
            .unwrap()
            .contains("FCHEM-IO-SCHEMA-INVALID"),
        "{}",
        typo.line
    );

    lines.extend([
        usage.line,
        catalogued.line,
        refused.line,
        explained.line,
        typo.line,
    ]);
    assert_valid(&lines);
}

#[test]
fn saved_answers_require_the_writers_class_refusal_and_authority() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    let explain = |name: &str, line: &str| {
        let path = dir.join(format!("explain-{name}.json"));
        std::fs::write(&path, line).unwrap();
        fchem(&["explain", path.to_str().unwrap()])
    };
    let answer = fchem(&["formula", "parse", "H2O"]);
    let estimate = fchem(&["network", "--illustrative"]);
    let refused = fchem(&["formula", "parse", "--unknown"]);
    let mut lines = Vec::new();
    for (receipt, class) in [
        (&answer, "NoClaim"),
        (&estimate, "Estimated"),
        (&refused, "Refused"),
    ] {
        let result = explain(class, &receipt.line);
        assert_eq!(result.exit, 0, "{}", result.line);
        assert_eq!(result.text("payload.claim_class"), Some(class));
        assert_eq!(
            result.payload().get("refused"),
            Some(&Value::Bool(class == "Refused"))
        );
        lines.push(result.line);
    }
    let edits = [
        (r#""claim_class":"NoClaim""#, r#""claim_class":"Validated""#),
        (r#""claim_class":"NoClaim""#, r#""claim_class":"Refused""#),
        (r#""refusal":null,"#, ""),
        (r#""admitted":false"#, r#""admitted":true"#),
        (r#""grants":[]"#, r#""grants":["design"]"#),
        (r#""writes_to_chemdb":false"#, r#""writes_to_chemdb":true"#),
    ]
    .map(|(from, to)| answer.line.replacen(from, to, 1));
    let inconsistent = refused.line.replacen(
        r#""claim_class":"Refused""#,
        r#""claim_class":"Estimated""#,
        1,
    );
    for (i, line) in edits.iter().chain([&inconsistent]).enumerate() {
        Value::parse(line.trim_end()).unwrap();
        let result = explain(&format!("edit-{i}"), line);
        assert_eq!(
            (result.exit, result.code()),
            (1, "FCHEM-IO-SCHEMA-INVALID"),
            "{}",
            result.line
        );
        assert_eq!(result.payload(), &Value::Null);
        lines.push(result.line);
    }
    assert_valid(&lines);
}
