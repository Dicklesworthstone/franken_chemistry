//! `fchem formulate limits` when the exact fractions do not fit in 128 bits.
//!
//! The reference values of the eight-ingredient question come from HiGHS, a linear-programming solver that shares nothing
//! with this program. An enumeration of its 657,800 candidate corners gave the same shares.
#![forbid(unsafe_code)]

mod common;
mod run;

use std::fmt::Write as _;
use std::path::Path;
use std::time::Instant;

use fchem_cli::json::{self, Value};
use fchem_cli::limits::{ExtremumQuery, ExtremumSense, answer_rounded, finalize_raw, solve_raw};
use fchem_elements::Rational;
use run::{Ran, assert_valid, fchem};

const EIGHT: &str = r#"schema = "fchem.formulation-limits.v1"
scope = "eight synthetic ingredients with four-digit numbers"

[ingredients]
i00 = { price = "18.9", nco = "8.49", oh = "0", density = "1.121", solids = "29.06" }
i01 = { price = "9.647", nco = "0", oh = "5.157", density = "0.835", solids = "65.92" }
i02 = { price = "0.7557", nco = "0", oh = "4.57", density = "0.6236", solids = "93.31" }
i03 = { price = "15.43", nco = "0", oh = "0", density = "0.5277", solids = "83.77" }
i04 = { price = "3.206", nco = "8.175", oh = "0", density = "0.5014", solids = "20.14" }
i05 = { price = "17.49", nco = "0", oh = "4.426", density = "0.5724", solids = "98.59" }
i06 = { price = "17.51", nco = "0", oh = "5.999", density = "1.169", solids = "63.14" }
i07 = { price = "13.72", nco = "0", oh = "0", density = "0.5638", solids = "95.28" }

[limits]
index = { kind = "ratio", numerator = "nco", denominator = "oh", min = "0.9387", max = "0.9967" }
price = { kind = "average", amount = "price", max = "11.53" }
density = { kind = "average", amount = "density", min = "0.6534", max = "0.68" }
solids = { kind = "average", amount = "solids", min = "68.64" }
i00_share = { kind = "share", ingredient = "i00", min = "0.0592", max = "0.19" }
i03_share = { kind = "share", ingredient = "i03", min = "0.0896", max = "0.287" }
i04_share = { kind = "share", ingredient = "i04", min = "0.0703", max = "0.225" }
i05_share = { kind = "share", ingredient = "i05", min = "0.0877", max = "0.281" }
i06_share = { kind = "share", ingredient = "i06", min = "0.00276", max = "0.00882" }
i07_share = { kind = "share", ingredient = "i07", min = "0.0443", max = "0.142" }
"#;

fn log(stage: &str, inputs: &str, detail: String, elapsed_ms: u128) {
    common::Line {
        bead: "fc-bd-001-o8n7d",
        stage,
        detail,
        inputs: format!(
            "{{\"arguments\":{}}}",
            json::string(&format!(
                "b3:{}",
                fchem_elements::codec::document_hash(inputs).to_hex()
            ))
        ),
        outcome: "PASS",
        refusal: None,
        git_rev: None,
        elapsed_ms,
    }
    .print();
}

fn ask(name: &str, text: &str, more: &[&str]) -> Ran {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("limits-rounded");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(name);
    std::fs::write(&file, text).unwrap();
    let args = ["formulate", "limits", file.to_str().unwrap()];
    fchem(&[&args, more].concat())
}

fn float(text: &str) -> f64 {
    let value: Rational = text.parse().unwrap();
    value.numerator() as f64 / value.denominator() as f64
}

/// Name, lowest and highest value of every range of a kind.
fn ranges(payload: &Value, kind: &str) -> Vec<(String, f64, f64)> {
    let items = payload.get(kind).and_then(Value::as_array).unwrap();
    let text = |item: &Value, path: &str| item.at(path).and_then(Value::as_str).unwrap().to_owned();
    items
        .iter()
        .map(|item| {
            let end = |path| float(&text(item, path));
            (text(item, "name"), end("range.lo"), end("range.hi"))
        })
        .collect()
}

