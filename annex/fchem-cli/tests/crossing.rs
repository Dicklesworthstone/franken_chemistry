//! fc-bd-001-2w2so: `fchem durability crossing`, how likely it is that a coated part has failed by a given time.
//!
//! `annex/fchem-durability/tests/crossing.rs` checks the bounds against random populations. These tests are about the
//! command: the words of its answers, its refusals, and whether following the advice in them leads to an answer.

mod common;
mod run;

use std::path::Path;

use fchem_cli::json::{self, Value};
use fchem_durability::cli::coating_crossing::CrossingQuestion;
use run::{Ran, assert_valid, fchem};

const SHIPPED: &str = "annex/fchem-durability/examples/inputs/tack-crossing.exposure";
const SHIPPED_TEXT: &str =
    include_str!("../../fchem-durability/examples/inputs/tack-crossing.exposure");
const TRACES: &str = "annex/fchem-durability/examples/inputs";

const UNDECLARED: &str = "FCHEM-DUR-PATH-LAW-UNDECLARED";
const USAGE: &str = "FCHEM-IO-SCHEMA-INVALID";

/// Two inspections, after one week and after two. A tenth of the panels had failed at the first, a fifth at the second.
const PANELS: &str = "\
population=20 coated panels
exposure_protocol=two weeks at 60 C and 90 % humidity
endpoint_contract=PROT-TACK-01 work
failure_definition=work above 40 J/m2
law_source=invented
event=first
rule=discrete
absorbing=false
times_s=604800,1209600
maximum_horizon_s=1209600
horizon_s=1209600
law=marginals
probabilities=0.1,0.2
";

/// `text` with other values. `name=value` replaces the line of that name or adds one, and `-name` takes it out.
fn with(text: &str, changes: &[&str]) -> String {
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    for change in changes {
        let (name, new) = match change.strip_prefix('-') {
            Some(name) => (name, None),
            None => (change.split('=').next().unwrap(), Some(*change)),
        };
        let starts = |line: &String| line.starts_with(&format!("{name}="));
        match (lines.iter().position(starts), new) {
            (Some(at), Some(new)) => lines[at] = new.to_owned(),
            (Some(at), None) => drop(lines.remove(at)),
            (None, Some(new)) => lines.push(new.to_owned()),
            (None, None) => panic!("no line {name}"),
        }
    }
    lines.join("\n") + "\n"
}

/// The histories of the panels in place of their shares.
fn histories(paths: &[&str]) -> String {
    let text = with(PANELS, &["law=weighted-inspections", "-probabilities"]);
    text + &paths.join("\n") + "\n"
}

fn run(args: &[&str], detail: &str) -> Ran {
    let ran = fchem(&[&["durability", "crossing"], args].concat());
    common::Line {
        bead: "fc-bd-001-2w2so",
        stage: "durability-crossing",
        detail: format!("\"question\":{}", json::string(detail)),
        inputs: format!(
            "{{\"arguments\":{},\"seed\":0}}",
            json::string(ran.text("inputs_blake3").unwrap())
        ),
        outcome: "PASS",
        refusal: ran.text("refusal.code"),
        git_rev: ran.text("git_rev"),
        elapsed_ms: ran.elapsed_ms,
    }
    .print();
    ran
}

/// Write the document to a file of its own and ask about it.
fn ask(name: &str, text: &str) -> Ran {
    let name = name.replace(' ', "-");
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("crossing-{name}.exposure"));
    std::fs::write(&path, text).unwrap();
    run(&[path.to_str().unwrap()], &name)
}

fn answered(name: &str, text: &str) -> Ran {
    let ran = ask(name, text);
    assert_eq!(ran.exit, 0, "{name}: {}", ran.line);
    ran
}

/// The two exact bounds of the probability.
fn bounds(ran: &Ran) -> [String; 2] {
    let exact = ran.payload().at("failure_probability.exact");
    let exact = exact.and_then(Value::as_array).unwrap();
    [0, 1].map(|i| exact[i].as_str().unwrap().to_owned())
}

fn says(ran: &Ran, path: &str) -> String {
    let text = ran.text(path);
    text.unwrap_or_else(|| panic!("no {path} in {}", ran.line))
        .to_owned()
}

