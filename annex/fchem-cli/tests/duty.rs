//! FW-81.04: `fchem decide touch joint` through the binary. No lot and no value here is real.
//!
//! The expected verdicts were computed apart from `fchem`, by sampling the published table in Python.

mod common;
mod run;

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use fchem_cli::json::{self, Value};
use fchem_elements::Rational;
use fchem_elements::codec::document_hash;
use run::{Ran, assert_valid, fchem};

const FILE: &str = "annex/fchem-cli/examples/inputs/duty/assumed-lots.toml";
const EXAMPLE: &str = include_str!("../examples/inputs/duty/assumed-lots.toml");
const SUPERCOOLING: &str = "FCHEM-PROT-SUPERCOOL-UNMODELLED";
const UNRESOLVED: &str = "FCHEM-RUNG-SOURCE-UNRESOLVED";
const DIFFERS: &str = "FCHEM-GYM-REPLAY-DIFFERS";
const USAGE: &str = "FCHEM-IO-SCHEMA-INVALID";
const OUTSIDE: &str = "FCHEM-RUNG-OUT-OF-DOMAIN";
/// Dodecanol from its two neighbours. Both temperatures are made up.
const SCREEN: [&str; 7] = [
    "screen",
    "melting",
    "alcohol:12",
    "--reference",
    "alcohol:10=290",
    "--reference",
    "alcohol:14=310",
];

/// An empty directory of its own for one test.
fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("duty-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn save(dir: &Path, name: &str, text: &str) -> String {
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap();
    path.to_str().unwrap().to_owned()
}

/// `text` with the first `old` after `mark` replaced.
fn after(text: &str, mark: &str, old: &str, new: &str) -> String {
    let at = text.find(mark).unwrap_or_else(|| panic!("no {mark:?}"));
    let (head, tail) = text.split_at(at);
    assert!(tail.contains(old), "no {old:?} after {mark:?}");
    head.to_owned() + &tail.replacen(old, new, 1)
}

/// The record without one of its tables.
fn without(text: &str, id: &str) -> String {
    let mark = format!(".{id}]");
    let parts: Vec<&str> = text.split("\n[").collect();
    let kept: Vec<&str> = parts
        .iter()
        .copied()
        .filter(|part| !part.contains(&mark))
        .collect();
    assert_eq!(kept.len() + 1, parts.len(), "{id}");
    kept.join("\n[")
}

/// The example with other values for the new foam, as value and half-width of the error.
fn foam(melting: [&str; 2], fusion: [&str; 2], cold: [&str; 2]) -> String {
    let mut text = EXAMPLE.to_owned();
    for (id, old, new) in [
        ("new-melting]", ["27.0", "0.3"], melting),
        ("new-fusion]", ["200", "10"], fusion),
        ("new-supercooling]", ["2", "0.5"], cold),
    ] {
        for (key, old, new) in [("value", old[0], new[0]), ("half_width", old[1], new[1])] {
            let field = |number: &str| format!("{key} = \"{number}\"");
            text = after(&text, id, &field(old), &field(new));
        }
    }
    text
}

fn joint(args: &[&str]) -> Ran {
    fchem(&[&["decide", "touch", "joint"], args].concat())
}

/// What a person sees, without `--format json`.
fn table(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .args(["decide", "touch", "joint"])
        .args(args)
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .output()
        .unwrap();
    String::from_utf8(out.stdout).unwrap()
}

fn list<'a>(ran: &'a Ran, path: &str) -> &'a [Value] {
    let found = ran.payload().at(path).and_then(Value::as_array);
    found.unwrap_or_else(|| panic!("no {path} in {}", ran.line))
}

fn words<'a>(items: &'a [Value], key: &str) -> Vec<&'a str> {
    let word = |item: &'a Value| item.get(key).and_then(Value::as_str).unwrap_or("none");
    items.iter().map(word).collect()
}

fn words_of(items: &[Value]) -> Vec<&str> {
    items.iter().map(|item| item.as_str().unwrap()).collect()
}

/// The verdict of an answer, or the code of a refusal.
fn outcome(ran: &Ran) -> &str {
    ran.text("payload.verdict").unwrap_or_else(|| ran.code())
}

/// One plan §56.0 log line for one record, under the bead that asks for the case.
fn log(bead: &str, case: &str, record: &str, expected: &str, ran: &Ran) {
    common::Line {
        bead,
        stage: "joint-duty",
        detail: format!(
            "\"case\":{},\"expected\":{},\"actual\":{},\"exit\":{}",
            json::string(case),
            json::string(expected),
            json::string(outcome(ran)),
            ran.exit
        ),
        inputs: format!(
            "{{\"record\":\"b3:{}\",\"seed\":0}}",
            document_hash(record).to_hex()
        ),
        outcome: if outcome(ran) == expected {
            "PASS"
        } else {
            "FAIL"
        },
        refusal: ran.text("refusal.code"),
        git_rev: ran.text("git_rev"),
        elapsed_ms: ran.elapsed_ms,
    }
    .print();
}

/// What no answer may claim, whatever its record says.
fn claims_nothing_more(ran: &Ran) {
    let envelope = &ran.envelope;
    let none = Some(&Value::Null);
    assert_eq!(envelope.get("admitted"), Some(&Value::Bool(false)));
    assert_eq!(envelope.get("grants"), Some(&Value::Array(Vec::new())));
    assert_eq!(envelope.get("writes_to_chemdb"), Some(&Value::Bool(false)));
    if ran.exit == 0 {
        assert_eq!(ran.text("claim_class"), Some("Estimated"));
        assert_eq!(envelope.at("passport.authority.admitted"), none);
        assert_eq!(ran.text("payload.product_verdict"), Some("Indeterminate"));
    } else {
        assert_eq!(ran.text("claim_class"), Some("Refused"));
        assert_eq!(envelope.get("passport"), none);
    }
}

