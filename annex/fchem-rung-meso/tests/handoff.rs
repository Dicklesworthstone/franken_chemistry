//! FW-81.02: a record of lots, endpoints and errors gives the inputs of the foam questions, or names what is missing.

use fchem_elements::{Rational, RefusalCode};
use fchem_rung_meso::handoff::{
    Fault, Freezing, Handoff, Need, Property, Record, Resolved, Screen, celsius, needs_after,
};
use fchem_rung_meso::melting_neighbour::RULE;

const EXAMPLE: &str = include_str!("../../fchem-cli/examples/inputs/duty/assumed-lots.toml");

fn n(text: &str) -> Rational {
    text.parse().unwrap()
}

/// `text` with one change. The old text must be there exactly once after `mark`.
fn after(text: &str, mark: &str, old: &str, new: &str) -> String {
    let at = text.find(mark).unwrap_or_else(|| panic!("no {mark:?}"));
    let (head, tail) = text.split_at(at);
    assert!(tail.contains(old), "no {old:?} after {mark:?}");
    head.to_owned() + &tail.replacen(old, new, 1)
}

fn entry(id: &str) -> String {
    format!(".{id}]")
}

fn change(id: &str, old: &str, new: &str) -> String {
    after(EXAMPLE, &entry(id), old, new)
}

/// The record without one of its tables.
fn without(text: &str, id: &str) -> String {
    let parts: Vec<&str> = text.split("\n[").collect();
    let kept: Vec<&str> = parts
        .iter()
        .copied()
        .filter(|part| !part.contains(&entry(id)))
        .collect();
    assert_eq!(kept.len() + 1, parts.len(), "{id}");
    kept.join("\n[")
}

fn ready(text: &str, screen: Option<&Screen>) -> Resolved {
    match Record::read(text).unwrap().resolve(screen).unwrap() {
        Handoff::Ready(resolved) => *resolved,
        Handoff::Needs(needs) => panic!("{needs:?}"),
    }
}

fn needs(text: &str, screen: Option<&Screen>) -> Vec<Need> {
    match Record::read(text).unwrap().resolve(screen).unwrap() {
        Handoff::Needs(needs) => needs,
        Handoff::Ready(resolved) => panic!("{resolved:?}"),
    }
}

/// The only thing that is missing.
fn need(text: &str, screen: Option<&Screen>) -> Need {
    let mut needs = needs(text, screen);
    assert_eq!(needs.len(), 1, "{needs:?}");
    needs.remove(0)
}

fn fault(text: &str, screen: Option<&Screen>) -> Fault {
    match Record::read(text) {
        Err(fault) => fault,
        Ok(record) => record.resolve(screen).unwrap_err(),
    }
}

/// The record contradicts itself, and the message says `why`.
fn malformed(text: &str, why: &str) {
    let fault = fault(text, None);
    assert!(matches!(fault, Fault::Record { .. }), "{fault:?}");
    assert!(fault.to_string().contains(why), "{fault}");
}

fn refused(text: &str, screen: Option<&Screen>, code: RefusalCode, why: &str) {
    let Fault::Refused(refusal) = fault(text, screen) else {
        panic!("not a typed refusal")
    };
    assert_eq!(refusal.code, code, "{refusal}");
    assert!(refusal.reason.contains(why), "{refusal}");
}

/// Dodecanol from its two neighbours at made-up temperatures.
fn screen() -> Screen {
    Screen {
        structure: "alcohol:12".parse().unwrap(),
        tm_k: n("299.5"),
        if_references_are_off_k: [n("299"), n("300")],
        worst_past_error_k: n("5.03"),
        exploratory: false,
        references: Vec::new(),
        command: Vec::new(),
        result_blake3: "b3:00".to_owned(),
        rule_blake3: format!("b3:{}", RULE.blake3),
        limitations: Vec::new(),
    }
}

/// The new lot is dodecanol, and its melting point is carried over from the screen.
fn from_screen() -> String {
    let text = without(EXAMPLE, "new-melting");
    let text = after(
        &text,
        &entry("new"),
        "role = \"rival\"",
        "role = \"rival\"\nstructure = \"alcohol:12\"",
    );
    text + r#"
[transfer.crystal-to-lot]
from = "screen"
lot = "new"
property = "melting"
endpoint = "midpoint"
shift = "-0.5"
unit = "K"
status = "assumed"
source = "a guess"
error = [{ half_width = "2", unit = "K", means = "range", source = "a guess" }]
"#
}

#[test]
fn a_full_record_gives_the_inputs_and_says_that_they_are_assumed() {
    let got = ready(EXAMPLE, None);
    let reference = got.reference.unwrap();
    let pairs = [
        (&got.rival.melting, "27", "0.3"),
        (&got.rival.fusion, "200", "10"),
        (&reference.melting, "25.69", "0.2"),
        (&reference.fusion, "103.4", "2"),
    ];
    for (input, center, error) in pairs {
        assert_eq!((input.center, input.error), (n(center), n(error)));
        assert_eq!(input.conditions.len(), 1);
    }
    let Some(Freezing::Below(cold)) = got.rival.freezing else {
        panic!("no supercooling")
    };
    assert_eq!((cold.center, cold.error), (n("2"), n("0.5")));
    // The reference is asked for contact heat only.
    assert_eq!(reference.freezing, None);
    // Two for the table, and one for each of the five values.
    assert_eq!(got.conditions.len(), 7);
    assert!(got.conditions[2..].iter().all(|c| c.contains("is assumed")));
}