/// The shipped histories have 81 % that never failed, 9 % that failed only at the first inspection, 9 % only at the
/// second and 1 % at both. So 19 % failed at some inspection, 10 % at the last and 1 % at both. The shares alone, 10 % at
/// each inspection, leave open how many panels failed twice.
#[test]
fn the_shipped_document_is_answered_for_every_event() {
    let lasting = ["event=persistent", "dwell_s=10"];
    let shares = "law=marginals\nprobabilities=0.1,0.1\n";
    let head = SHIPPED_TEXT.split_once("law=weighted").unwrap().0;
    let alone = format!("{head}{shares}");
    let thirds = with(&alone, &["probabilities=1/3,1/3"]);
    let mut lines = Vec::new();
    for (name, text, right, decimals) in [
        (
            "shipped first",
            with(SHIPPED_TEXT, &[]),
            ["19/100"; 2],
            ["0.190000"; 2],
        ),
        (
            "shipped terminal",
            with(SHIPPED_TEXT, &["event=terminal"]),
            ["1/10"; 2],
            ["0.100000"; 2],
        ),
        (
            "shipped persistent",
            with(SHIPPED_TEXT, &lasting),
            ["1/100"; 2],
            ["0.010000"; 2],
        ),
        (
            "shares first",
            alone.clone(),
            ["1/10", "1/5"],
            ["0.100000", "0.200000"],
        ),
        (
            "shares terminal",
            with(&alone, &["event=terminal"]),
            ["1/10"; 2],
            ["0.100000"; 2],
        ),
        (
            "shares persistent",
            with(&alone, &lasting),
            ["0", "1/10"],
            ["0.000000", "0.100000"],
        ),
        // Decimals are rounded away from the range, so that it still holds the exact bounds.
        (
            "shares rounded",
            thirds,
            ["1/3", "2/3"],
            ["0.333333", "0.666667"],
        ),
    ] {
        let ran = answered(name, &text);
        assert_eq!(bounds(&ran), right, "{name}");
        // The example program of the library prints the same bounds from the same document.
        let there = CrossingQuestion::read(&text).unwrap().answer().unwrap();
        assert_eq!(
            [there.lo(), there.hi()].map(|b| b.to_string()),
            right,
            "{name}"
        );
        for (end, right) in ["lo", "hi"].into_iter().zip(decimals) {
            let found = ran.payload().at(&format!("failure_probability.{end}"));
            assert_eq!(found, Some(&Value::Number(right.to_owned())), "{name}");
        }
        let open = right[0] != right[1];
        let next = says(&ran, "payload.next");
        assert_eq!(next.starts_with("Nothing is open"), !open, "{name}: {next}");
        assert_eq!(ran.text("claim_class"), Some("NoClaim"));
        lines.push(ran.line);
    }
    let shipped = run(&[SHIPPED], "the shipped file");
    assert_eq!(bounds(&shipped), ["19/100"; 2]);
    let failed = shipped
        .payload()
        .at("inspections")
        .and_then(Value::as_array);
    for inspection in failed.unwrap() {
        assert_eq!(
            inspection.get("failed").and_then(Value::as_str),
            Some("1/10")
        );
    }
    lines.push(shipped.line);
    assert_valid(&lines);
}

#[test]
fn overlapping_windows_do_not_imply_every_probability_in_the_bounds_is_possible() {
    // The outside inspections failed on every panel. A week of observed
    // failure is therefore equivalent to failure at the middle inspection.
    let text = with(
        PANELS,
        &[
            "event=persistent",
            "dwell_s=604800",
            "times_s=0,604800,1209600",
            "probabilities=1,0.4,1",
        ],
    );
    let band = answered("overlapping windows", &text);
    assert_eq!(bounds(&band), ["2/5", "4/5"]);
    assert!(says(&band, "payload.next").contains("overlap"));
    let refused = ask("overlapping point", &with(&text, &["answer=point"]));
    assert_eq!((refused.exit, refused.code()), (2, UNDECLARED));
    assert!(says(&refused, "refusal.what").contains("bounds"));
    assert!(says(&refused, "refusal.fix").contains("overlap"));

    let paths = with(
        &text,
        &["law=weighted-inspections", "-probabilities", "answer=point"],
    ) + "path=0.4,111\npath=0.6,101\n";
    assert_eq!(bounds(&answered("overlapping paths", &paths)), ["2/5"; 2]);
}