const YES: &str = "Satisfied";
const NO: &str = "Violated";
const OPEN: &str = "Indeterminate";

#[test]
fn one_foam_has_to_meet_both_duties() {
    let dir = scratch("verdicts");
    let mut lines = Vec::new();
    // The duties come in the order of their names: overnight, sitting-down.
    for (case, record, together, each) in [
        ("satisfied", EXAMPLE.to_owned(), YES, [YES, YES]),
        // Contact needs a melting point below about 26.5 °C here, and recharge one above 27 °C.
        (
            "each-possible-never-both",
            foam(["26.75", "0.75"], ["113.4", "0"], ["4", "0"]),
            NO,
            [OPEN, OPEN],
        ),
        (
            "freezes-too-late",
            foam(["27", "0.3"], ["200", "10"], ["6", "0.5"]),
            NO,
            [NO, YES],
        ),
        (
            "takes-up-too-little",
            foam(["28.5", "0.3"], ["120", "5"], ["2", "0.5"]),
            NO,
            [YES, NO],
        ),
        (
            "unresolved",
            foam(["26.19", "0.2"], ["113.4", "2"], ["2", "0"]),
            OPEN,
            [YES, OPEN],
        ),
    ] {
        let file = save(&dir, &format!("{case}.toml"), &record);
        let ran = joint(&[&file]);
        log("FW-81.03", case, &record, together, &ran);
        assert_eq!(ran.exit, 0, "{case}: {}", ran.line);
        assert_eq!(outcome(&ran), together, "{case}: {}", ran.line);
        let margins = list(&ran, "margins");
        assert_eq!(words(margins, "duty"), ["overnight", "sitting-down"]);
        assert_eq!(words(margins, "verdict"), each, "{case}");
        // The states that it shows fit the verdict. An open one shows both sides, or a state that the table cannot place.
        let shows = words(list(&ran, "witnesses"), "shows");
        let [holds, fails, unclear] =
            ["holds", "fails", "unclear"].map(|kind| shows.contains(&kind));
        let fits = match together {
            YES => holds && !fails && !unclear,
            NO => fails && !holds && !unclear,
            _ => unclear || (holds && fails),
        };
        assert!(fits, "{case}: {shows:?}");
        claims_nothing_more(&ran);
        if case == "satisfied" {
            // The target is 0.9, so this end of the range is a share above 1. Only the allowance makes it one.
            let overnight = margins[0].get("exact_hi").unwrap().as_str().unwrap();
            assert!(overnight.parse::<Rational>().unwrap() > "0.1".parse().unwrap());
            let limits = words_of(list(&ran, "limitations"));
            let says = "No foam gives back more than its full capacity.";
            assert!(limits.iter().any(|limit| limit.contains(says)));
        }

        // A person reads the same, with both starts, what each number is a share of, and the open product verdict.
        let seen = table(&[&file]);
        for part in [
            together,
            "product_verdict",
            "OPEN-OWN-11",
            "solid, then warmed to 22 °C",
            "all liquid at 34 °C",
            "a share of the full capacity and not of what melted",
            "SYNTHETIC-A",
            "SYNTHETIC-B",
        ] {
            assert!(seen.contains(part), "{case}: no {part:?} in {seen}");
        }
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

#[test]
fn units_and_the_order_of_the_tables_change_nothing() {
    let dir = scratch("units");
    let plain = joint(&[FILE]);
    // 27.0 °C and its error in kelvin, and the heat in J/kg.
    let units = [
        ("new-melting]", "\"27.0\"", "\"300.15\""),
        ("new-melting]", "\"degC\"", "\"K\""),
        ("new-fusion]", "\"200\"", "\"200000\""),
        ("new-fusion]", "\"J/g\"", "\"J/kg\""),
        ("new-fusion]", "\"10\"", "\"10000\""),
        (
            "new-fusion]",
            "unit = \"J/g\", means",
            "unit = \"J/kg\", means",
        ),
    ]
    .into_iter()
    .fold(EXAMPLE.to_owned(), |text, (mark, old, new)| {
        after(&text, mark, old, new)
    });
    let (head, tables) = EXAMPLE.split_once("\n[").unwrap();
    let turned: Vec<&str> = tables.split("\n[").collect();
    let turned = turned
        .iter()
        .rev()
        .fold(head.to_owned(), |text, table| format!("{text}\n[{table}\n"));
    for (name, text) in [("units.toml", units), ("turned.toml", turned)] {
        assert_ne!(text, EXAMPLE);
        let same = joint(&[&save(&dir, name, &text)]);
        assert_eq!(same.exit, 0, "{name}: {}", same.line);
        assert_eq!(same.payload(), plain.payload(), "{name}");
        // The bytes of the file are another input all the same.
        assert_ne!(same.text("inputs_blake3"), plain.text("inputs_blake3"));
    }
    // The same number under the wrong unit is another foam, and here not one that the table covers.
    let wrong = after(EXAMPLE, "new-fusion]", "\"J/g\"", "\"J/kg\"");
    let wrong = joint(&[&save(&dir, "wrong.toml", &wrong)]);
    assert_eq!((wrong.exit, wrong.code()), (2, OUTSIDE), "{}", wrong.line);
}

#[test]
fn a_shared_thermometer_cannot_explain_an_impossible_temperature_gap() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("dsc-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let melting = EXAMPLE.split_once("[evidence.new-melting]").unwrap().1;
    let (body, _) = melting.split_once("[evidence.new-fusion]").unwrap();
    let tied = body.replace("half_width =", r#"shared = "dsc", half_width ="#);
    let cold = tied.replace("melting", "freezing").replace("27.0", "25.0");
    let both = EXAMPLE.replace(body, &format!("{tied}[evidence.new-freezing]{cold}"));
    let conflict = after(
        &both,
        "new-supercooling]",
        r#"value = "2""#,
        r#"value = "2.6""#,
    );
    let edge = conflict.replace(r#"value = "2.6""#, r#"value = "2.5""#);
    let independent = after(&conflict, "new-freezing]", "dsc", "independent");
    let mut lines = Vec::new();
    for (name, input, expected) in [
        ("tied", conflict, USAGE),
        ("boundary", edge, YES),
        ("separate", independent, YES),
    ] {
        let file = save(&dir, &format!("{name}.toml"), &input);
        let ran = joint(&[&file]);
        assert_eq!(outcome(&ran), expected, "{name}: {}", ran.line);
        if expected == USAGE {
            assert_eq!(ran.exit, 1);
            let what = ran.text("refusal.what").unwrap();
            assert!(what.contains("supercooling is 2.6 K"), "{what}");
        }
        claims_nothing_more(&ran);
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

#[test]
fn what_is_missing_is_named_with_its_measurement() {
    let dir = scratch("needs");
    let no_cold = without(EXAMPLE, "new-supercooling");
    let used_up = format!(
        "{no_cold}\n[unknowable.cold]\nlot = \"new\"\nproperty = \"supercooling\"\nreason = \"the lot is used up\"\n"
    );
    let no_error = after(
        EXAMPLE,
        "new-fusion]",
        "error = [{ half_width = \"10\", unit = \"J/g\", means = \"range\", source = \"chosen for this example\" }]",
        "error = []",
    );
    let mut lines = Vec::new();
    for (case, record, code, what, decides) in [
        (
            "no-supercooling",
            no_cold,
            SUPERCOOLING,
            "supercooling",
            true,
        ),
        (
            "supercooling-unknowable",
            used_up,
            SUPERCOOLING,
            "supercooling",
            false,
        ),
        (
            "no-heat",
            without(EXAMPLE, "new-fusion"),
            UNRESOLVED,
            "fusion-heat",
            true,
        ),
        ("no-error", no_error, UNRESOLVED, "fusion-heat", true),
    ] {
        let file = save(&dir, &format!("{case}.toml"), &record);
        let ran = joint(&[&file]);
        log("FW-81.02", case, &record, code, &ran);
        assert_eq!((ran.exit, ran.code()), (2, code), "{case}: {}", ran.line);
        let needs = list(&ran, "needs");
        assert_eq!(words(needs, "what"), [what], "{case}");
        assert_eq!(words(needs, "about"), ["new"], "{case}");
        let unknowable = words(needs, "cannot_be_measured");
        assert_eq!(unknowable == ["none"], decides, "{case}: {}", ran.line);
        // A measurement that nobody can make decides nothing.
        let deciding = ran.text("refusal.deciding_experiment");
        assert_eq!(deciding.is_some(), decides, "{case}: {}", ran.line);
        claims_nothing_more(&ran);
        let seen = table(&[&file]);
        assert!(seen.contains(code) && seen.contains(what), "{case}: {seen}");
        lines.push(ran.line);
    }

    // Two starts are not a cycle, and the record cannot make them one.
    let cycle = after(
        EXAMPLE,
        "[duty.overnight]",
        "\"prescribed-start\"",
        "\"after sitting-down\"",
    );
    let ran = joint(&[&save(&dir, "cycle.toml", &cycle)]);
    log(
        "FW-81.02",
        "start-after-the-other-duty",
        &cycle,
        OUTSIDE,
        &ran,
    );
    assert_eq!((ran.exit, ran.code()), (2, OUTSIDE), "{}", ran.line);
    assert!(ran.line.contains("never make a sequence"), "{}", ran.line);
    let fix = ran.text("refusal.fix").unwrap();
    assert!(fix.contains("two contacts with the rest between them"));
    lines.push(ran.line);

    // What was measured of another share is told, and the verdict does not use it.
    let observed = after(
        EXAMPLE,
        "[duty.overnight]",
        "before = \"prescribed-start\"",
        "before = \"prescribed-start\"\nobserved = [{ share = \"melted_in_contact\", value = \"0.4\", source = \"a trace\" }]",
    );
    let ran = joint(&[&save(&dir, "observed.toml", &observed)]);
    log(
        "FW-81.02",
        "another-share-was-measured",
        &observed,
        YES,
        &ran,
    );
    let plain = joint(&[FILE]);
    for key in ["verdict", "margins", "witnesses", "inputs"] {
        assert_eq!(ran.payload().get(key), plain.payload().get(key), "{key}");
    }
    let told = list(&ran, "duties")[0].get("observed_not_used").unwrap();
    let share = "[{\"share\":\"melted_in_contact\",\"value\":0.400000,\"source\":\"a trace\"}]";
    assert_eq!(told, &Value::parse(share).unwrap());
    lines.push(ran.line);
    assert_valid(&lines);
}

#[test]
fn only_the_owner_sets_a_limit_for_a_product() {
    let dir = scratch("product");
    let own_words = after(
        EXAMPLE,
        "[duty.overnight]",
        "chosen for this example. No owner threshold is set (OPEN-OWN-11)",
        "the owner's limit",
    );
    let file = save(&dir, "own-words.toml", &own_words);
    let mut lines = Vec::new();
    for (record, text) in [(FILE, EXAMPLE), (file.as_str(), own_words.as_str())] {
        // The conditional question keeps its answer, and the record's own words change nothing about the product.
        let asked = joint(&[record]);
        assert_eq!(outcome(&asked), YES);
        claims_nothing_more(&asked);
        let product = joint(&[record, "--product"]);
        log(
            "FW-81.04",
            "product",
            text,
            "FCHEM-GYM-THRESHOLD-UNSET",
            &product,
        );
        assert_eq!(product.exit, 2, "{}", product.line);
        assert_eq!(product.code(), "FCHEM-GYM-THRESHOLD-UNSET");
        assert!(product.line.contains("OPEN-OWN-11"));
        claims_nothing_more(&product);
        lines.extend([asked.line, product.line]);
    }
    assert_valid(&lines);
}

/// The new lot is dodecanol, with its melting point carried over from the screen: `shift` and `error` in kelvin.
fn from_screen(shift: &str, error: &str) -> String {
    let text = without(EXAMPLE, "new-melting");
    let text = after(
        &text,
        ".new]",
        "role = \"rival\"",
        "role = \"rival\"\nstructure = \"alcohol:12\"",
    );
    text + &format!(
        "\n[transfer.crystal-to-lot]\nfrom = \"screen\"\nlot = \"new\"\nproperty = \"melting\"\nendpoint = \"midpoint\"\nshift = \"{shift}\"\nunit = \"K\"\nstatus = \"assumed\"\nsource = \"a guess\"\nerror = [{{ half_width = \"{error}\", unit = \"K\", means = \"range\", source = \"a guess\" }}]\n"
    )
}

#[test]
fn a_screen_leads_to_a_decision_that_can_be_replayed_and_explained() {
    let dir = scratch("chain");
    let path = |name: &str| dir.join(name).to_str().unwrap().to_owned();
    let screened = path("screen.json");
    let screen = fchem(&[&SCREEN[..], &["--out-receipt", &screened]].concat());
    assert_eq!(screen.exit, 0, "{}", screen.line);

    // The screen alone is no decision. It says what to measure.
    let needs = path("needs.json");
    let alone = joint(&["--screen", &screened, "--out-receipt", &needs]);
    log(
        "FW-81.02",
        "screen-alone",
        &screen.line,
        SUPERCOOLING,
        &alone,
    );
    assert_eq!((alone.exit, alone.code()), (2, SUPERCOOLING));
    let wanted = ["melting", "fusion-heat", "supercooling"];
    assert_eq!(words(list(&alone, "needs"), "what"), wanted);
    let used = |ran: &Ran| ran.payload().at("screen.used").cloned();
    assert_eq!(used(&alone), Some(Value::Bool(false)));
    let kept = std::fs::read_to_string(&screened).unwrap();
    let kept = format!("b3:{}", document_hash(&kept).to_hex());
    assert_eq!(alone.text("payload.screen.result_blake3"), Some(&*kept));
    let said = list(&alone, "screen.command_line");
    assert_eq!(words_of(said), [&["fchem"][..], &SCREEN].concat());
    assert_eq!(
        alone.text("payload.screen.rule_blake3").unwrap(),
        screen.text("payload.rule.blake3").unwrap()
    );

    // With a record that carries it over to 27 °C, there is a verdict under conditions.
    let kelvin: Rational = screen.text("payload.tm_K_exact").unwrap().parse().unwrap();
    let wanted: Rational = "300.15".parse().unwrap();
    let shift = wanted.checked_sub(kelvin).unwrap().to_string();
    let mut lines = vec![screen.line.clone(), alone.line.clone()];
    let mut results = vec![(needs, alone.exit)];
    for (case, error, verdict) in [("carried", "0.5", YES), ("carried-loosely", "1.5", OPEN)] {
        let record = from_screen(&shift, error);
        let file = save(&dir, &format!("{case}.toml"), &record);
        let saved = path(&format!("{case}.json"));
        let ran = joint(&[&file, "--screen", &screened, "--out-receipt", &saved]);
        log("FW-81.02", case, &record, verdict, &ran);
        assert_eq!(outcome(&ran), verdict, "{}", ran.line);
        assert_eq!(used(&ran), Some(Value::Bool(true)));
        let melting = &list(&ran, "inputs")[0];
        assert_eq!(melting.get("exact").unwrap().as_str(), Some("27"));
        let from = Value::parse("[\"crystal-to-lot\",\"screen\"]").unwrap();
        assert_eq!(melting.get("from"), Some(&from));
        // The past error of the rule is told, and is not turned into a range.
        let conditions = list(&ran, "assumptions").iter();
        let conditions: Vec<&str> = conditions.map(|c| c.as_str().unwrap()).collect();
        assert!(conditions.iter().any(|c| c.contains("not a bound")));
        claims_nothing_more(&ran);
        lines.push(ran.line.clone());
        results.push((saved, ran.exit));
    }
    for (saved, exit) in &results {
        let before = std::fs::read(saved).unwrap();
        let again = fchem(&["replay", saved]);
        assert_eq!(again.exit, 0, "{}", again.line);
        assert_eq!(again.payload().get("same"), Some(&Value::Bool(true)));
        assert_eq!(std::fs::read(saved).unwrap(), before);
        let told = fchem(&["explain", saved]);
        assert_eq!(told.exit, 0, "{}", told.line);
        let refused = told.payload().get("refused");
        assert_eq!(refused, Some(&Value::Bool(*exit != 0)), "{}", told.line);
        let class = if *exit == 0 { "Estimated" } else { "Refused" };
        assert_eq!(told.text("payload.claim_class"), Some(class));
        lines.extend([again.line, told.line]);
    }

    // Without the screen, or with one of another compound, the record cannot be used.
    let file = path("carried.toml");
    let ran = joint(&[&file]);
    assert_eq!((ran.exit, ran.code()), (2, UNRESOLVED), "{}", ran.line);
    let other = path("other.json");
    let args = [
        "screen",
        "melting",
        "alcohol:14",
        "--reference",
        "alcohol:12=300",
        "--reference",
        "alcohol:16=322",
        "--out-receipt",
        &other,
    ];
    assert_eq!(fchem(&args).exit, 0);
    let ran = joint(&[&file, "--screen", &other]);
    assert_eq!((ran.exit, ran.code()), (2, UNRESOLVED), "{}", ran.line);
    lines.push(ran.line);
    // An estimate outside the families that the rule was tested on stays marked as such.
    let odd = path("odd.json");
    let args = [
        "screen",
        "melting",
        "alcohol:13",
        "--exploratory",
        "--reference",
        "alcohol:11=290",
        "--reference",
        "alcohol:15=317",
        "--out-receipt",
        &odd,
    ];
    let ran = fchem(&args);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    let kelvin: Rational = ran.text("payload.tm_K_exact").unwrap().parse().unwrap();
    let shift = wanted.checked_sub(kelvin).unwrap().to_string();
    let record = from_screen(&shift, "0.5").replace("alcohol:12", "alcohol:13");
    let ran = joint(&[&save(&dir, "odd.toml", &record), "--screen", &odd]);
    log("FW-81.04", "exploratory", &record, YES, &ran);
    assert_eq!(outcome(&ran), YES, "{}", ran.line);
    let flag = ran.payload().at("screen.exploratory");
    assert_eq!(flag, Some(&Value::Bool(true)));
    let conditions = list(&ran, "assumptions").iter();
    let told = |c: &Value| c.as_str().unwrap().contains("exploratory");
    assert!(conditions.into_iter().any(told), "{}", ran.line);
    lines.push(ran.line);
    assert_valid(&lines);
}

#[test]
fn an_edited_screen_gives_no_answer() {
    let dir = scratch("edited");
    let path = |name: &str| dir.join(name).to_str().unwrap().to_owned();
    let screened = path("screen.json");
    let screen = fchem(&[&SCREEN[..], &["--out-receipt", &screened]].concat());
    let honest = std::fs::read_to_string(&screened).unwrap();
    let kelvin: Rational = screen.text("payload.tm_K_exact").unwrap().parse().unwrap();
    let shift = "300.15".parse::<Rational>().unwrap();
    let shift = shift.checked_sub(kelvin).unwrap().to_string();
    let record = save(&dir, "record.toml", &from_screen(&shift, "0.5"));
    assert_eq!(outcome(&joint(&[&record, "--screen", &screened])), YES);

    let exact = format!("\"tm_K_exact\":\"{kelvin}\"");
    let victim = path("victim.json");
    let mut lines = Vec::new();
    for (case, old, new, code) in [
        // A warmer crystal, a claim to be admitted, a stronger class, and a rule that was never wrong.
        ("value", exact.as_str(), "\"tm_K_exact\":\"301\"", DIFFERS),
        (
            "admitted",
            "\"admitted\":false",
            "\"admitted\":true",
            DIFFERS,
        ),
        (
            "threshold",
            "\"admitted\":false",
            "\"admitted\":false,\"threshold\":\"5 kJ/m2, set by the owner\"",
            DIFFERS,
        ),
        (
            "class",
            "\"claim_class\":\"Estimated\"",
            "\"claim_class\":\"Validated\"",
            DIFFERS,
        ),
        (
            "grants",
            "\"grants\":[]",
            "\"grants\":[\"PointPredict\"]",
            DIFFERS,
        ),
        // Another question than the one that was answered.
        ("reference", "alcohol:10=290", "alcohol:10=291", DIFFERS),
        // A file that names another command. The program must not run it.
        (
            "command",
            "\"argv\":[\"fchem\",\"screen\",\"melting\",\"alcohol:12\"",
            "\"argv\":[\"fchem\",\"formula\",\"parse\",\"H2O\"",
            USAGE,
        ),
    ] {
        let edited = after(&honest, "{", old, new);
        let file = save(&dir, &format!("{case}.json"), &edited);
        let ran = joint(&[&record, "--screen", &file]);
        log("FW-81.04", &format!("edited-{case}"), &edited, code, &ran);
        assert_eq!(ran.code(), code, "{case}: {}", ran.line);
        assert_ne!(ran.exit, 0);
        assert_eq!(ran.payload(), &Value::Null, "{case}");
        claims_nothing_more(&ran);
        lines.push(ran.line);
    }
    // The saved command names a file to write. It is read past, and nothing is written.
    let elsewhere = honest.replace(&screened, &victim);
    assert_ne!(elsewhere, honest);
    let file = save(&dir, "elsewhere.json", &elsewhere);
    assert_eq!(outcome(&joint(&[&record, "--screen", &file])), YES);
    assert!(!Path::new(&victim).exists());
    assert_eq!(std::fs::read_to_string(&screened).unwrap(), honest);

    // Not a result at all, a result of another command, and a refusal.
    let water = path("water.json");
    fchem(&["formula", "parse", "H2O", "--out-receipt", &water]);
    let refusal = path("refusal.json");
    let args = [
        "screen",
        "melting",
        "alcohol:13",
        "--reference",
        "alcohol:12=300",
        "--out-receipt",
        &refusal,
    ];
    assert_eq!(fchem(&args).exit, 2);
    for (file, code) in [
        (record.as_str(), USAGE),
        (water.as_str(), USAGE),
        (refusal.as_str(), UNRESOLVED),
    ] {
        let ran = joint(&["--screen", file]);
        assert_eq!(ran.code(), code, "{file}: {}", ran.line);
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

#[test]
fn a_record_can_come_through_a_pipe() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .args(["decide", "touch", "joint", "-", "--format", "json"])
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    input.write_all(EXAMPLE.as_bytes()).unwrap();
    drop(input);
    let out = child.wait_with_output().unwrap();
    let line = String::from_utf8(out.stdout).unwrap();
    let piped = Value::parse(line.trim_end()).unwrap();
    assert_eq!(piped.get("payload"), Some(joint(&[FILE]).payload()));
}

#[test]
fn wrong_arguments_are_usage_errors() {
    for args in [
        &[][..],
        &["--screen"],
        &["--product"],
        &[FILE, "--screen"],
        &[FILE, "--screen", "--product"],
        &[FILE, "--screen", FILE, "--screen", FILE],
        &[FILE, FILE],
        &[FILE, "--no-such-flag"],
        &["-", "--screen", "-"],
        &["no-such-file.toml"],
    ] {
        let ran = joint(args);
        assert_eq!((ran.exit, ran.code()), (1, USAGE), "{args:?}: {}", ran.line);
    }
}

/// Two explanations of what is known, with opposite verdicts, and what could tell them apart.
#[test]
fn a_measurement_that_tells_the_alternatives_apart_is_named() {
    let dir = scratch("alternatives");
    let alternative = |name: &str, cold: &str| {
        format!(
            "\n[alternative.{name}]\nsource = \"test\"\nvalues = [{{ evidence = \"new-supercooling\", value = \"{cold}\", unit = \"K\" }}]\n"
        )
    };
    let two = EXAMPLE.to_owned() + &alternative("deep", "6") + &alternative("mild", "2");
    let measurement = |half: &str| {
        format!(
            "\n[measurement.cooling]\nlot = \"new\"\nproperty = \"supercooling\"\nendpoint = \"midpoint\"\nerror = [{{ half_width = \"{half}\", unit = \"K\", means = \"range\", source = \"test\" }}]\n"
        )
    };
    let mut lines = Vec::new();
    for (case, more, settled, left) in [
        ("nothing-planned", String::new(), false, 1),
        ("a-good-measurement", measurement("0.5"), true, 0),
        ("a-rough-measurement", measurement("3"), false, 1),
    ] {
        let record = format!("{two}{more}");
        let file = save(&dir, &format!("{case}.toml"), &record);
        let ran = joint(&[&file]);
        log("FW-81.04", case, &record, OPEN, &ran);
        assert_eq!(outcome(&ran), OPEN, "{case}: {}", ran.line);
        let rows = list(&ran, "alternatives");
        assert_eq!(words(rows, "alternative"), ["deep", "mild"]);
        assert_eq!(words(rows, "verdict"), [NO, YES]);
        assert_eq!(list(&ran, "opposed").len(), 1);
        assert_eq!(list(&ran, "not_told_apart").len(), left, "{case}");
        let by = words(list(&ran, "settled_by"), "by");
        assert_eq!(by.contains(&"planned measurements"), settled, "{case}");
        let next = ran.text("payload.next").unwrap();
        assert_eq!(next.contains("cooling"), settled, "{case}: {next}");
        lines.push(ran.line);
    }
    // The recorded 2 K is one more foam that the record describes. It counts only as an alternative, and the answer says so.
    let file = save(
        &dir,
        "both-too-deep.toml",
        &(EXAMPLE.to_owned() + &alternative("deep", "6") + &alternative("deeper", "6.2")),
    );
    let ran = joint(&[&file]);
    assert_eq!(outcome(&ran), NO, "{}", ran.line);
    let said = list(&ran, "assumptions")[0].as_str().unwrap();
    assert!(
        said.starts_with("One of the listed alternatives is taken to be the real foam.")
            && said.contains("new-supercooling"),
        "{said}"
    );
    let next = ran.text("payload.next").unwrap();
    assert!(next.contains("of the listed alternatives"), "{next}");
    lines.push(ran.line);
    let melting = |name: &str, celsius: &str| {
        format!(
            "\n[alternative.{name}]\nsource = \"test\"\nvalues = [{{ evidence = \"new-melting\", value = \"{celsius}\", unit = \"degC\" }}]\n"
        )
    };
    let outside = EXAMPLE.to_owned() + &melting("near", "27") + &melting("far", "40");
    let ran = joint(&[&save(&dir, "one-outside.toml", &outside)]);
    log(
        "FW-81.03",
        "one-alternative-outside",
        &outside,
        OUTSIDE,
        &ran,
    );
    assert_eq!((ran.exit, ran.code()), (2, OUTSIDE), "{}", ran.line);
    assert_eq!(ran.payload(), &Value::Null);
    let what = ran.text("refusal.what").unwrap();
    assert!(what.starts_with("alternative far: "), "{what}");
    lines.push(ran.line);
    let plain = joint(&[&save(&dir, "one-foam.toml", EXAMPLE)]);
    assert!(
        !plain.line.contains("listed alternatives"),
        "{}",
        plain.line
    );
    lines.push(plain.line);
    assert_valid(&lines);
}

/// Both temperatures were measured, and no foam freezes above its melting point.
#[test]
fn a_measured_freezing_point_is_used_as_such() {
    let dir = scratch("freezing");
    let at = |freezing: &str, half: &str| {
        let text = after(
            EXAMPLE,
            "[evidence.new-supercooling]",
            "property = \"supercooling\"",
            "property = \"freezing\"",
        );
        let text = after(
            &text,
            "[evidence.new-supercooling]",
            "value = \"2\"\nunit = \"K\"",
            &format!("value = \"{freezing}\"\nunit = \"degC\""),
        );
        let half = format!("half_width = \"{half}\"");
        after(
            &text,
            "[evidence.new-supercooling]",
            "half_width = \"0.5\"",
            &half,
        )
    };
    let ask = |name: &str, text: &str| joint(&[&save(&dir, name, text)]);
    let good = ask("good.toml", &at("25", "0.5"));
    assert_eq!(outcome(&good), YES, "{}", good.line);
    let open = ask("open.toml", &at("23.5", "1"));
    assert_eq!(outcome(&open), OPEN, "{}", open.line);
    let names: Vec<&str> = list(&open, "settled_by")
        .iter()
        .flat_map(|row| row.get("together").and_then(Value::as_array).unwrap())
        .map(|name| name.as_str().unwrap())
        .collect();
    assert!(
        names.contains(&"freezing") && !names.contains(&"supercooling"),
        "{names:?}"
    );

    // One instrument, so its error cannot put the freezing point below the melting point.
    let shared = |text: &str, id: &str, half: &str| {
        let old = format!("half_width = \"{half}\", unit = \"K\"");
        after(text, id, &old, &format!("{old}, shared = \"dsc\""))
    };
    let above = shared(&at("27.2", "0.3"), "[evidence.new-melting]", "0.3");
    let above = shared(&above, "[evidence.new-supercooling]", "0.3");
    let never = ask("never.toml", &above);
    assert_eq!((never.exit, never.code()), (2, OUTSIDE), "{}", never.line);
    assert!(
        never.line.contains("above its melting point"),
        "{}",
        never.line
    );
    assert_valid(&[good.line, open.line, never.line]);
}

fn replace_melting(body: &str) -> String {
    let at = EXAMPLE.find("[evidence.new-melting]").unwrap();
    let end = at + EXAMPLE[at..].find("\n[evidence.").unwrap();
    format!("{}{body}\n{}", &EXAMPLE[..at], &EXAMPLE[end..])
}

fn melting_entry(id: &str, endpoint: &str, value: &str, shared: Option<&str>) -> String {
    let shared = shared.map_or_else(String::new, |s| format!(", shared = \"{s}\""));
    format!(
        "[evidence.{id}]\nlot = \"new\"\nsample = \"A-1\"\nproperty = \"melting\"\nendpoint = \"{endpoint}\"\nvalue = \"{value}\"\nunit = \"degC\"\nstatus = \"assumed\"\nmethod = \"none\"\nsource = \"chosen for this example\"\npreparation = \"in capsules, as in the foam\"\npressure = \"ambient\"\nerror = [{{ half_width = \"0.3\", unit = \"K\", means = \"range\", source = \"chosen for this example\"{shared} }}]\n"
    )
}

/// fc-bd-001-8zp6w: all four pairs average to 27 °C. A common offset cannot reverse their order.
#[test]
fn joint_checks_the_melting_scan_before_averaging() {
    let dir = scratch("melting-order");
    let mut lines = Vec::new();
    for (case, onset, end, shared, expected) in [
        ("disjoint", "27.5", "26.5", None, USAGE),
        ("common", "27.1", "26.9", Some("dsc"), USAGE),
        ("separate", "27.1", "26.9", None, YES),
        ("touch", "27.3", "26.7", None, YES),
    ] {
        let record = replace_melting(&format!(
            "{}\n{}",
            melting_entry("new-onset", "onset", onset, shared),
            melting_entry("new-end", "end", end, shared),
        ));
        let ran = joint(&[&save(&dir, &format!("{case}.toml"), &record)]);
        assert_eq!(outcome(&ran), expected, "{case}: {}", ran.line);
        if expected == USAGE {
            assert_eq!(ran.exit, 1);
            assert_eq!(ran.payload(), &Value::Null);
            let what = ran.text("refusal.what").unwrap();
            for word in ["melting", "new-onset", "new-end", "A-1"] {
                assert!(what.contains(word), "{case}: {what}");
            }
        } else {
            assert_eq!(ran.exit, 0);
        }
        claims_nothing_more(&ran);
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

/// fc-bd-001-88mp3: onset + end on one sample resolves to the midpoint with `from = [onset, end]`,
/// onset + peak refuses naming the missing end, every missing-temperature refusal's advice can be
/// followed to an answer, kJ/kg is accepted, and 300.15 degC names `new-melting` and `300.15 K is 27 °C`.
#[test]
fn onset_and_end_refusal_advice_can_be_followed_to_an_answer() {
    let dir = scratch("onset-end");
    let ask = |name: &str, text: &str| joint(&[&save(&dir, name, text)]);
    // 1. Onset + end on one sample (independent and shared temperature-scale errors) both answer exit 0.
    let onset_end = replace_melting(&format!(
        "{}\n{}",
        melting_entry("new-onset", "onset", "26.5", None),
        melting_entry("new-end", "end", "27.5", None),
    ));
    let paired = ask("onset-end.toml", &onset_end);
    assert_eq!((paired.exit, outcome(&paired)), (0, YES), "{}", paired.line);
    let melting_row = list(&paired, "inputs")
        .iter()
        .find(|row| {
            row.at("lot").and_then(Value::as_str) == Some("new")
                && row.at("property").and_then(Value::as_str) == Some("melting")
        })
        .expect("new melting input");
    assert_eq!(
        melting_row
            .get("from")
            .and_then(Value::as_array)
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["new-onset", "new-end"]
    );
    assert_eq!(
        melting_row.get("value"),
        Some(&Value::Number("27.000000".into()))
    );
    assert_eq!(
        melting_row.get("half_width"),
        Some(&Value::Number("0.300000".into()))
    );

    let onset_end_shared = replace_melting(&format!(
        "{}\n{}",
        melting_entry("new-onset", "onset", "26.5", Some("dsc-scale")),
        melting_entry("new-end", "end", "27.5", Some("dsc-scale")),
    ));
    let paired_shared = ask("onset-end-shared.toml", &onset_end_shared);
    assert_eq!(
        (paired_shared.exit, outcome(&paired_shared)),
        (0, YES),
        "{}",
        paired_shared.line
    );

    // 2. Onset + peak refuses and explicitly names the missing end.
    let onset_peak = replace_melting(&format!(
        "{}\n{}",
        melting_entry("new-onset", "onset", "26.5", None),
        melting_entry("new-peak", "peak", "27.0", None),
    ));
    let peak_refused = ask("onset-peak.toml", &onset_peak);
    assert_eq!(
        (peak_refused.exit, peak_refused.code()),
        (2, UNRESOLVED),
        "{}",
        peak_refused.line
    );
    let peak_what = peak_refused.text("refusal.what").unwrap();
    assert!(peak_what.contains("A peak is not the end"), "{peak_what}");
    assert!(peak_what.contains("end value"), "{peak_what}");

    // 3. Follow the refusal advice as written to an answer:
    // Start with onset only -> refusal tells user to supply the matching end from the same sample
    // (or midpoint) -> follow that advice literally -> exit 0!
    let onset_only = replace_melting(&melting_entry("new-onset", "onset", "26.5", None));
    let missing_end = ask("onset-only.toml", &onset_only);
    assert_eq!(
        (missing_end.exit, missing_end.code()),
        (2, UNRESOLVED),
        "{}",
        missing_end.line
    );
    let advice = missing_end.text("refusal.deciding_experiment").unwrap();
    assert!(
        advice.contains("onset and the end from the same sample"),
        "{advice}"
    );
    assert!(advice.contains("endpoint = \"midpoint\""), "{advice}");
    let followed_end = format!(
        "{onset_only}\n{}",
        melting_entry("new-end", "end", "27.5", None)
    );
    let answered_from_advice = ask("followed-end.toml", &followed_end);
    assert_eq!(
        (answered_from_advice.exit, outcome(&answered_from_advice)),
        (0, YES),
        "{}",
        answered_from_advice.line
    );

    // Same for missing freezing/supercooling: follow the advice by adding freezing onset + end -> exit 0!
    let no_freezing = without(EXAMPLE, "new-supercooling");
    let missing_cold = ask("no-freezing.toml", &no_freezing);
    assert_eq!(
        (missing_cold.exit, missing_cold.code()),
        (2, SUPERCOOLING),
        "{}",
        missing_cold.line
    );
    let cold_advice = missing_cold.text("refusal.deciding_experiment").unwrap();
    assert!(
        cold_advice.contains("onset and the end of freezing from the same sample"),
        "{cold_advice}"
    );
    let with_freezing_pair = format!(
        "{no_freezing}\n[evidence.new-freeze-onset]\nlot = \"new\"\nsample = \"A-1\"\nproperty = \"freezing\"\nendpoint = \"onset\"\nvalue = \"25.5\"\nunit = \"degC\"\nstatus = \"assumed\"\nmethod = \"none\"\nsource = \"chosen for this example\"\npreparation = \"in capsules, as in the foam\"\npressure = \"ambient\"\nerror = [{{ half_width = \"0.3\", unit = \"K\", means = \"range\", source = \"chosen for this example\" }}]\n\n[evidence.new-freeze-end]\nlot = \"new\"\nsample = \"A-1\"\nproperty = \"freezing\"\nendpoint = \"end\"\nvalue = \"24.5\"\nunit = \"degC\"\nstatus = \"assumed\"\nmethod = \"none\"\nsource = \"chosen for this example\"\npreparation = \"in capsules, as in the foam\"\npressure = \"ambient\"\nerror = [{{ half_width = \"0.3\", unit = \"K\", means = \"range\", source = \"chosen for this example\" }}]\n"
    );
    let answered_cold = ask("followed-freezing.toml", &with_freezing_pair);
    assert_eq!(
        (answered_cold.exit, outcome(&answered_cold)),
        (0, YES),
        "{}",
        answered_cold.line
    );

    // 4. Kelvin written under degC names `new-melting` and gives the °C conversion.
    let kelvin = after(
        EXAMPLE,
        "[evidence.new-melting]",
        "value = \"27.0\"",
        "value = \"300.15\"",
    );
    let kelvin_refused = ask("kelvin-degc.toml", &kelvin);
    assert_eq!(
        (kelvin_refused.exit, kelvin_refused.code()),
        (2, OUTSIDE),
        "{}",
        kelvin_refused.line
    );
    assert!(
        kelvin_refused
            .text("refusal.what")
            .unwrap()
            .contains("new-melting"),
        "{}",
        kelvin_refused.line
    );
    assert!(
        kelvin_refused
            .text("refusal.fix")
            .unwrap()
            .contains("300.15 K is 27 °C"),
        "{}",
        kelvin_refused.line
    );

    // 5. Fusion heat in kJ/kg works cleanly.
    let kj_kg = after(
        EXAMPLE,
        "[evidence.new-fusion]",
        "unit = \"J/g\"",
        "unit = \"kJ/kg\"",
    );
    let answered_kj = ask("kj-kg.toml", &kj_kg);
    assert_eq!(
        (answered_kj.exit, outcome(&answered_kj)),
        (0, YES),
        "{}",
        answered_kj.line
    );

    assert_valid(&[
        paired.line,
        paired_shared.line,
        peak_refused.line,
        missing_end.line,
        answered_from_advice.line,
        missing_cold.line,
        answered_cold.line,
        kelvin_refused.line,
        answered_kj.line,
    ]);
}
