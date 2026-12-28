//! FW-76.03: the Claim Passport on every verb's documented example, and what its `provenance` follows.

mod common;
mod run;

use fchem_cli::envelope::ClaimClass;
use fchem_cli::json::{self, Value};
use fchem_cli::verbs::{VERBS, Verb};
use run::{Ran, assert_valid, fchem, validate};

const MELTING: [&str; 7] = [
    "screen",
    "melting",
    "acid:14",
    "--reference",
    "acid:12=317",
    "--reference",
    "acid:16=336",
];

/// What is wrong with the passport of a documented example, beyond what the published validator checks.
fn wrong(verb: &Verb, ran: &Ran) -> Option<String> {
    let Some(passport) = ran.envelope.get("passport") else {
        return Some("there is no passport field".to_owned());
    };
    if ran.text("claim_class") == Some("Refused") {
        return (*passport != Value::Null).then(|| "a refusal has a passport".to_owned());
    }
    // A verb whose range is not checked must not say that it refuses outside one (fc-bd-001-qomnv).
    let regime = ran.text("five_explicits.regime").unwrap_or_default();
    if ran.text("passport.domain") == Some("not-checked") && regime.contains("refuse") {
        return Some(format!(
            "its passport does not check the range, but its regime says {regime:?}"
        ));
    }
    if passport.at("authority.admitted") != Some(&Value::Null) {
        return Some("it shows admitted authority".to_owned());
    }
    let declared = match verb.class {
        ClaimClass::NoClaim => None,
        ClaimClass::Estimated => Some("Estimated"),
    };
    if ran.text("passport.authority.declared") != declared {
        return Some(format!("it does not declare {declared:?}"));
    }
    if ran.text("passport.selection") != Some("exploratory: selection not covered") {
        return Some("it does not say that no guarantee covers the selection".to_owned());
    }
    // A verb that names one answer must show that answer.
    let named = verb.stamp.value.map(|(path, _)| format!("payload.{path}"));
    if ran.text("passport.value.path") != named.as_deref() {
        return Some(format!("its value is not {named:?}"));
    }
    let shown = ran.text("passport.value.q");
    let answer = named.and_then(|path| match ran.envelope.at(&path) {
        Some(Value::Number(text) | Value::Text(text)) => Some(text.clone()),
        _ => None,
    });
    (shown != answer.as_deref()).then(|| format!("it shows {shown:?}, the answer is {answer:?}"))
}

/// The passport as printed.
fn printed(ran: &Ran) -> &str {
    let after = ran.line.split_once(",\"passport\":").map(|(_, rest)| rest);
    after
        .and_then(|rest| rest.split_once(",\"payload\":"))
        .map_or("null", |(passport, _)| passport)
}

#[test]
fn every_documented_example_carries_a_passport() {
    let (mut lines, mut failures, mut refused) = (Vec::new(), Vec::new(), Vec::new());
    for verb in VERBS {
        let ran = fchem(&[verb.path, verb.example].concat());
        let found = wrong(verb, &ran);
        let digest = json::string(ran.text("inputs_blake3").unwrap());
        common::Line {
            bead: "FW-76.03",
            stage: "passport",
            detail: format!(
                "\"verb\":{},\"problem\":{},\"passport\":{}",
                json::string(&verb.path.join(" ")),
                json::optional(found.as_deref()),
                printed(&ran)
            ),
            inputs: format!("{{\"arguments\":{digest}}}"),
            outcome: if found.is_none() { "PASS" } else { "FAIL" },
            refusal: ran.text("refusal.code"),
            git_rev: ran.text("git_rev"),
            elapsed_ms: ran.elapsed_ms,
        }
        .print();
        if ran.exit != 0 {
            refused.push((verb.path.join(" "), ran.code().to_owned()));
        }
        failures.extend(found.map(|what| format!("{:?}: {what}", verb.path)));
        lines.push(ran.line);
    }
    assert!(failures.is_empty(), "{failures:#?}");
    // Its documented example is a question about service life, which no staged verb may answer.
    let expected = ("durability screen", "FCHEM-DUR-SERVICE-LIFE");
    assert_eq!(refused, [(expected.0.to_owned(), expected.1.to_owned())]);
    // The validator also checks that a passport is present and that the plan defines each step.
    assert_valid(&lines);
}