/// Bounds are of little use without a way out of them. Take the advice each time and see whether it works.
#[test]
fn the_advice_narrows_the_bounds() {
    // Follow the panels through both inspections.
    let first = answered("open first", PANELS);
    assert_eq!(bounds(&first), ["1/5", "3/10"]);
    assert!(says(&first, "payload.next").contains("`law=weighted-inspections`"));
    let paths = [
        "path=0.75,00",
        "path=0.05,10",
        "path=0.15,01",
        "path=0.05,11",
    ];
    let followed = answered("followed first", &histories(&paths));
    assert_eq!(bounds(&followed), ["1/4"; 2]);

    // A failure that stays, asked about between two inspections.
    let stays = ["rule=continuous", "absorbing=true", "horizon_s=864000"];
    let between = answered("open between", &with(PANELS, &stays));
    assert_eq!(bounds(&between), ["1/10", "1/5"]);
    assert_eq!(
        says(&between, "payload.next"),
        "An inspection at 864000 s (10 days) would settle it."
    );
    let looked = [
        "times_s=604800,864000,1209600",
        "probabilities=0.1,0.15,0.2",
    ];
    let settled = answered(
        "settled between",
        &with(PANELS, &[&stays[..], &looked].concat()),
    );
    assert_eq!(bounds(&settled), ["3/20"; 2]);

    // The same for a failure that has lasted two days by day 10: it began by day 8.
    let lasts = [&stays[..], &["event=persistent", "dwell_s=172800"]].concat();
    let lasting = answered("open lasting", &with(PANELS, &lasts));
    assert_eq!(bounds(&lasting), ["1/10", "1/5"]);
    assert_eq!(
        says(&lasting, "payload.next"),
        "An inspection at 691200 s (8 days) would settle it."
    );
    let looked = [
        "times_s=604800,691200,1209600",
        "probabilities=0.1,0.12,0.2",
    ];
    let settled = answered(
        "settled lasting",
        &with(PANELS, &[&lasts[..], &looked].concat()),
    );
    assert_eq!(bounds(&settled), ["3/25"; 2]);

    // A film that can dry again, at a time when nobody looked.
    let dry = ["event=terminal", "horizon_s=864000"];
    let unseen = answered("open terminal", &with(PANELS, &dry));
    assert_eq!(bounds(&unseen), ["0", "1"]);
    assert!(says(&unseen, "payload.next").contains("at 864000 s (10 days)"));
    let looked = [
        "times_s=604800,864000,1209600",
        "probabilities=0.1,0.15,0.2",
    ];
    let seen = answered(
        "settled terminal",
        &with(PANELS, &[&dry[..], &looked].concat()),
    );
    assert_eq!(bounds(&seen), ["3/20"; 2]);

    // Between inspections such a film can turn sticky unseen. The inspections alone say less, and more surely.
    let any = answered("open continuous", &with(PANELS, &["rule=continuous"]));
    assert_eq!(bounds(&any), ["1/5", "1"]);
    assert!(says(&any, "payload.next").contains("`rule=discrete`"));

    // The advice to ask about the inspections alone is given only where that has an answer.
    let week = ["event=persistent", "dwell_s=604800"];
    for (name, changes, helps) in [
        (
            "open week",
            [&week[..], &["rule=continuous"]].concat(),
            true,
        ),
        (
            "open nine days",
            vec!["event=persistent", "dwell_s=777600", "rule=continuous"],
            false,
        ),
        (
            "open first day",
            vec!["horizon_s=86400", "rule=continuous"],
            false,
        ),
    ] {
        let ran = answered(name, &with(PANELS, &changes));
        assert_eq!(bounds(&ran), ["0", "1"], "{name}");
        let next = says(&ran, "payload.next");
        assert!(
            next.contains("Watch the parts without a break"),
            "{name}: {next}"
        );
        assert_eq!(next.contains("`rule=discrete`"), helps, "{name}: {next}");
        let alone = ask(
            &format!("{name} alone"),
            &with(PANELS, &[&changes[..], &["rule=discrete"]].concat()),
        );
        assert_eq!(alone.exit == 0, helps, "{name}: {}", alone.line);
    }

    // At the very start there is no time in which a part could have recovered.
    let start = ["rule=continuous", "horizon_s=0"];
    let unseen = answered("open start", &with(PANELS, &start));
    assert_eq!(bounds(&unseen), ["0", "1"]);
    assert_eq!(
        says(&unseen, "payload.next"),
        "Nobody inspected the parts at 0 s. An inspection then would settle it."
    );
    let looked = ["times_s=0,604800,1209600", "probabilities=0.05,0.1,0.2"];
    let seen = answered(
        "settled start",
        &with(PANELS, &[&start[..], &looked].concat()),
    );
    assert_eq!(bounds(&seen), ["1/20"; 2]);
}