fn recipe(payload: &Value, path: &str) -> Vec<Rational> {
    let items = payload.at(path).and_then(Value::as_array).unwrap();
    let shares = items.iter().map(|item| item.get("share"));
    let shares = shares.map(|share| share.and_then(Value::as_str).unwrap().parse().unwrap());
    let shares: Vec<Rational> = shares.collect();
    let whole = shares.iter().fold(Rational::ZERO, |sum, share| {
        assert!(!share.is_negative());
        sum.checked_add(*share).unwrap()
    });
    assert_eq!(whole, Rational::ONE);
    shares
}

/// The amounts of [`EIGHT`] in this mixture, by a reading of its own: price, nco, oh, density, solids.
fn brings(shares: &[Rational]) -> [Rational; 5] {
    let rows = EIGHT
        .lines()
        .filter(|line| line.starts_with('i') && line.contains("solids"));
    let rows = rows.filter(|line| line.contains("price ="));
    let mut total = [Rational::ZERO; 5];
    let mut count = 0;
    for (row, share) in rows.zip(shares) {
        let numbers: Vec<Rational> = row
            .split('"')
            .skip(1)
            .step_by(2)
            .map(|n| n.parse().unwrap())
            .collect();
        for (sum, number) in total.iter_mut().zip(numbers) {
            *sum = sum
                .checked_add(number.checked_mul(*share).unwrap())
                .unwrap();
        }
        count += 1;
    }
    assert_eq!((count, shares.len()), (8, 8));
    total
}

fn meets_every_limit(shares: &[Rational]) {
    let q = |text: &str| text.parse::<Rational>().unwrap();
    let [price, nco, oh, density, solids] = brings(shares);
    let inside = |low: &str, value: Rational, high: &str| q(low) <= value && value <= q(high);
    assert!(price <= q("11.53") && solids >= q("68.64"), "{shares:?}");
    assert!(inside("0.6534", density, "0.68"), "{shares:?}");
    assert!(
        inside("0.9387", nco.checked_div(oh).unwrap(), "0.9967"),
        "{shares:?}"
    );
    for (at, low, high) in [
        (0, "0.0592", "0.19"),
        (3, "0.0896", "0.287"),
        (4, "0.0703", "0.225"),
        (5, "0.0877", "0.281"),
        (6, "0.00276", "0.00882"),
        (7, "0.0443", "0.142"),
    ] {
        assert!(inside(low, shares[at], high), "{at}: {shares:?}");
    }
}

