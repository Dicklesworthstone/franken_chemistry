//! Exercise the two-inspection option through native file capture, parsing and output.
//! Each pull is an analytic triangle from the synthetic example, never a measurement.

mod run;

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use fchem_cli::json::Value;
use run::{Ran, assert_valid, fchem, validate};

const FLAG: &str = "--shared-force-gain";
const SCHEDULE: &str = "FCHEM-DUR-PATH-LAW-UNDECLARED";
const USAGE: &str = "FCHEM-IO-SCHEMA-INVALID";
const FILES: [&str; 4] = [
    include_str!("../../fchem-durability/examples/inputs/tack-panel/panel.exposure"),
    include_str!("../../fchem-durability/examples/inputs/tack-panel/a-wet.tack"),
    include_str!("../../fchem-durability/examples/inputs/tack-panel/a-dry.tack"),
    include_str!("../../fchem-durability/examples/inputs/tack-panel/b-wet.tack"),
];

fn save(docs: &[String; 4]) -> [String; 4] {
    static SERIAL: AtomicUsize = AtomicUsize::new(0);
    let serial = SERIAL.fetch_add(1, Ordering::Relaxed);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("joint-{}-{now}-{serial}", std::process::id()));
    fs::create_dir_all(dir.parent().unwrap()).unwrap();
    fs::create_dir(&dir).unwrap();
    std::array::from_fn(|i| {
        let path = dir.join(["panel.exposure", "a-wet.tack", "a-dry.tack", "b-wet.tack"][i]);
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&path)
            .unwrap();
        file.write_all(docs[i].as_bytes()).unwrap();
        path.to_str().unwrap().to_owned()
    })
}

fn ask(paths: &[String; 4], options: &[&str]) -> Ran {
    let mut args = vec!["tack", "panel"];
    args.extend(paths.iter().map(String::as_str));
    args.extend_from_slice(options);
    fchem(&args)
}

fn joint(ran: &Ran) -> &Value {
    assert_eq!(ran.exit, 0, "after {} ms: {}", ran.elapsed_ms, ran.line);
    assert_eq!(ran.text("claim_class"), Some("NoClaim"));
    assert_eq!(ran.text("payload.product_verdict"), Some("Indeterminate"));
    ran.payload().get("joint").unwrap()
}

fn expect(value: &Value, key: &str, expected: &str) {
    assert_eq!(
        value.at(key),
        Some(&Value::parse(expected).unwrap()),
        "{key}: {value:?}"
    );
}

// Compare every byte except the two OS observations. Validate both full receipts separately.
fn repeatable(ran: &Ran) -> String {
    let mut line = ran.line.clone();
    for field in ["peak_rss_mib", "wall_ms"] {
        let observed = ran.envelope.at(&format!("budget_used.{field}")).unwrap();
        let key = format!("\"{field}\":");
        let reading = format!("{key}{}", observed.to_json());
        line = line.replacen(&reading, &format!("{key}0"), 1);
    }
    line
}