/// Where nobody could have seen a failure, the library answers with a probability of 0. A reader would take that for good
/// news.
#[test]
fn a_zero_because_nobody_looked_is_refused() {
    let week = ["event=persistent", "dwell_s=604800"];
    let ten_days = ["event=persistent", "dwell_s=864000"];
    let once = ["times_s=604800", "probabilities=0.1", "horizon_s=604800"];
    let no_time = [
        "times_s=0",
        "probabilities=0.1",
        "maximum_horizon_s=0",
        "horizon_s=0",
        "rule=continuous",
    ];
    for (name, changes, why, advice, taken) in [
        (
            "before the first inspection",
            vec!["horizon_s=86400"],
            "no part was inspected up to 86400 s (24 hours), so nobody could have seen a failure by then",
            "`horizon_s=604800`",
            vec!["horizon_s=604800"],
        ),
        (
            "a week before the first inspection",
            [&week[..], &["horizon_s=86400"]].concat(),
            "no part was inspected up to 86400 s (24 hours)",
            "`horizon_s=1209600`",
            week.to_vec(),
        ),
        (
            "inspections too close together",
            ten_days.to_vec(),
            "span 604800 s (7 days), so they cannot show a failure that lasts 864000 s (10 days)",
            "Ask with `dwell_s=604800` or less and `horizon_s=1209600`",
            week.to_vec(),
        ),
        (
            "one inspection so far",
            [&ten_days[..], &["horizon_s=604800"]].concat(),
            "span 0 s, so they cannot show",
            "Ask with `dwell_s=604800` or less and `horizon_s=1209600`",
            week.to_vec(),
        ),
        (
            "one inspection in all",
            [&week[..], &once].concat(),
            "span 0 s, so they cannot show",
            "Ask with `event=first` and `horizon_s=604800`, and take the `dwell_s` line out",
            once.to_vec(),
        ),
        (
            "no time at all",
            [&no_time[..], &["event=persistent", "dwell_s=5"]].concat(),
            "a failure that lasts 5 s does not fit into the time up to 0 s",
            "The exposure has no length. Ask with `event=first` and take the `dwell_s` line out",
            no_time.to_vec(),
        ),
        (
            "a week in a day",
            [&week[..], &["rule=continuous", "horizon_s=86400"]].concat(),
            "a failure that lasts 604800 s (7 days) does not fit into the time up to 86400 s (24 hours)",
            "`horizon_s=604800`",
            [&week[..], &["rule=continuous", "horizon_s=604800"]].concat(),
        ),
        (
            "four weeks in two",
            vec!["event=persistent", "dwell_s=2419200", "rule=continuous"],
            "does not fit into the time up to 1209600 s (14 days)",
            "`horizon_s=1209600` and `dwell_s=1209600` or less",
            vec!["event=persistent", "dwell_s=1209600", "rule=continuous"],
        ),
    ] {
        let text = with(PANELS, &changes);
        let library = CrossingQuestion::read(&text).unwrap().answer().unwrap();
        assert!(library.hi().is_zero(), "{name}: {library:?}");
        let ran = ask(name, &text);
        assert_eq!(
            (ran.exit, ran.code()),
            (2, UNDECLARED),
            "{name}: {}",
            ran.line
        );
        let [what, fix] = ["refusal.what", "refusal.fix"].map(|path| says(&ran, path));
        assert!(what.contains(why), "{name}: {what}");
        assert!(fix.contains(advice), "{name}: {fix}");
        answered(&format!("{name} advice"), &with(PANELS, &taken));
    }
    // With every state between the inspections in the question, the same document has an answer: it is open.
    let open = with(PANELS, &["horizon_s=86400", "rule=continuous"]);
    assert_eq!(
        bounds(&answered("nobody looked but open", &open)),
        ["0", "1"]
    );
}

/// One slip in a document, what the refusal says, what its advice says, and the document with the slip put right.
struct Slip {
    name: &'static str,
    text: String,
    what: &'static str,
    fix: &'static str,
    right: String,
}

fn slip(name: &'static str, wrong: &[&str], what: &'static str, fix: &'static str) -> Slip {
    Slip {
        name,
        text: with(PANELS, wrong),
        what,
        fix,
        right: PANELS.to_owned(),
    }
}

impl Slip {
    fn right(self, changes: &[&str]) -> Self {
        Self {
            right: with(PANELS, changes),
            ..self
        }
    }
}