#[test]
fn units_change_nothing_but_the_digits() {
    let kelvin = change(
        "new-melting",
        "value = \"27.0\"\nunit = \"degC\"",
        "value = \"300.15\"\nunit = \"K\"",
    );
    let per_kg = after(
        &kelvin,
        &entry("new-fusion"),
        "value = \"200\"\nunit = \"J/g\"",
        "value = \"200000\"\nunit = \"J/kg\"",
    );
    let per_kg = after(
        &per_kg,
        &entry("new-fusion"),
        "half_width = \"10\", unit = \"J/g\"",
        "half_width = \"10000\", unit = \"J/kg\"",
    );
    let fraction = after(&per_kg, &entry("current-melting"), "\"0.2\"", "\"1/5\"");
    let (here, there) = (
        Record::read(EXAMPLE).unwrap(),
        Record::read(&fraction).unwrap(),
    );
    assert_eq!(here, there);
    assert_eq!(here.meaning_blake3(), there.meaning_blake3());
    assert_eq!(celsius(n("273.15")).unwrap(), Rational::ZERO);

    // The planted mistakes: J/kg read as J/g, and an offset taken off an error.
    let wrong = change("new-fusion", "value = \"200\"", "value = \"200000\"");
    assert_ne!(Record::read(&wrong).unwrap(), here);
    malformed(
        &change(
            "new-melting",
            "unit = \"K\", means",
            "unit = \"degC\", means",
        ),
        "\"degC\" is not a unit",
    );
    malformed(
        &change("new-supercooling", "unit = \"K\"\n", "unit = \"degC\"\n"),
        "\"degC\" is not a unit",
    );
    malformed(
        &change("new-fusion", "unit = \"J/g\"\n", "unit = \"K\"\n"),
        "\"K\" is not a unit",
    );
}

#[test]
fn a_wider_range_is_another_record_with_the_same_standing() {
    let wide = change("new-melting", "\"0.3\"", "\"0.6\"");
    let (a, b) = (Record::read(EXAMPLE).unwrap(), Record::read(&wide).unwrap());
    assert_ne!(a.meaning_blake3(), b.meaning_blake3());
    assert_eq!(
        ready(EXAMPLE, None).conditions,
        ready(&wide, None).conditions
    );
    // The order of the entries carries no meaning.
    let first = EXAMPLE.find("[evidence.new-fusion]").unwrap();
    let next = first
        + EXAMPLE[first..]
            .find("[evidence.new-supercooling]")
            .unwrap();
    let moved = [
        &EXAMPLE[..first],
        &EXAMPLE[next..],
        "\n",
        &EXAMPLE[first..next],
    ]
    .concat();
    assert_ne!(moved, EXAMPLE);
    assert_eq!(
        Record::read(&moved).unwrap().meaning_blake3(),
        a.meaning_blake3()
    );
}

#[test]
fn another_endpoint_or_mass_basis_is_not_converted() {
    let cases = [
        (
            "new-melting",
            "endpoint = \"midpoint\"",
            "endpoint = \"peak\"",
            "melting",
            "It is the peak value",
        ),
        (
            "new-melting",
            "endpoint = \"midpoint\"",
            "endpoint = \"onset\"",
            "melting",
            "It is the onset value",
        ),
        (
            "new-fusion",
            "per = \"pcm\"",
            "per = \"composite\"",
            "fusion-heat",
            "It is the composite value",
        ),
        (
            "new-fusion",
            "per = \"pcm\"",
            "per = \"capsule\"",
            "fusion-heat",
            "It is the capsule value",
        ),
        (
            "new-supercooling",
            "in capsules, as in the foam",
            "bulk",
            "supercooling",
            "prepared differently (bulk)",
        ),
        (
            "new-melting",
            "\"ambient\"",
            "\"200 bar\"",
            "melting",
            "measured at 200 bar",
        ),
    ];
    for (id, old, new, what, why) in cases {
        let need = need(&change(id, old, new), None);
        assert_eq!((need.about.as_str(), need.what.as_str()), ("new", what));
        assert!(need.why.contains(why), "{need:?}");
        assert!(!need.measure.is_empty() && need.unknowable.is_none());
    }
    malformed(
        &change("new-fusion", "per = \"pcm\"", "endpoint = \"pcm\""),
        "has no \"endpoint\"",
    );
    malformed(
        &change(
            "new-melting",
            "endpoint = \"midpoint\"",
            "endpoint = \"middle\"",
        ),
        "is not known",
    );
}