#[test]
fn eight_ingredients_with_four_digits_get_their_ranges() {
    // The exact calculation cannot hold these fractions.
    let exact = solve_raw(EIGHT).and_then(|raw| finalize_raw(EIGHT, None, raw));
    assert_eq!(exact.unwrap_err().code, "FCHEM-NUM-OVERFLOW");

    let ran = ask("eight.toml", EIGHT, &[]);
    let elapsed_ms = ran.elapsed_ms;
    assert_eq!(ran.exit, 0, "{}", ran.line);
    let payload = ran.payload();
    assert_eq!(ran.text("payload.certificate.kind"), Some("rounded_bounds"));
    meets_every_limit(&recipe(payload, "recipe"));
    // Name, lowest, highest, and the last place that the answer prints. It counts eight digits from the largest number in
    // the sum.
    let shares = [
        ("i00", 0.0592, 0.19, 1e-8),
        ("i01", 0.0, 0.268_041_574, 1e-8),
        ("i02", 0.035_111_030, 0.482_561_615, 1e-8),
        ("i03", 0.0896, 0.287, 1e-8),
        ("i04", 0.0703, 0.211_710_199, 1e-8),
        ("i05", 0.0877, 0.281, 1e-8),
        ("i06", 0.002_76, 0.008_82, 1e-8),
        ("i07", 0.0443, 0.142, 1e-8),
    ];
    let amounts = [
        ("density", 0.6534, 0.68, 1e-7),
        ("nco", 1.640_025_756, 2.584_410_668, 1e-7),
        ("oh", 1.705_307_449, 2.656_528_506, 1e-7),
        ("price", 6.905_101_832, 11.53, 1e-6),
        ("solids", 68.64, 77.775_985_618, 1e-6),
    ];
    let compare = |kind: &str, wanted: &[(&str, f64, f64, f64)]| {
        let got = ranges(payload, kind);
        assert_eq!(got.len(), wanted.len());
        for ((name, low, high), (want, least, most, place)) in got.iter().zip(wanted) {
            assert_eq!(name, want);
            // Outwards: one step of the last place for the rounding, and less than another for the weights of the proof.
            let slack = 2.0 * place;
            assert!(
                (least - slack..=least + 1e-9).contains(low),
                "{name}: {low} for {least}"
            );
            assert!(
                (most - 1e-9..=most + slack).contains(high),
                "{name}: {high} for {most}"
            );
        }
    };
    compare("ingredient_ranges", &shares);
    compare("amount_ranges", &amounts);
    compare("ratio_ranges", &[("index", 0.9387, 0.9967, 1e-8)]);

    let mut lines = vec![ran.line.clone()];
    for (option, name, want) in [
        ("--lowest", "price", 6.905_101_832),
        ("--highest", "i02", 0.482_561_615),
        ("--highest", "index", 0.9967),
    ] {
        let ran = ask("eight.toml", EIGHT, &[option, name]);
        assert_eq!(ran.exit, 0, "{}", ran.line);
        let mix = recipe(ran.payload(), "extremum.recipe");
        meets_every_limit(&mix);
        let value = float(ran.text("payload.extremum.value").unwrap());
        assert!(
            (value - want).abs() < 2e-4 * want,
            "{name}: {value} for {want}"
        );
        let own = match name {
            "price" => brings(&mix)[0],
            "i02" => mix[2],
            _ => brings(&mix)[1].checked_div(brings(&mix)[2]).unwrap(),
        };
        assert_eq!(own.to_string(), ran.text("payload.extremum.value").unwrap());
        lines.push(ran.line);
    }
    assert_valid(&lines);
    log("rounded-eight", EIGHT, "\"exit\":0".to_owned(), elapsed_ms);
}