#[test]
fn one_gain_with_a_tie_and_a_missing_reading_decides_only_the_final_count() {
    let paths = save(&FILES.map(str::to_owned));
    let ordinary = ask(&paths, &[]);
    let ran = ask(&paths, &[FLAG]);
    let answer = joint(&ran);
    let repeat = ask(&paths, &[FLAG]);
    assert_eq!(joint(&repeat), answer);
    assert_eq!(repeatable(&repeat), repeatable(&ran));
    assert_ne!(ordinary.text("inputs_blake3"), ran.text("inputs_blake3"));
    assert!(ordinary.payload().get("joint").is_none());
    let mut prior = ran.payload().clone();
    let Value::Object(fields) = &mut prior else {
        panic!()
    };
    fields.retain(|(k, _)| k != "joint");
    assert_eq!(&prior, ordinary.payload());

    expect(answer, "order", r#"["ever","final","both"]"#);
    expect(answer, "force_gain", r#"["1","2"]"#);
    expect(answer, "triples", "[[1,0,0],[2,0,0],[2,1,0],[2,1,1]]");
    expect(
        answer,
        "by_gain",
        r#"[
        {"low":"1","high":"1","include_low":true,"include_high":true,"triples":[[1,0,0],[2,1,0]]},
        {"low":"1","high":"2","include_low":false,"include_high":true,"triples":[[2,0,0],[2,1,1]]}
    ]"#,
    );
    expect(
        answer,
        "questions",
        r#"[
        {"specimen":"B","checkpoint":"wet","action":"resolve gain",
         "if_clear":{"ever":[1,2],"final":[0,1],"both":[0,0]},
         "if_over":{"ever":[2,2],"final":[0,1],"both":[0,1]},"decides":[]},
        {"specimen":"B","checkpoint":"dry","action":"recover visit",
         "if_clear":{"ever":[1,2],"final":[0,0],"both":[0,0]},
         "if_over":{"ever":[2,2],"final":[1,1],"both":[0,1]},"decides":["final"]}
    ]"#,
    );
    let mut other_order = paths.clone();
    other_order.swap(1, 3);
    let reordered = ask(&other_order, &[FLAG]);
    assert_eq!(reordered.payload(), ran.payload());
    assert_eq!(
        reordered.text("passport.provenance"),
        ran.text("passport.provenance")
    );
    for position in 0..paths.len() {
        let mut argv: Vec<_> = other_order.iter().map(String::as_str).collect();
        argv.insert(position, FLAG);
        let moved = fchem(&[&["tack", "panel"][..], &argv].concat());
        assert_eq!(joint(&moved), answer);
        assert_eq!(moved.payload(), ran.payload());
        assert_eq!(
            moved.text("passport.provenance"),
            ran.text("passport.provenance")
        );
        assert_ne!(moved.text("inputs_blake3"), ran.text("inputs_blake3"));
        assert_valid(&[moved.line]);
    }

    let table = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .args(["tack", "panel", FLAG])
        .args(&paths)
        .args(["--format", "table"])
        .output()
        .unwrap();
    assert!(table.status.success());
    let shown = String::from_utf8(table.stdout).unwrap();
    for part in [
        "joint.order",
        "ever, final, both",
        "joint.triples",
        "2, 1, 1",
        "joint.questions",
        "recover visit",
        "resolve gain",
        "Indeterminate",
    ] {
        assert!(shown.contains(part), "{part}: {shown}");
    }
    for (key, wrong) in [
        (
            r#""order":["ever","final","both"]"#,
            r#""order":["final","ever","both"]"#,
        ),
        ("[1,0,0]", "[1,0]"),
        ("[2,1,1]", "[2,1,true]"),
        (r#""include_high":true"#, r#""include_high":false"#),
        (r#""action":"recover visit""#, r#""action":"estimate""#),
    ] {
        let altered = ran.line.replacen(key, wrong, 1);
        assert_ne!(altered, ran.line);
        assert!(validate(&[altered]).is_err(), "{key}");
    }
    assert_valid(&[ordinary.line, ran.line, repeat.line, reordered.line]);
}

#[test]
fn resolving_one_gain_moves_the_other_specimen_too() {
    let mut docs = FILES.map(str::to_owned);
    docs[1] = docs[1].replace("0.001,3", "0.001,2");
    let ran = ask(&save(&docs), &[FLAG]);
    let answer = joint(&ran);
    // The two wet visits have the same threshold. Counting one wet and neither dry is impossible.
    expect(answer, "triples", "[[0,0,0],[1,1,0],[2,0,0],[2,1,1]]");
    expect(answer, "questions.0.if_clear.ever", "[0,1]");
    expect(answer, "questions.0.if_over.ever", "[2,2]");
    expect(answer, "questions.1.if_over.ever", "[2,2]");
    assert_valid(&[ran.line]);
}

#[test]
fn each_exact_cut_is_clear_and_the_following_interior_is_over() {
    // Work is 10 J/m² per N at the peak of each triangular example.
    // At 30 J/m² the first ties at gain 1, the second at 3/2 and the third at 5/3.
    let mut docs = FILES.map(str::to_owned);
    docs[0] = docs[0].replace("threshold=20", "threshold=30");
    docs[2] = docs[2].replace("0.001,1", "0.001,2");
    docs[3] = docs[3].replace("0.001,2", "0.001,9/5");
    let ran = ask(&save(&docs), &[FLAG]);
    let answer = joint(&ran);
    expect(
        answer,
        "by_gain",
        r#"[
      {"low":"1","high":"1","include_low":true,"include_high":true,"triples":[[0,0,0],[1,1,0]]},
      {"low":"1","high":"3/2","include_low":false,"include_high":true,"triples":[[1,0,0],[2,1,0]]},
      {"low":"3/2","high":"5/3","include_low":false,"include_high":true,"triples":[[1,1,1],[2,2,1]]},
      {"low":"5/3","high":"2","include_low":false,"include_high":true,"triples":[[2,1,1],[2,2,2]]}
    ]"#,
    );
    let mut lines = Vec::new();
    for event in ["terminal", "persistent\ndwell_s=10"] {
        let mut peak = docs.clone();
        peak[0] = peak[0]
            .replace("event=first", &format!("event={event}"))
            .replace("probe_tack_work", "probe_tack_max_stress")
            .replace("threshold=30", "threshold=30000")
            .replace("unit=J/m2", "unit=Pa");
        let stress = ask(&save(&peak), &[FLAG]);
        assert_eq!(joint(&stress), answer);
        lines.push(stress.line);
    }
    lines.push(ran.line);
    assert_valid(&lines);
}

#[test]
fn zero_tension_and_point_gain_do_not_create_a_phantom_band() {
    let mut docs = FILES.map(|s| s.replace("force_gain=1,2", "force_gain=1,1"));
    docs[0] = docs[0].replace("threshold=20", "threshold=0");
    docs[2] = docs[2].replace("0.001,1", "0.001,0");
    let ran = ask(&save(&docs), &[FLAG]);
    expect(
        joint(&ran),
        "by_gain",
        r#"[{"low":"1","high":"1","include_low":true,"include_high":true,"triples":[[2,0,0],[2,1,1]]}]"#,
    );
    expect(joint(&ran), "questions.0.decides", r#"["final","both"]"#);
    assert_valid(&[ran.line]);
}

#[test]
fn the_extra_premise_cannot_silently_replace_the_calibrations_or_the_schedule() {
    let mut lines = Vec::new();
    for (i, before, after) in [
        (
            1,
            "synthetic shared force calibration",
            "another calibration",
        ),
        (2, "force_gain=1,2", "force_gain=1,3"),
        (3, "baseline_offset_n=0,0", "baseline_offset_n=0,1/10"),
        (1, "separation_gain=1,1", "separation_gain=1,2"),
        (
            2,
            "area_support_m2=0.0001,0.0001",
            "area_support_m2=0.0001,0.0002",
        ),
        (0, "horizon_s=20", "horizon_s=10"),
        (0, "event=first", "event=persistent\ndwell_s=9"),
    ] {
        let mut docs = FILES.map(str::to_owned);
        docs[i] = docs[i].replace(before, after);
        let paths = save(&docs);
        let ordinary = ask(&paths, &[]);
        assert_eq!(ordinary.exit, 0, "{after}: {}", ordinary.line);
        let refused = ask(&paths, &[FLAG]);
        assert_eq!(
            (refused.exit, refused.code()),
            (2, SCHEDULE),
            "{after}: {}",
            refused.line
        );
        assert!(refused.payload().get("joint").is_none());
        lines.extend([ordinary.line, refused.line]);
    }
    assert_valid(&lines);
}

#[test]
fn keep_original_checks_no_duplicate_flag_and_no_product_verdict() {
    let paths = save(&FILES.map(str::to_owned));
    let duplicate = ask(&paths, &[FLAG, FLAG]);
    let trace = fchem(&["tack", "trace", &paths[1], FLAG]);
    let product = ask(&paths, &[FLAG, "--product"]);
    assert_eq!((duplicate.exit, duplicate.code()), (1, USAGE));
    assert_eq!((trace.exit, trace.code()), (1, USAGE));
    assert_eq!(
        (product.exit, product.code()),
        (2, "FCHEM-GYM-THRESHOLD-UNSET")
    );
    let mut lines = vec![duplicate.line, trace.line, product.line];
    for changed in [
        FILES[1].replace("temperature_k=298", "temperature_k=299"),
        FILES[1].replace("probe_site=left", "probe_site=wrong"),
        FILES[1]
            .split_once("calibration_source=")
            .unwrap()
            .0
            .to_owned(),
    ] {
        let mut docs = FILES.map(str::to_owned);
        docs[1] = changed;
        let ran = ask(&save(&docs), &[FLAG]);
        assert_eq!((ran.exit, ran.code()), (2, SCHEDULE), "{}", ran.line);
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

#[test]
fn many_absences_do_not_require_enumerating_complete_histories() {
    let mut docs = FILES.map(str::to_owned);
    for i in 3..=16 {
        docs[0].push_str(&format!(
            "\nspecimen=S{i}\nmissing=S{i}|wet|lost\nmissing=S{i}|dry|lost\n"
        ));
    }
    let full = ask(&save(&docs), &[FLAG]);
    let answer = joint(&full);
    let rows = answer.get("triples").unwrap().as_array().unwrap();
    assert!(rows.len() <= 969);
    assert_eq!(rows.first().unwrap().to_json(), "[1,0,0]");
    assert_eq!(rows.last().unwrap().to_json(), "[16,15,15]");
    assert_eq!(
        answer.get("questions").unwrap().as_array().unwrap().len(),
        30
    );
    docs[0].push_str("specimen=C\nmissing=C|wet|lost\nmissing=C|dry|lost\n");
    let paths = save(&docs);
    let ordinary = ask(&paths, &[]);
    assert_eq!(ordinary.exit, 0, "{}", ordinary.line);
    let refused = ask(&paths, &[FLAG]);
    assert_eq!((refused.exit, refused.code()), (3, "FCHEM-WK-BUDGET"));
    assert_valid(&[full.line, ordinary.line, refused.line]);
}