#[test]
fn a_slip_in_the_shares_or_times_is_named() {
    let twice = PANELS.to_owned() + "event=terminal\n";
    let falling = ["absorbing=true", "probabilities=0.2,0.1"];
    let lasts = ["event=persistent", "dwell_s=0"];
    let mut lines = Vec::new();
    for slip in [
        slip(
            "percent",
            &["probabilities=10,20"],
            "the share at 604800 s (7 days) is 10",
            "7.5 % is 0.075",
        ),
        slip(
            "percent sign",
            &["probabilities=10%,20%"],
            "for probabilities",
            "without a unit, a percent sign",
        ),
        slip(
            "negative share",
            &["probabilities=0.1,-0.2"],
            "the share at 1209600 s (14 days) is -0.2",
            "from 0 to 1",
        ),
        slip(
            "days",
            &["horizon_s=14 days"],
            "for horizon_s",
            "`horizon_s=1209600`",
        ),
        slip(
            "order",
            &["times_s=1209600,604800"],
            "has 604800 s after 1209600 s",
            "the earliest first",
        ),
        slip(
            "same time",
            &["times_s=604800,604800"],
            "has 604800 s after 604800 s",
            "each inspection once",
        ),
        slip(
            "early inspection",
            &["times_s=-60,1209600"],
            "`times_s` has -60 s, before the exposure",
            "since the exposure began",
        ),
        slip(
            "early question",
            &["horizon_s=-60"],
            "`horizon_s` has -60 s, before the exposure",
            "since the exposure began",
        ),
        slip(
            "late question",
            &["horizon_s=2419200"],
            "about 2419200 s (28 days), and the exposure ends at 1209600 s (14 days)",
            "up to 1209600 s (14 days)",
        ),
        slip(
            "late inspection",
            &["maximum_horizon_s=604800"],
            "the last inspection is at 1209600 s (14 days), after the end of the exposure at 604800 s (7 days)",
            "`maximum_horizon_s=1209600`",
        ),
        slip(
            "too many shares",
            &["probabilities=0.1,0.1,0.2"],
            "`probabilities` has 3 values, and `times_s` has 2",
            "one share for each inspection",
        ),
        slip(
            "recovery",
            &falling,
            "falls from 0.2 at 604800 s (7 days) to 0.1 at 1209600 s (14 days)",
            "`absorbing=false`",
        )
        .right(&["probabilities=0.2,0.1"]),
        slip(
            "no dwell",
            &["event=persistent"],
            "does not say `dwell_s`",
            "`dwell_s=86400`",
        )
        .right(&["event=persistent", "dwell_s=86400"]),
        slip("zero dwell", &lasts, "`dwell_s` is 0 s", "`event=first`"),
        slip(
            "stray dwell",
            &["dwell_s=60"],
            "`dwell_s`, which does not go with `event=first`",
            "Take that line out, or use `event=persistent`",
        ),
        slip(
            "unknown event",
            &["event=ever"],
            "`event=ever`",
            "first, terminal, persistent",
        ),
        slip(
            "unknown rule",
            &["rule=daily"],
            "`rule=daily`",
            "discrete, continuous",
        ),
        slip("yes", &["absorbing=no"], "`absorbing=no`", "true, false"),
        slip(
            "unknown line",
            &["horizon=1209600"],
            "a line `horizon`, which this command does not know",
            "--help",
        ),
        slip(
            "empty",
            &["law_source="],
            "does not say `law_source`",
            "where the shares below come from",
        ),
        slip(
            "two missing",
            &["-times_s", "-law_source"],
            "does not say `law_source`, `times_s`",
            "`times_s=604800,1209600`",
        ),
        slip(
            "one number",
            &["answer=point"],
            "between 0.2 and 0.3",
            "Leave out `answer=point`",
        ),
        Slip {
            text: twice,
            ..slip("twice", &[], "more than one line for `event`", "Keep one")
        },
        Slip {
            text: PANELS.replacen("event=first", "event first", 1),
            ..slip(
                "no equals sign",
                &[],
                "no equals sign on line 6",
                "A comment starts with #",
            )
        },
    ] {
        let ran = ask(slip.name, &slip.text);
        assert_eq!(
            (ran.exit, ran.code()),
            (2, UNDECLARED),
            "{}: {}",
            slip.name,
            ran.line
        );
        let [what, fix] = ["refusal.what", "refusal.fix"].map(|path| says(&ran, path));
        assert!(what.contains(slip.what), "{}: {what}", slip.name);
        assert!(fix.contains(slip.fix), "{}: {fix}", slip.name);
        assert!(
            !ran.line.contains("fchem.durability-crossing"),
            "{}",
            ran.line
        );
        answered(&format!("{} right", slip.name), &slip.right);
        lines.push(ran.line);
    }
    let tab = ask("tab", &with(PANELS, &["law_source=sheet\t12"]));
    let many = ["0"; 257].join(",");
    let inspections = ask(
        "many inspections",
        &with(PANELS, &[&format!("times_s={many}")]),
    );
    let paths = ask("many paths", &histories(&["path=1/1025,00"; 1025]));
    let words = ask(
        "many words",
        &with(PANELS, &[&format!("population={}", "x".repeat(1025))]),
    );
    for (ran, says_what) in [
        (words, "in `population`, or more than 1024 bytes"),
        (tab, "has a tab in `law_source`"),
        (inspections, "has 257 inspections, and 256 are the most"),
        (paths, "has 1025 `path` lines, and 1024 are the most"),
    ] {
        assert_eq!((ran.exit, ran.code()), (2, UNDECLARED), "{}", ran.line);
        assert!(
            says(&ran, "refusal.what").contains(says_what),
            "{}",
            ran.line
        );
        lines.push(ran.line);
    }
    let digits = with(
        PANELS,
        &["probabilities=0.1234567890123456789012345678901234567891,0.2"],
    );
    let long = ask("many digits", &digits);
    assert_eq!(
        (long.exit, long.code()),
        (2, "FCHEM-NUM-OVERFLOW"),
        "{}",
        long.line
    );
    assert!(says(&long, "refusal.fix").contains("Round them"));
    lines.push(long.line);
    assert_valid(&lines);
}