#[test]
fn a_conflict_names_the_nearest_bounds() {
    let tight = EIGHT.replace("max = \"11.53\"", "max = \"6.5\"");
    assert_ne!(tight, EIGHT);
    let ran = ask("tight.toml", &tight, &["--lowest", "price"]);
    let elapsed_ms = ran.elapsed_ms;
    assert_eq!(ran.exit, 0, "{}", ran.line);
    assert_eq!(ran.text("payload.status"), Some("infeasible"));
    assert_eq!(ran.text("payload.certificate.kind"), Some("rounded_bounds"));
    let conflicts = ran
        .payload()
        .get("conflicts")
        .and_then(Value::as_array)
        .unwrap();
    let text =
        |item: &Value, field: &str| item.get(field).and_then(Value::as_str).unwrap().to_owned();
    let mut named: Vec<(String, String)> = conflicts
        .iter()
        .map(|item| (text(item, "limit"), text(item, "bound")))
        .collect();
    named.sort();
    let wanted = [
        ("density", "min", Some(0.637_263_176)),
        ("i03_share", "min", Some(0.062_918_242)),
        ("i05_share", "min", Some(0.065_143_961)),
        ("i07_share", "min", Some(0.012_063_263)),
        ("index", "min", None),
        ("price", "max", Some(6.905_101_832)),
    ];
    let names: Vec<_> = wanted
        .iter()
        .map(|(limit, side, _)| ((*limit).to_owned(), (*side).to_owned()))
        .collect();
    assert_eq!(named, names);
    let mut lines = vec![ran.line.clone()];
    for (limit, side, nearest) in wanted {
        let item = conflicts
            .iter()
            .find(|item| text(item, "limit") == limit)
            .unwrap();
        assert_eq!(item.get("enough"), Some(&Value::Bool(true)));
        let (now, bound) = (text(item, "current_bound"), text(item, "restored_bound"));
        let [now, moved, change] = [now, bound.clone(), text(item, "required_change")]
            .map(|text| text.parse::<Rational>().unwrap());
        let moves = moved.checked_sub(now).unwrap();
        let moves = if side == "min" {
            moves.checked_neg().unwrap()
        } else {
            moves
        };
        assert!(moves == change && change > Rational::ZERO, "{limit}");
        if let Some(nearest) = nearest {
            assert!(
                (float(&bound) - nearest).abs() < 1e-6 * nearest.max(1.0),
                "{limit}: {bound}"
            );
        }
        // With this bound there is a recipe. With 1% less of the change there is none.
        let line = tight
            .lines()
            .find(|line| line.starts_with(&format!("{limit} =")))
            .unwrap();
        let old = line
            .split(&format!("{side} = \""))
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        let with = |bound: Rational| {
            let new = line.replace(
                &format!("{side} = \"{old}\""),
                &format!("{side} = \"{bound}\""),
            );
            tight.replace(line, &new)
        };
        let enough = ask("moved.toml", &with(moved), &[]);
        assert_eq!(
            enough.text("payload.status"),
            Some("feasible"),
            "{}",
            enough.line
        );
        let short = change.checked_mul(Rational::new(99, 100).unwrap()).unwrap();
        let short = if side == "min" {
            now.checked_sub(short)
        } else {
            now.checked_add(short)
        };
        let not_enough = ask("short.toml", &with(short.unwrap()), &[]);
        assert_eq!(
            not_enough.text("payload.status"),
            Some("infeasible"),
            "{}",
            not_enough.line
        );
        lines.extend([enough.line, not_enough.line]);
    }
    assert_valid(&lines);
    log(
        "rounded-conflict",
        &tight,
        format!("\"conflicts\":{}", named.len()),
        elapsed_ms,
    );
}

struct Rng(u64);

impl Rng {
    fn below(&mut self, bound: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) % bound
    }
}

/// Three to five ingredients with whole numbers, and limits around a mixture of them, sometimes too tight.
fn question(rng: &mut Rng) -> String {
    let count = 3 + rng.below(3);
    let mut text =
        "schema = \"fchem.formulation-limits.v1\"\nscope = \"random\"\n[ingredients]\n".to_owned();
    let mut weights = Vec::new();
    let mut rows = Vec::new();
    for at in 0..count {
        let row = [1 + rng.below(20), rng.below(9), 1 + rng.below(9)];
        let _ = writeln!(
            text,
            "x{at} = {{ cost = \"{}\", up = \"{}\", down = \"{}\" }}",
            row[0], row[1], row[2]
        );
        rows.push(row);
        weights.push(1 + rng.below(9));
    }
    let whole: u64 = weights.iter().sum();
    let total = |k: usize| {
        rows.iter()
            .zip(&weights)
            .map(|(row, weight)| row[k] * weight)
            .sum::<u64>()
    };
    let _ = writeln!(text, "[limits]");
    let wide = 8 + rng.below(5);
    let _ = writeln!(
        text,
        "cost = {{ kind = \"average\", amount = \"cost\", max = \"{}/{}\" }}",
        total(0) * wide,
        whole * 10
    );
    let _ = writeln!(
        text,
        "index = {{ kind = \"ratio\", numerator = \"up\", denominator = \"down\", scale = \"100\", min = \"{}/{}\", max = \"{}/{}\" }}",
        total(1) * 90,
        total(2),
        total(1) * 100 + 10,
        total(2),
    );
    let _ = writeln!(
        text,
        "x0_share = {{ kind = \"share\", ingredient = \"x0\", min = \"{}/{}\" }}",
        weights[0],
        whole * 2
    );
    text
}