/// Whether `identity` identifies the inputs: the same for any order of a set, and different for any other change.
fn follows_inputs(identity: impl Fn(&Ran) -> String) -> Result<(), String> {
    let question = |start: &[&str], options: &[&[&str]]| {
        let ran = fchem(&[start, &options.concat()].concat());
        assert_eq!(ran.exit, 0, "{}", ran.line);
        ran
    };
    let melting = &MELTING[..3];
    let sets: [(&[&str], [&[&str]; 2]); 3] = [
        (melting, [&MELTING[3..5], &MELTING[5..]]),
        (
            &[
                "decide", "touch", "contact", "26.19", "113.4", "--errors", "0.20", "2",
            ],
            [&["--reference-errors", "0.1", "1"], &["--seconds", "1800"]],
        ),
        (
            &[
                "decide", "touch", "recharge", "27.10", "100", "--errors", "0", "0",
            ],
            [&["--supercooling", "4"], &["--supercooling-error", "0.10"]],
        ),
    ];
    for (start, [a, b]) in sets {
        let (one, other) = (question(start, &[a, b]), question(start, &[b, a]));
        assert_eq!(one.payload(), other.payload(), "{start:?}");
        if identity(&one) != identity(&other) {
            return Err(format!("{start:?}: the order of a set changed it"));
        }
    }

    let first = question(melting, &[&MELTING[3..]]);
    // The same temperature with two more bytes, so the same answer. Then another temperature.
    let longer = question(melting, &[&["--reference", "acid:12=317.0"], &MELTING[5..]]);
    assert_eq!(first.payload(), longer.payload());
    let warmer = question(melting, &[&["--reference", "acid:12=318"], &MELTING[5..]]);
    // The order of formulas is not a set: it is the order of the answer.
    let burn =
        |fuel: [&str; 2]| question(&["formula", "balance"], &[&fuel, &["--to", "CO2", "H2O"]]);
    let changed = [
        (&first, &longer),
        (&first, &warmer),
        (&burn(["C3H8", "O2"]), &burn(["O2", "C3H8"])),
    ];
    for (one, other) in changed {
        if identity(one) == identity(other) {
            return Err(format!("a changed input did not change it: {}", other.line));
        }
    }
    Ok(())
}

fn provenance(ran: &Ran) -> String {
    ran.text("passport.provenance").unwrap().to_owned()
}

#[test]
fn provenance_follows_the_inputs() {
    assert_eq!(follows_inputs(provenance), Ok(()));
    // The planted defect: provenance taken from the output.
    let from_output = follows_inputs(|ran| format!("{:?}", ran.payload())).unwrap_err();
    assert!(from_output.contains("a changed input"), "{from_output}");
    // `inputs_blake3` identifies the command line as given, so it cannot stand in for the provenance.
    let as_given = |ran: &Ran| ran.text("inputs_blake3").unwrap().to_owned();
    let ordered = follows_inputs(as_given).unwrap_err();
    assert!(ordered.contains("the order of a set"), "{ordered}");
}

#[test]
fn provenance_counts_a_file_by_its_content() {
    let recipe = "crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml";
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = std::fs::read_to_string(root.join(recipe)).unwrap();
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    let ask = |path: &str| provenance(&fchem(&["formulate", "recipe", path]));
    let copy = |name: &str, text: &str| {
        let path = dir.join(format!("passport-{}-{name}.toml", std::process::id()));
        std::fs::write(&path, text).unwrap();
        ask(path.to_str().unwrap())
    };
    let original = ask(recipe);
    assert_eq!(copy("same", &text), original);
    assert_ne!(copy("one-byte-more", &format!("{text}\n")), original);

    // Two saved results at one path are two inputs of `explain`.
    let saved = dir.join(format!("passport-{}-saved.json", std::process::id()));
    let explained = |acid: &str| {
        let refused = fchem(&["screen", "melting", acid, "--reference", "acid:13=315"]);
        assert_eq!(refused.exit, 2, "{}", refused.line);
        std::fs::write(&saved, &refused.line).unwrap();
        let ran = fchem(&["explain", saved.to_str().unwrap()]);
        assert_eq!(ran.exit, 0, "{}", ran.line);
        (
            provenance(&ran),
            ran.text("inputs_blake3").unwrap().to_owned(),
        )
    };
    let (one, other) = (explained("acid:15"), explained("acid:17"));
    assert_ne!(one.0, other.0);
    assert_ne!(one.1, other.1);
}