#[test]
fn a_slip_in_the_histories_is_named() {
    let right = ["path=0.7,00", "path=0.1,10", "path=0.2,01"];
    assert_eq!(
        bounds(&answered("histories", &histories(&right))),
        ["3/10"; 2]
    );
    let recovers = with(&histories(&right), &["absorbing=true"]);
    let continuous = with(&histories(&right), &["rule=continuous"]);
    let shares = with(PANELS, &["law=weighted-inspections"]);
    for (name, text, what, fix) in [
        (
            "paths percent",
            histories(&["path=70,00", "path=30,11"]),
            "the share in `path` line 1 is 70",
            "7.5 % is 0.075",
        ),
        (
            "paths zero",
            histories(&["path=1,00", "path=0,11"]),
            "the share in `path` line 2 is 0",
            "Leave out a history that no part had",
        ),
        (
            "paths sum",
            histories(&right[..2]),
            "add up to 0.8, not to 1",
            "Is a history missing",
        ),
        (
            "paths rounded",
            histories(&["path=0.333,00", "path=0.333,01", "path=0.333,11"]),
            "add up to 0.999, not to 1",
            "1/3 is exact",
        ),
        (
            "paths digits",
            histories(&["path=0.7,00", "path=0.3,1"]),
            "`path` line 2 has 1 digit, and `times_s` has 2 inspections",
            "one digit for each inspection",
        ),
        (
            "paths letters",
            histories(&["path=0.7,ok", "path=0.3,11"]),
            "zeroes or ones",
            "`path=0.81,00`",
        ),
        (
            "paths recover",
            recovers,
            "`path` line 2 recovers between 604800 s (7 days) and 1209600 s (14 days)",
            "`absorbing=false`",
        ),
        (
            "paths continuous",
            continuous,
            "the `path` lines show the parts at the inspections",
            "`rule=discrete`",
        ),
        (
            "paths missing",
            histories(&[]),
            "does not say `path`",
            "`path=0.81,00`",
        ),
        (
            "paths and shares",
            shares,
            "`probabilities`, which does not go with `law=weighted-inspections`",
            "`law=marginals`",
        ),
    ] {
        let ran = ask(name, &text);
        assert_eq!(
            (ran.exit, ran.code()),
            (2, UNDECLARED),
            "{name}: {}",
            ran.line
        );
        let [found, advice] = ["refusal.what", "refusal.fix"].map(|path| says(&ran, path));
        assert!(found.contains(what), "{name}: {found}");
        assert!(advice.contains(fix), "{name}: {advice}");
    }
}