#[test]
fn an_error_that_is_not_known_is_never_zero() {
    let unknown = change(
        "new-melting",
        "half_width = \"0.3\", unit = \"K\"",
        "half_width = \"unknown\"",
    );
    assert!(need(&unknown, None).why.contains("is unknown"));
    let silent = change(
        "new-melting",
        "error = [{ half_width = \"0.3\", unit = \"K\", means = \"range\", source = \"chosen for this example\" }]",
        "",
    );
    assert!(
        need(&silent, None)
            .why
            .contains("does not say how far it may be off")
    );
    for means in ["standard-deviation", "past-error", "tolerance", "unstated"] {
        let text = change(
            "new-melting",
            "means = \"range\"",
            &format!("means = \"{means}\""),
        );
        assert!(
            need(&text, None).why.contains(&format!("is a {means}")),
            "{means}"
        );
    }
    // One known part does not make up for an unknown one.
    let both = change(
        "new-melting",
        "error = [{",
        "error = [{ half_width = \"unknown\", means = \"range\", source = \"scale\" }, {",
    );
    assert!(need(&both, None).why.contains("is unknown (scale)"));
    let two = change(
        "new-melting",
        "error = [{",
        "error = [{ half_width = \"0.1\", unit = \"K\", means = \"range\", source = \"scale\", shared = \"dsc\" }, {",
    );
    let melting = ready(&two, None).rival.melting;
    assert_eq!((melting.error, melting.widths.len()), (n("0.4"), 2));
    assert_eq!(melting.widths[0].shared.as_deref(), Some("dsc"));

    // Zero can be assumed. It cannot be measured.
    let zero = change("new-melting", "\"0.3\"", "\"0\"");
    assert_eq!(ready(&zero, None).rival.melting.error, Rational::ZERO);
    malformed(
        &after(&zero, &entry("new-melting"), "\"assumed\"", "\"measured\""),
        "above zero",
    );
    malformed(&change("new-melting", "\"0.3\"", "\"-0.3\""), "above zero");
}

/// Somebody who copies the example and calls its values measured has to say how.
#[test]
fn a_measured_value_has_a_method() {
    let measured = change("new-melting", "\"assumed\"", "\"measured\"");
    malformed(&measured, "it is measured, and its method is \"none\"");
    let named = after(
        &measured,
        &entry("new-melting"),
        "method = \"none\"",
        "method = \"DSC, 2 K/min\"",
    );
    assert_eq!(ready(&named, None).rival.melting.error, n("0.3"));
}

#[test]
fn data_of_two_lots_never_meet() {
    // The same label, the same sample, the same name.
    malformed(
        &change("current", "SYNTHETIC-B", "SYNTHETIC-A"),
        "two entries have the label",
    );
    malformed(
        &change("current", "[\"B-1\"]", "[\"B-1\", \"A-1\"]"),
        "two entries have the sample",
    );
    malformed(
        &EXAMPLE.replacen("[evidence.current-fusion]", "[evidence.new-fusion]", 1),
        "new-fusion",
    );
    malformed(
        &change("current", "\"reference\"", "\"rival\""),
        "two entries have the role",
    );
    // The ids of the lots change places, and nothing else does.
    let swapped = EXAMPLE
        .replacen("[lot.new]", "[lot.other]", 1)
        .replacen("[lot.current]", "[lot.new]", 1)
        .replacen("[lot.other]", "[lot.current]", 1);
    malformed(&swapped, "has no sample");
    malformed(
        &change("new-melting", "lot = \"new\"", "lot = \"old\""),
        "which the record does not have",
    );

    // Another lot of the same nominal material says nothing, until somebody says how far it may be off.
    let other = change(
        "new-supercooling",
        "lot = \"new\"\nsample = \"A-1\"",
        "lot = \"current\"\nsample = \"B-1\"",
    );
    let missing = need(&other, None);
    assert_eq!(
        (missing.about.as_str(), missing.what.as_str()),
        ("new", "supercooling")
    );
    let carried = other
        + r#"
[transfer.lot-to-lot]
from = "new-supercooling"
lot = "new"
property = "supercooling"
endpoint = "midpoint"
shift = "0"
unit = "K"
status = "assumed"
source = "same product name"
error = [{ half_width = "1", unit = "K", means = "range", source = "a guess" }]
"#;
    let got = ready(&carried, None);
    let Some(Freezing::Below(cold)) = got.rival.freezing else {
        panic!("no supercooling")
    };
    assert_eq!((cold.center, cold.error), (n("2"), n("1.5")));
    assert_eq!(cold.through, ["lot-to-lot", "new-supercooling"]);
    assert!(cold.conditions.iter().any(|c| c.contains("carried over")));
    refused(
        &after(&carried, "[transfer.", "\"new-supercooling\"", "\"nobody\""),
        None,
        RefusalCode::SourceUnresolved,
        "\"nobody\"",
    );
    malformed(
        &after(
            &carried,
            "[transfer.",
            "\"new-supercooling\"",
            "\"new-melting\"",
        ),
        "turns melting into supercooling",
    );
}

#[test]
fn two_values_for_one_input_are_not_chosen_between() {
    let second = EXAMPLE.replacen("[evidence.new-melting]", "[evidence.again]", 1);
    let at = second.find("[evidence.again]").unwrap();
    let end = at + second[at..].find("\n[evidence.new-fusion]").unwrap();
    let twice = format!("{EXAMPLE}\n{}", &second[at..end]);
    malformed(&twice, "has more than one melting: again, new-melting");
}