/// Planted defects in a real answer. The published validator must name each one.
#[test]
fn a_passport_that_overstates_is_rejected() {
    let honest = fchem(&MELTING).line;
    assert_valid(std::slice::from_ref(&honest));
    let receipt = format!("\"admitted\":\"b3:{}\"", "0".repeat(64));
    for (from, to, tag) in [
        (
            "\"declared\":\"Estimated\"",
            "\"declared\":\"Verified\"",
            "PASSPORT-DECLARED",
        ),
        ("\"admitted\":null", &receipt, "PASSPORT-ADMITTED"),
        ("lab.sheet PROT-DSC-02", "run more models", "PASSPORT-STEP"),
        (
            "lab.sheet PROT-DSC-02",
            "lab.sheet PROT-DSC-99",
            "PASSPORT-STEP",
        ),
    ] {
        assert_eq!(honest.matches(from).count(), 1, "{from}: {honest}");
        let said = validate(&[honest.replace(from, to)]).unwrap_err();
        assert!(said.contains(tag), "{to}: {said}");
    }
}

#[test]
fn the_passport_says_what_is_known_about_the_range() {
    let domain = |args: &[&str]| fchem(args).text("passport.domain").map(str::to_owned);
    assert_eq!(domain(&MELTING).as_deref(), Some("inside"));
    let alkane = [
        "screen",
        "melting",
        "alkane:14",
        "--exploratory",
        "--reference",
        "alkane:12=263",
        "--reference",
        "alkane:16=291",
    ];
    assert_eq!(domain(&alkane).as_deref(), Some("exploratory"));

    let example = |path: &[&str]| {
        let verb = VERBS.iter().find(|verb| verb.path == path).unwrap();
        fchem(&[verb.path, verb.example].concat())
    };
    // Bounds on a conductivity take no temperature range. A ledger books what the caller declared.
    for (path, expected, numerical) in [
        (["meso", "thermal"], "not-checked", "EmpiricalEstimate"),
        (
            ["meso", "foam-thermal"],
            "inside-declared",
            "EmpiricalEstimate",
        ),
        (["migrate", "ledger"], "not-checked", "ExactValue"),
    ] {
        let ran = example(&path);
        assert_eq!(ran.text("passport.domain"), Some(expected), "{path:?}");
        let shown = ran.text("passport.properties.numerical");
        assert_eq!(shown, Some(numerical), "{path:?}");
    }

    // The step that is missing is printed as missing, not as an empty list.
    let ran = example(&["meso", "phase-stability"]);
    let steps = "\"promote\":[{\"cost\":null,\"step\":\"NoKnownIdentifyingAction\"}]";
    assert!(ran.line.contains(steps), "{}", ran.line);
}

#[test]
fn a_table_shows_the_short_form() {
    let table = |args: &[&str]| {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_fchem"))
            .args(args)
            .args(["--format", "table"])
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap()
    };
    let shown = table(&MELTING);
    for expected in [
        "Passport: declared Estimated | form Absolute | domain inside | replay cross-isa\n",
        "Not admitted because: NoAdmissionPath{annex:fchem}, NoCalibrationRecord{neighbour-melting-rule}\n",
        "What would help: lab.sheet PROT-DSC-02\n",
    ] {
        assert!(shown.contains(expected), "{expected}: {shown}");
    }
    let refused = table(&["screen", "melting", "acid:15", "--reference", "acid:13=315"]);
    assert!(refused.contains("Refused: "), "{refused}");
    assert!(!refused.contains("Passport"), "{refused}");
    let help = table(&["screen", "melting", "--help"]);
    assert!(!help.contains("Passport"), "{help}");
}