/// The answer must say what was counted. A film that dries between two inspections was sticky all the same.
#[test]
fn the_answer_says_what_the_event_means() {
    let lasts = ["event=persistent", "dwell_s=604800"];
    let continuous = |changes: &[&str]| with(PANELS, &[changes, &["rule=continuous"]].concat());
    let once = "had failed at one inspection or more, up to 1209600 s (14 days)?";
    let any = "has failed at least once by 1209600 s (14 days)?";
    let then = "is failed at 1209600 s (14 days)?";
    let last = "had failed at the last inspection before 864000 s (10 days)?";
    let long = "had failed at consecutive inspections that span at least 604800 s (7 days), up to 1209600 s (14 days)?";
    let held = "has failed for at least 604800 s (7 days) by 1209600 s (14 days)?";
    for (name, text, question, unseen, means) in [
        (
            "means first",
            with(PANELS, &[]),
            once,
            true,
            "had failed at one inspection or more, up to and including 1209600 s (14 days)",
        ),
        (
            "means any",
            continuous(&[]),
            any,
            false,
            "at some moment up to 1209600 s (14 days), also between two inspections",
        ),
        (
            "means terminal",
            with(PANELS, &["event=terminal"]),
            then,
            false,
            "does not count if it had failed earlier and recovered",
        ),
        (
            "means last",
            with(
                PANELS,
                &["event=terminal", "absorbing=true", "horizon_s=864000"],
            ),
            last,
            false,
            "at the last inspection before 864000 s (10 days), which was at 604800 s (7 days)",
        ),
        (
            "means lasting",
            with(PANELS, &lasts),
            long,
            true,
            "at consecutive inspections that span at least 604800 s (7 days)",
        ),
        (
            "means without a break",
            continuous(&lasts),
            held,
            false,
            "for at least 604800 s (7 days) without a break",
        ),
    ] {
        let ran = answered(name, &text);
        let said = says(&ran, "payload.event_means");
        assert!(said.contains(means), "{name}: {said}");
        assert!(ran.line.contains("This is no service life."), "{name}");
        assert!(
            ran.line
                .contains("no failure among 10 parts does not mean a probability of 0"),
            "{name}"
        );
        let asked = says(&ran, "payload.question");
        assert_eq!(
            asked,
            format!("How likely is it that a part {question}"),
            "{name}"
        );
        // The bounds of a lasting failure are safe, but not always the narrowest.
        let wide = ran
            .line
            .contains("part of the range between them may be impossible");
        assert_eq!(wide, text.contains("event=persistent"), "{name}");
        // Asked about one moment, it does not matter what came and went before.
        let missed = ran
            .line
            .contains("came and went between two of them is not seen");
        assert_eq!(missed, unseen, "{name}");
    }
    // An inspection after the time asked about is shown and marked.
    let early = answered("counts", &with(PANELS, &["horizon_s=604800"]));
    assert_eq!(bounds(&early), ["1/10"; 2]);
    let rows = early.payload().at("inspections").and_then(Value::as_array);
    let counts: Vec<_> = rows
        .unwrap()
        .iter()
        .map(|row| row.get("by_horizon").cloned())
        .collect();
    assert_eq!(counts, [Some(Value::Bool(true)), Some(Value::Bool(false))]);
}

