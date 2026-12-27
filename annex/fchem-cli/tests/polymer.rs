//! Exercise the captured GPC file and the pipe as a caller would. The two-point examples
//! let us count chains and grams by hand, independently of the moment calculation.

mod run;

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use fchem_cli::json::Value;
use run::{Ran, assert_valid, fchem};

const TRACE: &str = "annex/fchem-cli/examples/inputs/oligomer.gpc";
const NUMBER: &str = include_str!("../examples/inputs/oligomer.gpc");
const WEIGHT: &str = "weight\npolystyrene\n100 1\n200 1\n";
const INVALID: &str = "FCHEM-IO-MWD-INVALID";
const USAGE: &str = "FCHEM-IO-SCHEMA-INVALID";

fn piped(bytes: &[u8], args: &[&str]) -> Ran {
    let start = Instant::now();
    let mut child = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .args(["polymer", "mwd", "-"])
        .args(args)
        .args(["--format", "json"])
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(bytes).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.stderr.is_empty(), "{:?}", out.stderr);
    let line = String::from_utf8(out.stdout).unwrap();
    Ran {
        exit: out.status.code().unwrap(),
        envelope: Value::parse(line.trim_end()).unwrap(),
        line,
        elapsed_ms: start.elapsed().as_millis(),
    }
}

fn moments(ran: &Ran, mn: &str, mw: &str, dispersity: &str) {
    assert_eq!(ran.exit, 0, "{} ms: {}", ran.elapsed_ms, ran.line);
    assert_eq!(ran.text("claim_class"), Some("NoClaim"));
    assert_eq!(ran.envelope.get("admitted"), Some(&Value::Bool(false)));
    assert_eq!(ran.text("payload.unit"), Some("g/mol"));
    for (name, want) in [("mn", mn), ("mw", mw), ("dispersity", dispersity)] {
        for end in ["lo", "hi"] {
            assert_eq!(
                ran.text(&format!("payload.{name}.{end}")),
                Some(want),
                "{}",
                ran.line
            );
        }
    }
}

fn shares(ran: &Ran, n: &str, w: &str) {
    assert_eq!(
        ran.text("payload.below.number_fraction"),
        Some(n),
        "{}",
        ran.line
    );
    assert_eq!(
        ran.text("payload.below.mass_fraction"),
        Some(w),
        "{}",
        ran.line
    );
}

#[test]
fn count_and_mass_answer_different_questions() {
    let simple = fchem(&["polymer", "mwd", TRACE]);
    moments(&simple, "150", "500/3", "10/9");
    assert!(simple.payload().get("below").is_none());
    // Same payload as the web calculator's fchem.mwd.v1 for this exact input.
    let browser = r#"{"schema":"fchem.mwd.v1","ok":true,"basis":"number","calibration":"polystyrene","slices":2,"mn":{"lo":"150","hi":"150"},"mw":{"lo":"500/3","hi":"500/3"},"dispersity":{"lo":"10/9","hi":"10/9"},"unit":"g/mol"}"#;
    assert_eq!(simple.payload(), &Value::parse(browser).unwrap());
    let file = fchem(&["polymer", "mwd", TRACE, "--below-g-mol", "200"]);
    let number = piped(NUMBER.as_bytes(), &["--below-g-mol", "200.0"]);
    assert_eq!(file.payload(), number.payload());
    assert_ne!(simple.text("inputs_blake3"), file.text("inputs_blake3"));
    moments(&number, "150", "500/3", "10/9");
    assert_eq!(number.text("payload.below.cutoff_g_mol"), Some("200"));
    shares(&number, "1/2", "1/3");
    let weight = piped(WEIGHT.as_bytes(), &["--below-g-mol", "200"]);
    moments(&weight, "400/3", "150", "9/8");
    shares(&weight, "2/3", "1/2");
    assert_eq!(weight.text("payload.basis"), Some("weight"));
    let scaled = piped(
        b"weight\npolystyrene\n100 0.01\n200 0.02",
        &["--below-g-mol", "200"],
    );
    moments(&scaled, "150", "500/3", "10/9");
    shares(&scaled, "1/2", "1/3");
    assert_valid(&[
        simple.line,
        file.line,
        number.line,
        weight.line,
        scaled.line,
    ]);
}