#[test]
fn a_freezing_temperature_must_agree_with_the_rest() {
    let freezing = |value: &str| {
        let text = change(
            "new-supercooling",
            "property = \"supercooling\"",
            "property = \"freezing\"",
        );
        after(
            &text,
            &entry("new-supercooling"),
            "value = \"2\"\nunit = \"K\"",
            &format!("value = \"{value}\"\nunit = \"degC\""),
        )
    };
    let Some(Freezing::Own(cold)) = ready(&freezing("25"), None).rival.freezing else {
        panic!("not measured itself")
    };
    assert_eq!((cold.center, cold.error), (n("25"), n("0.5")));
    // 27 ± 0.3 and 27.8 ± 0.5 can still be equal. 27.81 cannot.
    ready(&freezing("27.8"), None);
    malformed(&freezing("27.81"), "above its melting point");

    // With a supercooling of 2 ± 0.5 as well, the freezing point must lie in 25 ± 1.3.
    let own = freezing("25");
    let at = EXAMPLE.find("[evidence.new-supercooling]").unwrap();
    let end = at + EXAMPLE[at..].find("\n[evidence.current-melting]").unwrap();
    let also = EXAMPLE[at..end].replacen("new-supercooling", "also", 1);
    let both = |value: &str| freezing(value) + "\n" + &also;
    ready(&(own + "\n" + &also), None);
    ready(&both("23.7"), None);
    malformed(&both("23.69"), "the supercooling is 2 K");
}

