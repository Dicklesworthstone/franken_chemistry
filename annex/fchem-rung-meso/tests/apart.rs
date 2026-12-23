//! FW-81.04: which measurements tell listed alternatives apart, and which pairs nothing tells apart.

use fchem_elements::Rational;
use fchem_rung_meso::decide_touch::apart::{Apart, apart};
use fchem_rung_meso::decide_touch::joint::together;
use fchem_rung_meso::decide_touch::{Study, Verdict};
use fchem_rung_meso::handoff::{Fault, Handoff, Record, Resolved};

const EXAMPLE: &str = include_str!("../../fchem-cli/examples/inputs/duty/assumed-lots.toml");

fn read(more: &str) -> Record {
    Record::read(&format!("{EXAMPLE}\n{more}")).unwrap()
}

fn alternative(name: &str, melting: &str, supercooling: &str) -> String {
    format!(
        "[alternative.{name}]\nsource = \"test\"\nvalues = [{{ evidence = \"new-melting\", value = \"{melting}\", unit = \"degC\" }}, {{ evidence = \"new-supercooling\", value = \"{supercooling}\", unit = \"K\" }}]\n"
    )
}

/// A planned measurement of the new lot, with its own and its shared half-width.
fn measurement(name: &str, property: &str, own: &str, shared: Option<&str>) -> String {
    let (basis, unit) = match property {
        "fusion-heat" => ("per = \"pcm\"", "J/g"),
        _ => ("endpoint = \"midpoint\"", "K"),
    };
    let width = |half: &str, more: &str| {
        format!(
            "{{ half_width = \"{half}\", unit = \"{unit}\", means = \"range\", source = \"test\"{more} }}"
        )
    };
    let mut errors = vec![width(own, "")];
    errors.extend(shared.map(|half| width(half, ", shared = \"scale\"")));
    format!(
        "[measurement.{name}]\nlot = \"new\"\nproperty = \"{property}\"\n{basis}\nerror = [{}]\n",
        errors.join(", ")
    )
}

fn materials(record: &Record) -> Vec<(Resolved, Verdict)> {
    let study = Study::published().unwrap();
    let mut out = Vec::new();
    for alternative in &record.alternatives {
        match record.with(alternative).resolve(None).unwrap() {
            Handoff::Ready(one) => {
                let verdict = study.joint(&one).unwrap().all.verdict;
                out.push((*one, verdict));
            }
            Handoff::Needs(needs) => panic!("{needs:?}"),
        }
    }
    out
}

fn ask(more: &[String]) -> (Vec<Verdict>, Apart) {
    let record = read(&more.concat());
    let materials = materials(&record);
    let found = apart(&materials, &record.planned).unwrap();
    (materials.into_iter().map(|(_, v)| v).collect(), found)
}

const YES: Verdict = Verdict::Satisfied;
const NO: Verdict = Verdict::Violated;

/// 27 °C freezing at 25 °C holds. 27 °C freezing at 21 °C gives too little back.
fn two() -> Vec<String> {
    vec![
        alternative("deep", "27", "6"),
        alternative("mild", "27", "2"),
    ]
}

#[test]
fn a_measurement_that_reads_the_difference_is_enough_and_others_are_left_out() {
    let mut record = two();
    record.push(measurement("heat", "fusion-heat", "1", None));
    record.push(measurement("cooling", "supercooling", "0.5", None));
    let (verdicts, found) = ask(&record);
    assert_eq!(verdicts, [NO, YES]);
    assert_eq!(together(verdicts), Verdict::Indeterminate);
    assert_eq!(found.opposed, [[0, 1]]);
    // Measurements are in the order of their names: cooling, heat.
    assert_eq!(found.by, [vec![0]]);
    assert!(found.left.is_empty());
}

#[test]
fn readings_that_can_coincide_tell_nothing_apart() {
    // The two are 4 K apart. Each may be 0.5 K off by the record, and each reading by its own error.
    for (own, told) in [("1.49", true), ("1.5", false), ("2", false)] {
        let mut record = two();
        record.push(measurement("cooling", "supercooling", own, None));
        let (_, found) = ask(&record);
        assert_eq!(found.by.is_empty(), !told, "{own}");
        assert_eq!(found.left.is_empty(), told, "{own}");
    }
    // Without any measurement the pair is still listed.
    let (_, found) = ask(&two());
    assert_eq!((found.left, found.by.len()), (vec![[0, 1]], 0));
}

#[test]
fn two_readings_with_one_scale_tell_more_than_each_alone() {
    // The scale may be 5 K off, but by the same amount in both readings, so their difference is good.
    let mut record = two();
    record.push(measurement("dsc-cooling", "freezing", "0.1", Some("5")));
    record.push(measurement("dsc-heating", "melting", "0.1", Some("5")));
    let (_, found) = ask(&record);
    assert_eq!(found.by, [vec![0, 1]]);

    // Two instruments, each 5 K off in its own way.
    let two_scales = record
        .concat()
        .replacen("shared = \"scale\"", "shared = \"other\"", 1);
    let (_, found) = ask(&[two_scales]);
    assert!(found.by.is_empty());
    assert_eq!(found.left, [[0, 1]]);
}