/// Three commands read files about sticky coatings. Each sends a file of another kind to the right one.
#[test]
fn another_kind_of_file_is_sent_to_its_command() {
    let [schedule, trace] =
        ["tack-panel/panel.exposure", "withdrawal.tack"].map(|f| format!("{TRACES}/{f}"));
    for (file, command) in [
        (&schedule, "`fchem tack panel`"),
        (&trace, "`fchem tack trace`"),
    ] {
        let ran = run(&[file], file);
        assert_eq!((ran.exit, ran.code()), (1, USAGE), "{}", ran.line);
        assert!(says(&ran, "refusal.fix").contains(command), "{}", ran.line);
    }
    let traced = fchem(&["tack", "trace", SHIPPED]);
    assert_eq!((traced.exit, traced.code()), (1, USAGE), "{}", traced.line);
    let advice = says(&traced, "refusal.fix");
    assert!(
        advice.contains(&format!("`fchem durability crossing {SHIPPED}`")),
        "{advice}"
    );
    // A trace or a schedule with a law in it must not be sent back and forth.
    let pull = include_str!("../../fchem-durability/examples/inputs/withdrawal.tack");
    let pulled = Path::new(env!("CARGO_TARGET_TMPDIR")).join("crossing-pulled.tack");
    std::fs::write(&pulled, format!("{pull}law=independent\n")).unwrap();
    let pulled = pulled.to_str().unwrap();
    let there = run(&[pulled], "a trace with a law");
    assert!(
        says(&there, "refusal.fix").contains("`fchem tack trace`"),
        "{}",
        there.line
    );
    for back in [
        fchem(&["tack", "trace", pulled]),
        fchem(&["tack", "panel", pulled, pulled]),
    ] {
        assert_ne!(back.exit, 0);
        assert!(
            !says(&back, "refusal.fix").contains("durability crossing"),
            "{}",
            back.line
        );
    }
    let plan = include_str!("../../fchem-durability/examples/inputs/tack-panel/panel.exposure");
    let both = Path::new(env!("CARGO_TARGET_TMPDIR")).join("schedule-and-trace.exposure");
    std::fs::write(&both, format!("{plan}{pull}")).unwrap();
    let both = both.to_str().unwrap();
    let ran = fchem(&["tack", "panel", both, both]);
    assert_eq!((ran.exit, ran.code()), (1, USAGE), "{}", ran.line);
    assert_eq!(
        says(&ran, "refusal.fix"),
        "Put the trace into a file of its own."
    );
    let mixed = Path::new(env!("CARGO_TARGET_TMPDIR")).join("crossing-mixed.exposure");
    std::fs::write(&mixed, format!("{plan}law=independent\n")).unwrap();
    let mixed = mixed.to_str().unwrap();
    let there = run(&[mixed], "a schedule with a law");
    assert!(
        says(&there, "refusal.fix").contains("`fchem tack panel`"),
        "{}",
        there.line
    );
    let back = fchem(&[
        "tack",
        "panel",
        mixed,
        &format!("{TRACES}/tack-panel/a-wet.tack"),
    ]);
    assert_eq!((back.exit, back.code()), (2, UNDECLARED), "{}", back.line);
    assert_eq!(says(&back, "refusal.fix"), "Take that line out.");
    let panel = fchem(&[
        "tack",
        "panel",
        SHIPPED,
        &format!("{TRACES}/tack-panel/a-wet.tack"),
    ]);
    assert_eq!(
        (panel.exit, panel.code()),
        (2, UNDECLARED),
        "{}",
        panel.line
    );
    let advice = says(&panel, "refusal.fix");
    let command = advice.split('`').nth(1).unwrap();
    let words: Vec<&str> = command.split(' ').skip(1).collect();
    assert_eq!(bounds(&fchem(&words)), ["19/100"; 2], "{advice}");
}

/// The guide shows the command, and its figures are those of these answers.
#[test]
fn the_figures_of_the_guide_are_right() {
    let guide = include_str!("../../README.md").replace("\r\n", "\n");
    assert!(guide.contains(&format!("\nfchem durability crossing {SHIPPED}\n")));
    let lines = "law=marginals\nprobabilities=0.1,0.1\n";
    assert!(guide.contains(&format!("\n{lines}")));
    // "Replace the lines from `law` on."
    let head = SHIPPED_TEXT.split_once("\nlaw=").unwrap().0;
    let shares = answered("guide shares", &format!("{head}\n{lines}"));
    let histories = run(&[SHIPPED], "guide histories");
    assert_eq!(bounds(&histories), ["19/100"; 2]);
    assert!(guide.contains("at least once with a probability of 19%"));
    assert_eq!(bounds(&shares), ["1/10", "1/5"]);
    assert!(guide.contains("Then the answer is 10 to 20%"));
    assert_eq!(SHIPPED_TEXT.matches("path=0.09,").count(), 2);
    assert!(SHIPPED_TEXT.contains("path=0.01,11"));
    assert!(
        guide.contains("1% had failed both times, 9% only the\nfirst time and 9% only the second")
    );
}

#[test]
fn a_wrong_command_line_or_file_is_refused() {
    for (args, what) in [
        (&[][..], "reads one document"),
        (&[SHIPPED, SHIPPED], "reads one document"),
        (&[SHIPPED, "--horizon"], "unknown option --horizon"),
        (&["no-such.exposure"], "cannot read no-such.exposure"),
    ] {
        let ran = run(args, "command line");
        assert_eq!((ran.exit, ran.code()), (1, USAGE), "{}", ran.line);
        assert!(says(&ran, "refusal.what").contains(what), "{}", ran.line);
    }
    let long = PANELS.to_owned() + &"# a comment\n".repeat(100_000);
    let ran = ask("too large", &long);
    assert_eq!(
        (ran.exit, ran.code()),
        (3, "FCHEM-WK-BUDGET"),
        "{}",
        ran.line
    );
}