#[test]
fn strict_cutoff_no_interpolation_and_no_weight_from_zero_rows() {
    let mut lines = Vec::new();
    let one = b"number\r\nPS \"batch 1\"\r\n\r\n10 0\r\n20.25 0.25\r\n30. 0\r\n";
    for (cut, want) in [
        ("10", "0"),
        ("20.25", "0"),
        ("20.250000000001", "1"),
        ("30", "1"),
    ] {
        let ran = piped(one, &["--below-g-mol", cut]);
        moments(&ran, "81/4", "81/4", "1");
        shares(&ran, want, want);
        assert_eq!(ran.text("payload.calibration"), Some("PS \"batch 1\""));
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

#[test]
fn incomplete_wrong_units_and_nonphysical_traces_never_get_moments() {
    let mut lines = Vec::new();
    for bad in [
        "",
        "mass\nPS\n100 1",
        "weight\n\n100 1",
        "number\n100 1\n200 1",
        "weight\r\n100. 0.5\r\n200 1",
        "weight\n1/2 1\n200 1",
        "weight\n100\u{85}1\n200 1",
        "weight\n2,5 1\n200 1",
        "weight\n1e2 1\n200 1",
        "number\n999999999999999999999999999999999999999999999999999999999999 1\n200 1",
        "number\nPS\tlot\n100 1",
        "number\nPS",
        "number\nPS\n2 1",
        "number\nPS\n100 0",
        "number\nPS\n100 1\n100.0 1",
        "number\nPS\n200 1\n100 1",
        "weight\nPS\n10 -1",
        "weight\nPS\n100 1 2",
        "number\nPS\n100",
        "number\nPS\n1e2 1",
        "number\nPS\n100 1/2",
        "number\nPS\n100 0.0000000000001",
        "number\nPS\n100 NaN",
        "weight\nPS\n.1 2",
    ] {
        let ran = piped(bad.as_bytes(), &[]);
        assert_eq!(
            (ran.exit, ran.code()),
            (2, INVALID),
            "{bad:?}: {}",
            ran.line
        );
        assert_eq!(ran.payload(), &Value::Null);
        assert!(!ran.text("refusal.fix").unwrap().is_empty());
        lines.push(ran.line);
    }
    for bad in ["2", "-20"] {
        let ran = piped(NUMBER.as_bytes(), &["--below-g-mol", bad]);
        assert_eq!((ran.exit, ran.code()), (2, INVALID), "{}", ran.line);
        lines.push(ran.line);
    }
    for bad in ["200,5", "200g", "2kDa", "1e2", "NaN", "-wrong", "1/3"] {
        let ran = piped(NUMBER.as_bytes(), &["--below-g-mol", bad]);
        assert_eq!((ran.exit, ran.code()), (1, USAGE), "{}", ran.line);
        assert_eq!(
            ran.text("refusal.what").unwrap(),
            format!("cannot read this as a number: {bad:?} after --below-g-mol")
        );
        lines.push(ran.line);
    }
    let over = format!("number\nPS\n{} 1\n", i128::MAX);
    for (ran, exit, code) in [
        (piped(over.as_bytes(), &[]), 2, "FCHEM-NUM-OVERFLOW"),
        (piped(&[0xff, 0xfe], &[]), 1, USAGE),
        (
            piped(&vec![b'a'; 256 * 1024 + 1], &[]),
            3,
            "FCHEM-WK-BUDGET",
        ),
        (fchem(&["polymer", "mwd", TRACE, "--below-g-mol"]), 1, USAGE),
        (
            fchem(&[
                "polymer",
                "mwd",
                TRACE,
                "--below-g-mol",
                "200",
                "--below-g-mol",
                "201",
            ]),
            1,
            USAGE,
        ),
        (fchem(&["polymer", "mwd", "no/such/file.gpc"]), 1, USAGE),
    ] {
        assert_eq!((ran.exit, ran.code()), (exit, code), "{}", ran.line);
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

#[test]
fn replay_requires_the_original_trace_even_if_the_moments_are_unchanged() {
    let tick = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("mwd-{tick}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let trace = dir.join("input.gpc");
    let receipt = dir.join("answer.json");
    let path = trace.to_str().unwrap();
    let saved = receipt.to_str().unwrap();
    let mut input = std::fs::File::create_new(path).unwrap();
    input.write_all(NUMBER.as_bytes()).unwrap();
    let first = fchem(&[
        "polymer",
        "mwd",
        path,
        "--below-g-mol",
        "200",
        "--out-receipt",
        saved,
    ]);
    let again = fchem(&["replay", saved]);
    assert_eq!(again.exit, 0, "{}", again.line);
    assert_eq!(again.payload().get("same"), Some(&Value::Bool(true)));
    input.write_all(b"\n").unwrap();
    let now = fchem(&["polymer", "mwd", path, "--below-g-mol", "200"]);
    assert_eq!(first.payload(), now.payload());
    assert_ne!(first.text("inputs_blake3"), now.text("inputs_blake3"));
    let changed = fchem(&["replay", saved]);
    assert_eq!(
        (changed.exit, changed.code()),
        (2, "FCHEM-GYM-REPLAY-INCOMPLETE"),
        "{}",
        changed.line
    );
    assert!(
        changed
            .text("refusal.what")
            .unwrap()
            .contains("A file has changed")
    );
    assert_valid(&[first.line, again.line, now.line, changed.line]);
}

fn sample_path(label: &str) -> std::path::PathBuf {
    let tick = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("mwd-{}-{tick}-{label}", std::process::id()))
}

fn new_file(path: &Path, text: &str) -> std::fs::File {
    let mut file = std::fs::File::create_new(path).unwrap();
    file.write_all(text.as_bytes()).unwrap();
    file
}

#[test]
fn identical_moments_can_hide_two_changes_of_order() {
    let first = sample_path("first.gpc");
    let second = sample_path("second.gpc");
    new_file(&first, "number\nPS\n100 1\n300 3\n");
    // Three chains at 200 and one at 400 reported on a weight basis.
    new_file(&second, "weight\nPS\n100 0\n200 3\n400 2\n");
    let (a, b) = (first.to_str().unwrap(), second.to_str().unwrap());
    let forward = fchem(&["polymer", "mwd", a, "--against", b, "--below-g-mol", "200"]);
    let back = fchem(&["polymer", "mwd", b, "--below-g-mol", "200", "--against", a]);
    for ran in [&forward, &back] {
        moments(ran, "250", "280", "28/25");
        assert_eq!(ran.text("payload.comparison.second.mn.lo"), Some("250"));
        assert_eq!(ran.text("payload.comparison.second.mw.lo"), Some("280"));
        for measure in ["number", "mass"] {
            let key = format!("payload.comparison.{measure}");
            assert_eq!(ran.text(&format!("{key}.order")), Some("crosses"));
        }
    }
    shares(&forward, "1/4", "1/10");
    shares(&back, "0", "0");
    for (measure, cutoff, gap) in [("number", "200", "1/4"), ("mass", "400", "2/5")] {
        for (ran, key, opposite) in [
            (&forward, "first_leads", "second_leads"),
            (&back, "second_leads", "first_leads"),
        ] {
            let at = |who: &str, field: &str| {
                ran.text(&format!("payload.comparison.{measure}.{who}.{field}"))
            };
            assert_eq!(at(key, "cutoff_g_mol"), Some(cutoff));
            assert_eq!(at(key, "gap"), Some(gap));
            assert_eq!(at(opposite, "cutoff_g_mol"), Some("300"));
            assert_eq!(at(opposite, "gap"), Some("1/2"));
        }
    }
    assert_valid(&[forward.line, back.line]);
}

#[test]
fn more_chains_can_mean_less_mass_and_both_files_are_bound() {
    let reference = sample_path("reference.gpc");
    let receipt = sample_path("against.json");
    let mut input = new_file(&reference, "number\npolystyrene\n100 2\n1000 1\n");
    let path = reference.to_str().unwrap();
    let saved = receipt.to_str().unwrap();
    let args = [
        "polymer",
        "mwd",
        TRACE,
        "--against",
        path,
        "--below-g-mol",
        "200",
    ];
    let first = fchem(&[args.as_slice(), &["--out-receipt", saved]].concat());
    shares(&first, "1/2", "1/3");
    assert_eq!(
        first.text("payload.comparison.second.below.number_fraction"),
        Some("2/3")
    );
    assert_eq!(
        first.text("payload.comparison.second.below.mass_fraction"),
        Some("1/6")
    );
    assert_eq!(
        first.text("payload.comparison.number.order"),
        Some("crosses")
    );
    assert_eq!(
        first.text("payload.comparison.mass.order"),
        Some("first_never_lower")
    );
    let again = fchem(&["replay", saved]);
    assert_eq!(again.payload().get("same"), Some(&Value::Bool(true)));
    input.write_all(b"\n").unwrap();
    let now = fchem(&args);
    assert_eq!(first.payload(), now.payload());
    assert_ne!(first.text("inputs_blake3"), now.text("inputs_blake3"));
    let changed = fchem(&["replay", saved]);
    assert_eq!(
        (changed.exit, changed.code()),
        (2, "FCHEM-GYM-REPLAY-INCOMPLETE")
    );
    assert_valid(&[first.line, again.line, now.line, changed.line]);
}

#[test]
fn one_stdin_and_one_standard_and_no_implicit_conversion() {
    let same = piped(
        b"weight\npolystyrene\n100 2\n150 0\n200 4\n",
        &["--against", TRACE],
    );
    moments(&same, "150", "500/3", "10/9");
    for kind in ["mass", "number"] {
        let key = format!("comparison.{kind}");
        assert_eq!(
            same.payload()
                .at(&format!("{key}.order"))
                .and_then(Value::as_str),
            Some("equal")
        );
        for lead in ["first_leads", "second_leads"] {
            assert_eq!(same.payload().at(&format!("{key}.{lead}")), None);
        }
    }
    let incompatible = piped(b"number\npolyethylene\n100 1\n", &["--against", TRACE]);
    assert_eq!((incompatible.exit, incompatible.code()), (2, INVALID));
    assert!(
        incompatible
            .text("refusal.what")
            .unwrap()
            .contains("calibration")
    );
    let twice = piped(NUMBER.as_bytes(), &["--against", "-"]);
    let duplicate = piped(NUMBER.as_bytes(), &["--against", TRACE, "--against", TRACE]);
    let missing = fchem(&["polymer", "mwd", TRACE, "--against"]);
    for run in [&twice, &duplicate, &missing] {
        assert_eq!((run.exit, run.code()), (1, USAGE), "{}", run.line);
    }
    assert_valid(&[
        same.line,
        incompatible.line,
        twice.line,
        duplicate.line,
        missing.line,
    ]);
}

/// Exhaust all pairs of nonempty subsets of three masses. Count directly at each cutoff
/// from the individual chains. The reference never uses the cumulative trace implementation.
#[test]
fn direct_counts_check_every_order_and_maximum_gap_on_small_supports() {
    let rows = |set: u8, weight: bool| {
        let mut s = String::from(if weight {
            "weight\nPS\n"
        } else {
            "number\nPS\n"
        });
        for j in 1..=3 {
            if set & (1 << (j - 1)) != 0 {
                s.push_str(&format!("{} {}\n", 100 * j, if weight { j } else { 1 }));
            }
        }
        s
    };
    let fraction = |set: u8, mass: bool, limit: i128| {
        let mut total: i128 = 0;
        let mut selected = 0;
        for j in 1..=3 {
            if set & (1 << (j - 1)) != 0 {
                let amount = if mass { j } else { 1 };
                total += amount;
                if j * 100 < limit {
                    selected += amount;
                }
            }
        }
        (selected, total)
    };
    for second in 1_u8..8 {
        let path = sample_path("subset.gpc");
        new_file(&path, &rows(second, true));
        let args = ["polymer", "mwd", "-", "--against", path.to_str().unwrap()].map(str::to_string);
        for first in 1_u8..8 {
            let answer = fchem_cli::run(&args, &mut rows(first, false).as_bytes(), false);
            assert_eq!(answer.exit, 0, "{}", answer.stdout);
            let doc = Value::parse(answer.stdout.trim()).unwrap();
            let comparison = doc.at("payload.comparison").unwrap();
            for (measure, mass) in [("number", false), ("mass", true)] {
                let get = |key: &str| {
                    comparison
                        .at(&format!("{measure}.{key}"))
                        .and_then(Value::as_str)
                };
                let mut best = [0_i128; 2];
                for limit in [100, 200, 300, 400] {
                    let (a, x) = fraction(first, mass, limit);
                    let (b, y) = fraction(second, mass, limit);
                    // x*y is constant for all cutoffs in this comparison.
                    let delta = a * y - b * x;
                    let index = usize::from(delta < 0);
                    if delta.abs() <= best[index] {
                        continue;
                    }
                    best[index] = delta.abs();
                }
                let order = match (best[0], best[1]) {
                    (0, 0) => "equal",
                    (_, 0) => "first_never_lower",
                    (0, _) => "second_never_lower",
                    _ => "crosses",
                };
                assert_eq!(get("order"), Some(order), "{first} {second} {measure}");
                for (side, gap) in ["first_leads", "second_leads"].into_iter().zip(best) {
                    let field = |key: &str| get(&format!("{side}.{key}"));
                    if gap == 0 {
                        assert_eq!(field("gap"), None);
                        continue;
                    }
                    let limit: i128 = field("cutoff_g_mol").unwrap().parse().unwrap();
                    let (a, x) = fraction(first, mass, limit);
                    let (b, y) = fraction(second, mass, limit);
                    assert_eq!(
                        a * y - b * x,
                        if side == "first_leads" { gap } else { -gap }
                    );
                    for (key, p, q) in [
                        ("gap", gap, x * y),
                        ("first_fraction", a, x),
                        ("second_fraction", b, y),
                    ] {
                        let expected = fchem_elements::Rational::new(p, q).unwrap().to_string();
                        assert_eq!(field(key), Some(expected.as_str()));
                    }
                }
            }
        }
    }
}

#[test]
fn table_and_help_name_the_units_and_measures() {
    let out = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .args([
            "polymer",
            "mwd",
            TRACE,
            "--below-g-mol",
            "200",
            "--format",
            "table",
        ])
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .output()
        .unwrap();
    let table = String::from_utf8(out.stdout).unwrap();
    for expected in ["NoClaim", "g/mol", "polystyrene", "≈166.667"] {
        assert!(table.contains(expected), "{expected}: {table}");
    }
    for (field, value) in [
        ("below.number_fraction", "0.5"),
        ("below.mass_fraction", "≈0.333333"),
    ] {
        let row = table.lines().find_map(|line| line.strip_prefix(field));
        assert_eq!(row.map(str::trim), Some(value), "{field}: {table}");
    }
    let help = fchem(&["polymer", "mwd", "--help"]);
    assert_eq!(help.exit, 0);
    assert!(help.line.contains("strictly below"));
    assert_valid(&[help.line]);
}