#[test]
fn supercooling_must_agree_after_shared_temperature_errors_cancel() {
    let melting = change(
        "new-melting",
        r#"half_width = "0.3""#,
        r#"half_width = "0.3", shared = "dsc""#,
    );
    let record = |cold: &str| {
        let text = after(
            &melting,
            &entry("new-supercooling"),
            r#"value = "2""#,
            &format!(r#"value = "{cold}""#),
        );
        text + r#"
[evidence.new-freezing]
lot = "new"
sample = "A-1"
property = "freezing"
endpoint = "midpoint"
value = "25"
unit = "degC"
status = "assumed"
method = "none"
source = "test"
preparation = "in capsules, as in the foam"
pressure = "ambient"
error = [{ half_width = "0.3", unit = "K", means = "range", source = "scale", shared = "dsc" }]
"#
    };
    // The same ±0.3 K offset moves both temperatures. Their gap is exactly 2 K.
    let conflict = record("2.6");
    malformed(&conflict, "the supercooling is 2.6 K");
    ready(&record("2.5"), None); // the inclusive error range just reaches 2 K
    ready(&record("1.5"), None);
    malformed(&record("1.49"), "the supercooling is 1.49 K");

    // Two independent scales allow a gap of 2.6 K.
    let independent = after(&conflict, &entry("new-freezing"), "dsc", "second-scale");
    ready(&independent, None);

    // Unequal coefficients leave a residual. Here M - F - S moves by (0.3 - 0.2 - 0.5) K.
    let all_shared = |cold: &str| {
        let text = after(&record(cold), &entry("new-freezing"), "0.3", "0.2");
        after(
            &text,
            &entry("new-supercooling"),
            r#"half_width = "0.5""#,
            r#"half_width = "0.5", shared = "dsc""#,
        )
    };
    ready(&all_shared("2.4"), None);
    malformed(&all_shared("2.41"), "the supercooling is 2.41 K");
}

#[test]
fn a_screen_alone_asks_for_measurements() {
    let screen = screen();
    let wanted: Vec<String> = needs_after(&screen)
        .into_iter()
        .map(|need| need.what)
        .collect();
    assert_eq!(wanted, ["melting", "fusion-heat", "supercooling"]);

    // The estimate is there, but nothing says how far the lot is from a pure crystal.
    let text = after(
        &without(EXAMPLE, "new-melting"),
        &entry("new"),
        "role = \"rival\"",
        "role = \"rival\"\nstructure = \"alcohol:12\"",
    );
    let need = need(&text, Some(&screen));
    assert_eq!(need.what, Property::Melting.as_str());
    assert!(need.why.contains("the pure crystal"), "{need:?}");
}

#[test]
fn a_screen_with_a_declared_transfer_stays_conditional() {
    let text = from_screen();
    let mut seen = screen();
    let got = ready(&text, Some(&seen)).rival.melting;
    // 299.5 K is 26.35 °C, and the shift is −0.5 K. The error is the declared one. No part of the screen adds to it.
    assert_eq!((got.center, got.error), (n("25.85"), n("2")));
    assert_eq!(got.through, ["crystal-to-lot", "screen"]);
    assert!(got.conditions[0].contains("5.03 K off, and that is not a bound"));
    assert_eq!(got.conditions.len(), 2);
    seen.exploratory = true;
    assert_eq!(ready(&text, Some(&seen)).rival.melting.conditions.len(), 3);

    assert!(need(&text, None).why.contains("none was given"));
    seen.structure = "alcohol:14".parse().unwrap();
    refused(
        &text,
        Some(&seen),
        RefusalCode::SourceUnresolved,
        "alcohol C14",
    );
    seen = screen();
    seen.rule_blake3 = "b3:other".to_owned();
    refused(
        &text,
        Some(&seen),
        RefusalCode::SourceUnresolved,
        "another rule",
    );
    let heat = after(
        &text,
        "[transfer.",
        "property = \"melting\"\nendpoint = \"midpoint\"",
        "property = \"fusion-heat\"\nper = \"pcm\"",
    );
    let heat = after(
        &heat,
        "[transfer.",
        "unit = \"K\"\nstatus",
        "unit = \"J/g\"\nstatus",
    );
    let heat = after(
        &heat,
        "[transfer.",
        "\"2\", unit = \"K\"",
        "\"2\", unit = \"J/g\"",
    );
    let heat = Record::read(&heat).unwrap().resolve(Some(&screen()));
    assert!(
        heat.unwrap_err()
            .to_string()
            .contains("a melting temperature only")
    );
}

#[test]
fn the_two_starts_are_not_one_history() {
    // The contact starts where the recharge ends, or the other way round.
    let domain = RefusalCode::NetworkDomain;
    let from = "before = \"prescribed-start\"";
    refused(
        &change("overnight", from, "before = \"after sitting-down\""),
        None,
        domain,
        "never make a sequence",
    );
    refused(
        &change(
            "overnight",
            "start_phase = \"liquid\"",
            "start_phase = \"partly-melted\"",
        ),
        None,
        domain,
        "starts partly-melted",
    );
    refused(
        &change("sitting-down", "start_C = \"22\"", "start_C = \"24\""),
        None,
        domain,
        "at 24 °C",
    );
    refused(
        &change(
            "overnight",
            "of = \"full-capacity\"",
            "of = \"melted-in-contact\"",
        ),
        None,
        domain,
        "of melted-in-contact",
    );
    refused(
        &change("overnight", "seconds = \"28800\"", "seconds = \"3600\""),
        None,
        domain,
        "no recharge of 3600 s",
    );
    refused(
        &change("overnight", "target = \"0.9\"", "target = \"0.85\""),
        None,
        domain,
        "to 0.85",
    );
    refused(
        &change("sitting-down", "seconds = \"1800\"", "seconds = \"1000\""),
        None,
        domain,
        "1000",
    );

    let unknown = need(&change("overnight", from, "before = \"unknown\""), None);
    assert_eq!(
        (unknown.about.as_str(), unknown.what.as_str()),
        ("overnight", "thermal history")
    );

    malformed(
        &change("overnight", "of = \"full-capacity\"\n", ""),
        "does not say its of",
    );
    malformed(
        &change("overnight", "seconds = \"28800\"\n", ""),
        "does not say its seconds",
    );
    malformed(
        &change("overnight", "before = \"prescribed-start\"\n", ""),
        "does not say its before",
    );
    malformed(
        &change("overnight", "target_source", "target_by"),
        "unknown key",
    );
    malformed(
        &change(
            "sitting-down",
            "of = \"skin-area\"",
            "of = \"skin-area\"\ntarget = \"0.9\"",
        ),
        "a contact has none",
    );

    // What the caller also knows stays apart, and changes no input.
    let observed = change(
        "overnight",
        from,
        "before = \"prescribed-start\"\nobserved = [{ share = \"melted_in_contact\", value = \"0.4\", source = \"x\" }, { share = \"left_after_rest\", value = \"0.1\", source = \"y\" }]",
    );
    let got = ready(&observed, None);
    let overnight = got.duties.iter().find(|duty| duty.id == "overnight");
    let overnight = &overnight.unwrap().observed;
    assert_eq!(overnight["melted_in_contact"], (n("0.4"), "x".to_owned()));
    assert_eq!(overnight["left_after_rest"], (n("0.1"), "y".to_owned()));
    assert_eq!(got.rival, ready(EXAMPLE, None).rival);
    malformed(
        &after(&observed, "observed", "\"0.4\"", "\"1.4\""),
        "outside 0 to 1",
    );
}

#[test]
fn what_nobody_can_know_is_said() {
    let text = without(EXAMPLE, "new-supercooling")
        + "\n[unknowable.cold]\nlot = \"new\"\nproperty = \"supercooling\"\nreason = \"the lot is used up\"\n";
    assert_eq!(
        need(&text, None).unknowable.as_deref(),
        Some("the lot is used up")
    );
}

#[test]
fn a_record_cannot_claim_authority_or_hide_a_key() {
    malformed(
        &change(
            "new-melting",
            "status = \"assumed\"",
            "status = \"validated\"",
        ),
        "is not known",
    );
    malformed(
        &change(
            "new-melting",
            "status = \"assumed\"",
            "status = \"assumed\"\ncolour = \"Verified\"",
        ),
        "unknown key \"colour\"",
    );
    malformed(
        &EXAMPLE.replacen("[scenario]", "admitted = true\n[scenario]", 1),
        "unknown key \"admitted\"",
    );
    malformed(
        &EXAMPLE.replacen("fchem.foam-duty.v1", "fchem.foam-duty.v2", 1),
        "is not known",
    );
    malformed(
        &change("new-melting", "source = \"chosen for this example\"\n", ""),
        "does not say its source",
    );
    malformed(
        &change("new-melting", "value = \"27.0\"", "value = 27.0"),
        "not a text",
    );
    malformed(
        &change("new-melting", "value = \"27.0\"", "value = \"warm\""),
        "is not a number",
    );
    malformed(&EXAMPLE[..EXAMPLE.find("[duty.").unwrap()], "asks nothing");
    refused(
        &EXAMPLE.replacen("b3:e42d", "b3:e42e", 1),
        None,
        RefusalCode::SourceUnresolved,
        "not about the scenario",
    );

    let one = without(EXAMPLE, "current");
    malformed(&one, "which the record does not have");
}

#[test]
fn a_recharge_alone_needs_no_reference() {
    let mut text = without(EXAMPLE, "sitting-down");
    for id in ["current-melting", "current-fusion", "current"] {
        text = without(&text, id);
    }
    let got = ready(&text, None);
    assert!(got.reference.is_none() && got.rival.freezing.is_some());
    // A contact needs it, and does not take the published value for exact.
    let contact = without(EXAMPLE, "overnight");
    let mut alone = contact.clone();
    for id in ["current-melting", "current-fusion", "current"] {
        alone = without(&alone, id);
    }
    let missing = need(&alone, None);
    assert_eq!(
        (missing.about.as_str(), missing.what.as_str()),
        ("reference", "lot")
    );
    assert!(ready(&contact, None).rival.freezing.is_none());
}

/// A complete record stays complete when it gains an entry that does not fit.
#[test]
fn a_value_that_fits_is_enough() {
    let at = EXAMPLE.find("[evidence.new-melting]").unwrap();
    let end = at + EXAMPLE[at..].find("\n[evidence.").unwrap();
    let onset = EXAMPLE[at..end]
        .replacen("new-melting", "new-onset", 1)
        .replacen("endpoint = \"midpoint\"", "endpoint = \"onset\"", 1);
    assert!(onset.contains("onset\""));
    let alone = ready(EXAMPLE, None);
    let with = ready(&format!("{EXAMPLE}\n{onset}"), None);
    assert_eq!(with.rival.melting.center, alone.rival.melting.center);
    assert_eq!(with.rival.melting.error, alone.rival.melting.error);

    // The onset carried over to the midpoint is a value that fits, too.
    let carried = format!(
        "{}{}{}\n[transfer.onset-to-midpoint]\nfrom = \"new-onset\"\nlot = \"new\"\nproperty = \"melting\"\nendpoint = \"midpoint\"\nshift = \"1\"\nunit = \"K\"\nstatus = \"assumed\"\nsource = \"test\"\nerror = [{{ half_width = \"0.2\", unit = \"K\", means = \"range\", source = \"test\" }}]\n",
        &EXAMPLE[..at],
        onset,
        &EXAMPLE[end..],
    );
    let got = ready(&carried, None).rival.melting;
    let one = |x: Rational, by: &str| x.checked_add(n(by)).unwrap();
    assert_eq!(got.center, one(alone.rival.melting.center, "1"));
    assert_eq!(got.error, one(alone.rival.melting.error, "0.2"));
    assert_eq!(got.through, ["onset-to-midpoint", "new-onset"]);
}

/// A freezing temperature and a supercooling stand for each other. If one of them fits, the other need not.
#[test]
fn either_value_is_enough_for_the_freezing_temperature() {
    let at = EXAMPLE.find("[evidence.new-supercooling]").unwrap();
    let end = at + EXAMPLE[at..].find("\n[").unwrap();
    let cold = &EXAMPLE[at..end];
    let measured = cold
        .replacen("new-supercooling", "new-freezing", 1)
        .replacen("\"supercooling\"", "\"freezing\"", 1)
        .replacen(
            "value = \"2\"\nunit = \"K\"",
            "value = \"25\"\nunit = \"degC\"",
            1,
        );
    assert!(measured.contains("degC") && measured.contains("\"freezing\""));
    let onset = |text: &str| {
        assert_eq!(text.matches("endpoint = \"midpoint\"").count(), 1);
        text.replace("endpoint = \"midpoint\"", "endpoint = \"onset\"")
    };
    let with =
        |cold: &str, more: &str| format!("{}{cold}\n\n{more}\n{}", &EXAMPLE[..at], &EXAMPLE[end..]);

    let below = ready(&with(cold, &onset(&measured)), None);
    let Some(Freezing::Below(input)) = below.rival.freezing else {
        panic!("the supercooling is not used")
    };
    assert_eq!((input.center, input.error), (n("2"), n("0.5")));
    let own = ready(&with(&onset(cold), &measured), None);
    let Some(Freezing::Own(input)) = own.rival.freezing else {
        panic!("the freezing temperature is not used")
    };
    assert_eq!((input.center, input.error), (n("25"), n("0.5")));

    let asked = needs(&with(&onset(cold), &onset(&measured)), None);
    assert!(!asked.is_empty());
    assert!(
        asked.iter().all(|need| need.why.contains("onset")),
        "{asked:?}"
    );
}

/// Replace a midpoint by the two readings on one temperature scale.
fn paired_scan(property: Property, onset: &str, end: &str) -> String {
    let replace = if property == Property::Melting {
        "new-melting"
    } else {
        "new-supercooling"
    };
    let reading = |endpoint: &str, value: &str| {
        format!(
            r#"
[evidence.scan-{endpoint}]
lot = "new"
sample = "A-1"
property = "{}"
endpoint = "{endpoint}"
value = "{value}"
unit = "{}"
status = "assumed"
method = "none"
source = "test"
preparation = "in capsules, as in the foam"
pressure = "ambient"
error = [{{ half_width = "0.3", unit = "K", means = "range", source = "scale", shared = "dsc" }}]
"#,
            property.as_str(),
            property.unit()
        )
    };
    without(EXAMPLE, replace) + &reading("onset", onset) + &reading("end", end)
}

#[test]
fn scan_order_respects_direction_and_a_common_offset() {
    // Each pair overlaps by 0.5 K on separate scales. A common offset preserves the 0.1 K inversion.
    for (property, onset, end, relation) in [
        (Property::Melting, "27.1", "27", "above"),
        (Property::Freezing, "24.9", "25", "below"),
        (Property::Supercooling, "2.1", "2", "above"),
    ] {
        let reversed = paired_scan(property, onset, end);
        malformed(
            &reversed,
            &format!("scan-onset stays {relation} the end scan-end"),
        );
        ready(&paired_scan(property, end, onset), None);
        ready(&paired_scan(property, end, end), None);

        // A second instrument can explain the reversal. An unshared reading error can too.
        let separate = after(&reversed, "[evidence.scan-end]", "dsc", "other-scale");
        ready(&separate, None);
        let independent = reversed.replace(r#", shared = "dsc""#, "");
        ready(&independent, None);
    }
}

#[test]
fn scan_order_accepts_touching_ranges_and_only_the_residual_shared_error() {
    let scan = |onset| paired_scan(Property::Melting, onset, "27");
    // On different scales the maximum correction is 0.3 + 0.3 K.
    let separate = |onset| after(&scan(onset), "[evidence.scan-end]", "dsc", "other-scale");
    let got = ready(&separate("27.6"), None).rival.melting;
    assert_eq!((got.center, got.error), (n("27.3"), n("0.3")));
    assert_eq!(got.through, ["scan-onset", "scan-end"]);
    malformed(&separate("27.61"), "melting onset");

    // One shared calibration contributes |0.1 - 0.3| K. Its two terms add for the midpoint.
    let unequal = |onset| after(&scan(onset), "[evidence.scan-onset]", "0.3", "0.1");
    let got = ready(&unequal("27.2"), None).rival.melting;
    assert_eq!((got.center, got.error), (n("27.1"), n("0.2")));
    malformed(&unequal("27.21"), "melting onset");

    // A common offset cancels even when one endpoint also has its own reading error.
    let mixed = |onset| {
        after(
            &scan(onset),
            "[evidence.scan-end]",
            r#"shared = "dsc" }]"#,
            r#"shared = "dsc" }, { half_width = "0.05", unit = "K", means = "range", source = "reading" }]"#,
        )
    };
    ready(&mixed("27.05"), None);
    malformed(&mixed("27.051"), "melting onset");

    // An unbounded error still asks for a measurement. A stated midpoint still takes precedence.
    let unbounded = after(&scan("27.7"), "[evidence.scan-end]", "0.3", "unknown");
    assert!(need(&unbounded, None).why.contains("unknown"));
    let reversed = scan("27.7");
    let start = reversed.find("[evidence.scan-onset]").unwrap();
    let stated = format!("{EXAMPLE}\n{}", &reversed[start..]);
    assert_eq!(ready(&stated, None).rival.melting.through, ["new-melting"]);
}

/// fc-bd-001-88mp3: onset + end from one sample form the midpoint with an explicit error rule,
/// onset + peak still refuses naming the missing end, kJ/kg is accepted, and Kelvin-under-degC is caught.
#[test]
fn onset_and_end_from_same_sample_form_midpoint_and_other_slips_are_clear() {
    let at = EXAMPLE.find("[evidence.new-melting]").unwrap();
    let end = at + EXAMPLE[at..].find("\n[evidence.").unwrap();
    let replace_melting =
        |replacement: &str| format!("{}{replacement}\n{}", &EXAMPLE[..at], &EXAMPLE[end..]);
    let entry = |id: &str, endpoint: &str, value: &str, sample: &str, errors: &str| {
        format!(
            "[evidence.{id}]\nlot = \"new\"\nsample = \"{sample}\"\nproperty = \"melting\"\nendpoint = \"{endpoint}\"\nvalue = \"{value}\"\nunit = \"degC\"\nstatus = \"assumed\"\nmethod = \"none\"\nsource = \"test\"\npreparation = \"in capsules, as in the foam\"\npressure = \"ambient\"\nerror = [{errors}]\n"
        )
    };
    let err = |half: &str, shared: Option<&str>| match shared {
        Some(name) => format!(
            "{{ half_width = \"{half}\", unit = \"K\", means = \"range\", source = \"scale\", shared = \"{name}\" }}"
        ),
        None => format!(
            "{{ half_width = \"{half}\", unit = \"K\", means = \"range\", source = \"reading\" }}"
        ),
    };

    // Independent errors on onset (26.5 +/- 0.3) and end (27.5 +/- 0.5) -> midpoint 27.0 +/- 0.4.
    let independent = replace_melting(&format!(
        "{}\n{}",
        entry("new-onset", "onset", "26.5", "A-1", &err("0.3", None)),
        entry("new-end", "end", "27.5", "A-1", &err("0.5", None)),
    ));
    let got = ready(&independent, None).rival.melting;
    assert_eq!((got.center, got.error), (n("27"), n("0.4")));
    assert_eq!(got.through, ["new-onset", "new-end"]);
    assert_eq!(
        got.widths.iter().map(|w| w.half).collect::<Vec<_>>(),
        vec![Some(n("0.15")), Some(n("0.25"))]
    );

    // Shared temperature-scale error (0.3 K on both) + independent reading errors (0.1 and 0.3 K)
    // -> midpoint 27.0 +/- (0.3 + (0.1 + 0.3)/2) = 27.0 +/- 0.5 K, with shared tag preserved.
    let mixed = replace_melting(&format!(
        "{}\n{}",
        entry(
            "new-onset",
            "onset",
            "26.5",
            "A-1",
            &format!("{}, {}", err("0.3", Some("dsc-scale")), err("0.1", None)),
        ),
        entry(
            "new-end",
            "end",
            "27.5",
            "A-1",
            &format!("{}, {}", err("0.3", Some("dsc-scale")), err("0.3", None)),
        ),
    ));
    let got_mixed = ready(&mixed, None).rival.melting;
    assert_eq!((got_mixed.center, got_mixed.error), (n("27"), n("0.5")));
    assert_eq!(got_mixed.through, ["new-onset", "new-end"]);
    assert_eq!(
        got_mixed
            .widths
            .iter()
            .filter(|w| w.shared.as_deref() == Some("dsc-scale"))
            .count(),
        2
    );

    // A report often gives all three. The midpoint that it states is used, as before, also beside two onsets.
    let onset = entry("new-onset", "onset", "26.5", "A-1", &err("0.3", None));
    let end = entry("new-end", "end", "27.7", "A-1", &err("0.5", None));
    let stated = entry("new-mid", "midpoint", "27.0", "A-1", &err("0.2", None));
    let second = entry("new-onset-2", "onset", "26.4", "A-1", &err("0.3", None));
    for record in [
        format!("{onset}\n{stated}\n{end}"),
        format!("{onset}\n{second}\n{stated}\n{end}"),
    ] {
        let all = ready(&replace_melting(&record), None).rival.melting;
        assert_eq!((all.center, all.error), (n("27"), n("0.2")));
        assert_eq!(all.through, ["new-mid"]);
    }
    // Without it, two onsets of one sample are still refused: nothing says which one to take.
    let twice = replace_melting(&format!("{onset}\n{second}\n{end}"));
    malformed(&twice, "more than one melting onset on sample A-1");

    // Onset and peak still refuse because a peak is not the end.
    let onset_peak = replace_melting(&format!(
        "{}\n{}",
        entry("new-onset", "onset", "26.5", "A-1", &err("0.3", None)),
        entry("new-peak", "peak", "27.0", "A-1", &err("0.3", None)),
    ));
    let peak_need = need(&onset_peak, None);
    assert!(
        peak_need.why.contains("A peak is not the end"),
        "{peak_need:?}"
    );
    assert!(peak_need.why.contains("end value"), "{peak_need:?}");

    // Onset and end from different samples refuse rather than pairing across samples.
    let two_samples = EXAMPLE.replacen("samples = [\"A-1\"]", "samples = [\"A-1\", \"A-2\"]", 1);
    let at2 = two_samples.find("[evidence.new-melting]").unwrap();
    let end2 = at2 + two_samples[at2..].find("\n[evidence.").unwrap();
    let cross_sample = format!(
        "{}{}\n{}\n{}",
        &two_samples[..at2],
        entry("new-onset", "onset", "26.5", "A-1", &err("0.3", None)),
        entry("new-end", "end", "27.5", "A-2", &err("0.3", None)),
        &two_samples[end2..],
    );
    let cross_need = need(&cross_sample, None);
    assert!(
        cross_need.why.contains("different samples"),
        "{cross_need:?}"
    );

    // Fusion heat in kJ/kg equals J/g.
    let kj_kg = change("new-fusion", "unit = \"J/g\"", "unit = \"kJ/kg\"");
    assert_eq!(ready(&kj_kg, None).rival.fusion.center, n("200"));

    // Kelvin written under degC refuses with the statement name and the °C conversion.
    let kelvin_slip = change("new-melting", "value = \"27.0\"", "value = \"300.15\"");
    let err_slip = Record::read(&kelvin_slip).unwrap_err();
    match err_slip {
        Fault::Refused(refusal) => {
            assert_eq!(refusal.code, RefusalCode::NetworkDomain);
            assert!(refusal.reason.contains("new-melting"), "{}", refusal.reason);
            assert!(
                refusal
                    .next_actions
                    .iter()
                    .any(|a| a.contains("300.15 K is 27 °C")),
                "{:?}",
                refusal.next_actions
            );
        }
        other => panic!("expected NetworkDomain refusal, got {other:?}"),
    }

    // decide_touch::Study::contact also names the Kelvin-to-Celsius conversion on >= 150 °C.
    let study = fchem_rung_meso::decide_touch::Study::published().unwrap();
    let foam = fchem_rung_meso::decide_touch::Foam {
        melting_c: n("299.34"),
        fusion_j_g: n("200"),
        melting_error_k: n("0.5"),
        fusion_error_j_g: n("10"),
    };
    let contact_err = study
        .contact(
            &foam,
            &study.reference,
            fchem_rung_meso::decide_touch::Dwell::HalfHour,
        )
        .unwrap_err();
    assert_eq!(contact_err.code, RefusalCode::NetworkDomain);
    assert!(
        contact_err
            .next_actions
            .iter()
            .any(|a| a.contains("299.34 K is 26.19 °C")),
        "{:?}",
        contact_err.next_actions
    );
}