/// Two calculations with nothing in common but the reader: exact simplex, and search with checked bounds.
#[test]
fn rounded_and_exact_answers_agree_on_small_questions() {
    let began = Instant::now();
    let mut rng = Rng(0x05_0071_u64);
    let query = ExtremumQuery {
        sense: ExtremumSense::Lowest,
        target: "cost".to_owned(),
    };
    let (mut feasible, mut infeasible, mut unanswered) = (0, 0, 0);
    for case in 0..300 {
        let text = question(&mut rng);
        let exact = solve_raw(&text).and_then(|raw| finalize_raw(&text, Some(&query), raw));
        let Ok(exact) = exact else {
            assert_eq!(exact.unwrap_err().code, "FCHEM-NUM-OVERFLOW", "{text}");
            continue;
        };
        let Some(rounded) = answer_rounded(&text, Some(&query)) else {
            unanswered += 1;
            continue;
        };
        let (exact, rounded) = (
            Value::parse(&exact).unwrap(),
            Value::parse(&rounded.unwrap()).unwrap(),
        );
        let status = |value: &Value| {
            value
                .get("status")
                .and_then(Value::as_str)
                .unwrap()
                .to_owned()
        };
        assert_eq!(status(&exact), status(&rounded), "case {case}\n{text}");
        if status(&exact) == "infeasible" {
            infeasible += 1;
            continue;
        }
        feasible += 1;
        for kind in ["ingredient_ranges", "amount_ranges", "ratio_ranges"] {
            for (want, got) in ranges(&exact, kind).iter().zip(ranges(&rounded, kind)) {
                assert_eq!(want.0, got.0);
                let slack = 1e-6 * want.2.abs().max(1.0);
                assert!(
                    got.1 <= want.1 + 1e-12 * want.1.abs() && want.1 - got.1 < slack,
                    "case {case}: {want:?} {got:?}\n{text}"
                );
                assert!(
                    got.2 >= want.2 - 1e-12 * want.2.abs() && got.2 - want.2 < slack,
                    "case {case}: {want:?} {got:?}\n{text}"
                );
            }
        }
        let value =
            |answer: &Value| float(answer.at("extremum.value").and_then(Value::as_str).unwrap());
        let (want, got) = (value(&exact), value(&rounded));
        assert!(
            got >= want - 1e-12 && got - want < 1e-3,
            "case {case}: {want} {got}\n{text}"
        );
    }
    println!(
        "{feasible} with recipes, {infeasible} without, {unanswered} without a checked answer"
    );
    assert!(feasible > 150 && infeasible > 15 && unanswered < 15);
    log(
        "rounded-against-exact",
        "seed:5242993",
        format!("\"feasible\":{feasible},\"infeasible\":{infeasible},\"unanswered\":{unanswered}"),
        began.elapsed().as_millis(),
    );
}

#[test]
fn what_cannot_be_checked_stays_refused() {
    // A third of `a` and nothing else has no decimals, and the numbers are too long for the exact way.
    let long = "170141183460469231731687303715884105727";
    let text = format!(
        "schema = \"fchem.formulation-limits.v1\"\nscope = \"long\"\n[ingredients]\na = {{ x = \"1/{long}\" }}\nb = {{ x = \"3/{}\" }}\n[limits]\nx = {{ kind = \"average\", amount = \"x\", max = \"2/{long}\" }}\n",
        "170141183460469231731687303715884105723",
    );
    let ran = ask("long.toml", &text, &[]);
    assert_eq!(
        (ran.exit, ran.code()),
        (2, "FCHEM-NUM-OVERFLOW"),
        "{}",
        ran.line
    );
    assert_valid(&[ran.line]);
}

#[test]
fn a_percentage_is_not_taken_for_a_share() {
    for (old, new, share) in [
        ("max = \"0.19\"", "max = \"19\"", "19"),
        ("min = \"0.0592\"", "min = \"-0.0592\"", "-37/625"),
    ] {
        let text = EIGHT.replacen(old, new, 1);
        assert_ne!(text, EIGHT);
        let ran = ask("percent.toml", &text, &[]);
        assert_eq!((ran.exit, ran.code()), (1, "FCHEM-IO-SCHEMA-INVALID"));
        let what = ran.text("refusal.what").unwrap();
        assert!(
            what.contains("limits.i00_share") && what.contains(&format!("a share of {share},")),
            "{what}"
        );
        assert_valid(&[ran.line]);
    }
}