#[test]
fn the_named_set_is_the_smallest_and_each_part_of_it_is_needed() {
    let mut record = vec![
        alternative("cold", "23.2", "2"),
        alternative("deep", "27", "6"),
        alternative("mild", "27", "2"),
    ];
    record.push(measurement("cooling", "supercooling", "0.2", None));
    record.push(measurement("heat", "fusion-heat", "1", None));
    record.push(measurement("heating", "melting", "0.2", None));
    let (verdicts, found) = ask(&record);
    assert_eq!(verdicts, [NO, NO, YES]);
    // Two that agree need not be told apart.
    assert_eq!(found.opposed, [[0, 2], [1, 2]]);
    assert_eq!(found.by, [vec![0, 2]]);
    for keep in ["cooling", "heating"] {
        let one: Vec<String> = record
            .iter()
            .filter(|text| !text.contains("[measurement.") || text.contains(&format!(".{keep}]")))
            .cloned()
            .collect();
        assert_eq!(ask(&one).1.left.len(), 1, "{keep}");
    }
}

#[test]
fn alternatives_replace_values_and_keep_errors() {
    let record = read(&two().concat());
    let deep = record.with(&record.alternatives[0]);
    let entry = |record: &Record, id: &str| {
        let found = record.evidence.iter().find(|e| e.id == id);
        found.unwrap().clone()
    };
    let (old, new) = (
        entry(&record, "new-supercooling"),
        entry(&deep, "new-supercooling"),
    );
    assert_eq!(
        (old.value, new.value),
        (Rational::integer(2), Rational::integer(6))
    );
    assert_eq!(
        (old.widths, old.lot, old.sample),
        (new.widths, new.lot, new.sample)
    );
    assert!(deep.alternatives.is_empty());
    assert_ne!(
        record.meaning_blake3(),
        Record::read(EXAMPLE).unwrap().meaning_blake3()
    );
}

#[test]
fn a_list_that_is_no_choice_is_refused() {
    let refused = |more: &[String], said: &str| {
        let text = format!("{EXAMPLE}\n{}", more.concat());
        let fault = Record::read(&text).unwrap_err();
        assert!(fault.to_string().contains(said), "{fault}");
        fault
    };
    refused(&two()[..1], "not two or more");
    let same = [alternative("a", "27", "2"), alternative("b", "27.0", "2")];
    refused(&same, "not two or more");
    // One names the supercooling and the other does not, so the second would silently keep the first value.
    let short = "[alternative.short]\nsource = \"test\"\nvalues = [{ evidence = \"new-melting\", value = \"300.15\", unit = \"K\" }]\n";
    refused(&[two()[0].clone(), short.to_owned()], "not two or more");
    let mut strange = two();
    strange[1] = strange[1].replace("new-melting", "melting");
    let fault = refused(&strange, "does not have");
    assert!(matches!(fault, Fault::Refused(_)));

    let with = |text: String| [two(), vec![text]].concat();
    let exact = measurement("cooling", "supercooling", "0", None);
    refused(&with(exact), "above zero");
    let onset = measurement("dsc", "melting", "0.1", None).replace("midpoint", "onset");
    refused(&with(onset), "would not read what the table uses");
    let vague =
        measurement("dsc", "melting", "0.1", None).replace("\"range\"", "\"standard-deviation\"");
    refused(&with(vague), "no known range");
    let many: Vec<String> = (0..9)
        .map(|i| measurement(&format!("m{i}"), "melting", "0.1", None))
        .collect();
    refused(&with(many.concat()), "more than 8");
}

#[test]
fn two_temperatures_of_one_lot_also_give_their_difference() {
    // The melting point is a kelvin off either way, and it moves both temperatures. So neither reading alone tells
    // 2.7 K of supercooling from 5.1 K, and the two together do: their difference is at most 0.5 K off.
    let base = EXAMPLE.to_owned();
    let entry = |text: &str, id: &str, old: &str, new: &str| {
        let at = text.find(&format!("[evidence.{id}]")).unwrap();
        let (head, tail) = text.split_at(at);
        assert!(tail.contains(old), "{id}: {old}");
        head.to_owned() + &tail.replacen(old, new, 1)
    };
    let half = |text: &str, id: &str| {
        let at = text.find(&format!("[evidence.{id}]")).unwrap();
        let from = at + text[at..].find("half_width = ").unwrap();
        let to = from + text[from..].find(',').unwrap();
        text[from..to].to_owned()
    };
    let melting = half(&base, "new-melting");
    let base = entry(&base, "new-melting", &melting, "half_width = \"1\"");
    let cold = half(&base, "new-supercooling");
    let base = entry(&base, "new-supercooling", &cold, "half_width = \"0\"");
    let ask = |planned: &[String]| {
        let more = [
            alternative("mild", "27", "2.7"),
            alternative("deep", "27", "5.1"),
        ];
        let text = format!("{base}\n{}{}", more.concat(), planned.concat());
        let record = Record::read(&text).unwrap();
        // This is about the readings. The verdicts are set, so that the pair is always opposed.
        let mut materials = materials(&record);
        (materials[0].1, materials[1].1) = (NO, YES);
        apart(&materials, &record.planned).unwrap()
    };
    let plan = |name: &str, property: &str, own: &str| measurement(name, property, own, None);
    let heating = plan("heating", "melting", "0.25");
    let cooling = plan("cooling", "freezing", "0.25");
    assert_eq!(ask(&[cooling.clone(), heating.clone()]).by, [vec![0, 1]]);
    for one in [&cooling, &heating] {
        assert_eq!(ask(std::slice::from_ref(one)).left, [[0, 1]], "{one}");
    }
    // The two differ by 2.4 K. Two differences that are each up to 1.2 K off can be equal.
    for (own, told) in [("0.59", true), ("0.6", false)] {
        let found = ask(&[
            plan("cooling", "freezing", own),
            plan("heating", "melting", own),
        ]);
        assert_eq!(found.by.is_empty(), !told, "{own}");
    }
}