fn eight_with_amount(name: &str, values: [&str; 8], limit_line: &str) -> String {
    let mut out = String::new();
    for line in EIGHT.lines() {
        if let Some(rest) = line.strip_prefix("i0")
            && let Some(idx) = rest.as_bytes().first().and_then(|b| b.checked_sub(b'0'))
            && usize::from(idx) < values.len()
            && line.contains("price =")
        {
            let inserted = line.replacen(
                " }",
                &format!(", {name} = \"{}\" }}", values[usize::from(idx)]),
                1,
            );
            out.push_str(&inserted);
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    out.push_str(limit_line);
    out.push('\n');
    out
}

fn exact_ratio(coeffs: [&str; 8], shares: &[Rational]) -> Rational {
    let num = coeffs
        .iter()
        .zip(shares)
        .fold(Rational::ZERO, |sum, (text, share)| {
            let coeff: Rational = text.parse().unwrap();
            sum.checked_add(coeff.checked_mul(*share).unwrap()).unwrap()
        });
    num.checked_div(brings(shares)[2]).unwrap()
}

#[test]
fn ratio_reaching_zero_gets_its_rounded_range_and_extremum() {
    let add = ["0", "1.5", "0", "0", "0", "0", "0", "0"];
    let doc = eight_with_amount(
        "add",
        add,
        "add_to_oh = { kind = \"ratio\", numerator = \"add\", denominator = \"oh\", max = \"0.20\" }",
    );
    let exact = solve_raw(&doc).and_then(|raw| finalize_raw(&doc, None, raw));
    assert_eq!(exact.unwrap_err().code, "FCHEM-NUM-OVERFLOW");

    let ran = ask("zero-ratio.toml", &doc, &[]);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    let payload = ran.payload();
    assert_eq!(ran.text("payload.certificate.kind"), Some("rounded_bounds"));
    let base_mix = recipe(payload, "recipe");
    meets_every_limit(&base_mix);
    assert!(exact_ratio(add, &base_mix) <= "0.20".parse().unwrap());

    let got = ranges(payload, "ratio_ranges");
    let (_, lo, hi) = got.iter().find(|(name, ..)| name == "add_to_oh").unwrap();
    assert!(
        (-2e-7..=1e-12).contains(lo),
        "add_to_oh lo={lo}, expected 0"
    );
    assert!(
        (0.20 - 1e-9..=0.20 + 2e-7).contains(hi),
        "add_to_oh hi={hi}, expected 0.20"
    );
    let raw_ratios = payload
        .get("ratio_ranges")
        .and_then(Value::as_array)
        .unwrap();
    let add_entry = raw_ratios
        .iter()
        .find(|item| item.at("name").and_then(Value::as_str) == Some("add_to_oh"))
        .unwrap();
    assert_eq!(add_entry.at("range.lo").and_then(Value::as_str), Some("0"));

    let mut lines = vec![ran.line];
    for (option, want, tol) in [("--lowest", 0.0, 1e-5), ("--highest", 0.20, 2e-4 * 0.20)] {
        let ran = ask("zero-ratio.toml", &doc, &[option, "add_to_oh"]);
        assert_eq!(ran.exit, 0, "{}", ran.line);
        let mix = recipe(ran.payload(), "extremum.recipe");
        meets_every_limit(&mix);
        let own = exact_ratio(add, &mix);
        assert!(own >= Rational::ZERO && own <= "0.20".parse().unwrap());
        assert_eq!(own.to_string(), ran.text("payload.extremum.value").unwrap());
        let val = float(ran.text("payload.extremum.value").unwrap());
        assert!((val - want).abs() <= tol, "{option}: {val} for {want}");
        lines.push(ran.line);
    }

    // Infeasible upper bound below 0 restores to 0 cleanly.
    let impossible = eight_with_amount(
        "add",
        add,
        "add_to_oh = { kind = \"ratio\", numerator = \"add\", denominator = \"oh\", max = \"-0.1\" }",
    );
    let ran = ask("zero-ratio-conflict.toml", &impossible, &[]);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    assert_eq!(ran.text("payload.status"), Some("infeasible"));
    assert_eq!(ran.text("payload.certificate.kind"), Some("rounded_bounds"));
    let conflicts = ran
        .payload()
        .get("conflicts")
        .and_then(Value::as_array)
        .unwrap();
    let item = conflicts
        .iter()
        .find(|item| item.get("limit").and_then(Value::as_str) == Some("add_to_oh"))
        .unwrap();
    assert_eq!(item.get("bound").and_then(Value::as_str), Some("max"));
    assert_eq!(item.get("direction").and_then(Value::as_str), Some("raise"));
    assert_eq!(item.get("enough"), Some(&Value::Bool(true)));
    assert_eq!(
        item.get("restored_bound").and_then(Value::as_str),
        Some("0")
    );
    assert_eq!(
        item.get("required_change").and_then(Value::as_str),
        Some("1/10")
    );
    lines.push(ran.line);

    let restored = impossible.replace("max = \"-0.1\"", "max = \"0\"");
    let ok = ask("zero-ratio-restored.toml", &restored, &[]);
    assert_eq!(ok.exit, 0, "{}", ok.line);
    assert_eq!(ok.text("payload.status"), Some("feasible"));
    lines.push(ok.line);
    assert_valid(&lines);
}

#[test]
fn negative_ratio_ranges_and_conflict_restoration_work_in_rounded_mode() {
    // HiGHS reference bounds on EIGHT for delta / oh: [-0.260_538_644_598, 0.271_557_025_806].
    let delta = ["2.0", "-3.5", "-1.2", "1.5", "-0.5", "0.4", "-2.0", "0.8"];
    let hi_lo = -0.260_538_644_598;
    let hi_hi = 0.271_557_025_806;

    // Case A: ratio range straddling zero.
    let doc_wide = eight_with_amount(
        "delta",
        delta,
        "delta_ratio = { kind = \"ratio\", numerator = \"delta\", denominator = \"oh\", min = \"-2\", max = \"2\" }",
    );
    let exact = solve_raw(&doc_wide).and_then(|raw| finalize_raw(&doc_wide, None, raw));
    assert_eq!(exact.unwrap_err().code, "FCHEM-NUM-OVERFLOW");

    let ran = ask("neg-ratio-wide.toml", &doc_wide, &[]);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    assert_eq!(ran.text("payload.certificate.kind"), Some("rounded_bounds"));
    let got = ranges(ran.payload(), "ratio_ranges");
    let (_, lo, hi) = got.iter().find(|(name, ..)| name == "delta_ratio").unwrap();
    assert!(
        (hi_lo - 2e-7..=hi_lo + 1e-9).contains(lo),
        "wide lo={lo} for {hi_lo}"
    );
    assert!(
        (hi_hi - 1e-9..=hi_hi + 2e-7).contains(hi),
        "wide hi={hi} for {hi_hi}"
    );
    let mut lines = vec![ran.line];

    for (option, want) in [("--lowest", hi_lo), ("--highest", hi_hi)] {
        let ran = ask("neg-ratio-wide.toml", &doc_wide, &[option, "delta_ratio"]);
        assert_eq!(ran.exit, 0, "{}", ran.line);
        let mix = recipe(ran.payload(), "extremum.recipe");
        meets_every_limit(&mix);
        let own = exact_ratio(delta, &mix);
        assert_eq!(own.to_string(), ran.text("payload.extremum.value").unwrap());
        let val = float(ran.text("payload.extremum.value").unwrap());
        assert!(
            (val - want).abs() < 2e-4 * want.abs(),
            "{option}: {val} for {want}"
        );
        lines.push(ran.line);
    }

    // Case B: strictly negative ratio range [-0.260_538_644_598, -0.1].
    let doc_neg = eight_with_amount(
        "delta",
        delta,
        "delta_ratio = { kind = \"ratio\", numerator = \"delta\", denominator = \"oh\", max = \"-0.1\" }",
    );
    let ran = ask(
        "neg-ratio-strict.toml",
        &doc_neg,
        &["--highest", "delta_ratio"],
    );
    assert_eq!(ran.exit, 0, "{}", ran.line);
    assert_eq!(ran.text("payload.certificate.kind"), Some("rounded_bounds"));
    let got = ranges(ran.payload(), "ratio_ranges");
    let (_, lo, hi) = got.iter().find(|(name, ..)| name == "delta_ratio").unwrap();
    assert!(
        (hi_lo - 2e-7..=hi_lo + 1e-9).contains(lo),
        "strict lo={lo} for {hi_lo}"
    );
    assert!(
        (-0.1 - 1e-9..=-0.1 + 2e-7).contains(hi),
        "strict hi={hi} for -0.1"
    );
    let mix = recipe(ran.payload(), "extremum.recipe");
    meets_every_limit(&mix);
    let own = exact_ratio(delta, &mix);
    assert!(own <= "-0.1".parse().unwrap());
    assert_eq!(own.to_string(), ran.text("payload.extremum.value").unwrap());
    let val = float(ran.text("payload.extremum.value").unwrap());
    assert!((val + 0.1).abs() < 2e-4, "strict highest: {val}");
    lines.push(ran.line);

    // Case C: infeasible negative upper bound (-0.5) restores to ~ -0.260_538_644_598.
    let doc_conflict = eight_with_amount(
        "delta",
        delta,
        "delta_ratio = { kind = \"ratio\", numerator = \"delta\", denominator = \"oh\", max = \"-0.5\" }",
    );
    let ran = ask("neg-ratio-conflict.toml", &doc_conflict, &[]);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    assert_eq!(ran.text("payload.status"), Some("infeasible"));
    assert_eq!(ran.text("payload.certificate.kind"), Some("rounded_bounds"));
    let conflicts = ran
        .payload()
        .get("conflicts")
        .and_then(Value::as_array)
        .unwrap();
    let item = conflicts
        .iter()
        .find(|item| item.get("limit").and_then(Value::as_str) == Some("delta_ratio"))
        .unwrap();
    assert_eq!(item.get("bound").and_then(Value::as_str), Some("max"));
    assert_eq!(item.get("direction").and_then(Value::as_str), Some("raise"));
    assert_eq!(item.get("enough"), Some(&Value::Bool(true)));
    let now: Rational = item
        .get("current_bound")
        .and_then(Value::as_str)
        .unwrap()
        .parse()
        .unwrap();
    let restored_text = item.get("restored_bound").and_then(Value::as_str).unwrap();
    let moved: Rational = restored_text.parse().unwrap();
    let change: Rational = item
        .get("required_change")
        .and_then(Value::as_str)
        .unwrap()
        .parse()
        .unwrap();
    assert_eq!(moved.checked_sub(now).unwrap(), change);
    assert!(change > Rational::ZERO);
    assert!(
        (float(restored_text) - hi_lo).abs() < 1e-6,
        "restored={restored_text} for {hi_lo}"
    );
    lines.push(ran.line);

    let enough = ask(
        "neg-ratio-restored.toml",
        &doc_conflict.replace("max = \"-0.5\"", &format!("max = \"{moved}\"")),
        &[],
    );
    assert_eq!(
        enough.text("payload.status"),
        Some("feasible"),
        "{}",
        enough.line
    );
    let short = now
        .checked_add(change.checked_mul(Rational::new(99, 100).unwrap()).unwrap())
        .unwrap();
    let not_enough = ask(
        "neg-ratio-short.toml",
        &doc_conflict.replace("max = \"-0.5\"", &format!("max = \"{short}\"")),
        &[],
    );
    assert_eq!(
        not_enough.text("payload.status"),
        Some("infeasible"),
        "{}",
        not_enough.line
    );
    lines.extend([enough.line, not_enough.line]);
    assert_valid(&lines);
}
