//! FW-81.03: do all duties hold for one and the same material?
//!
//! The expected answers were computed apart from this library, by sampling the published table in Python.

use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_rung_meso::decide_touch::joint::{Joint, Unsure, Witness, of_margins, together};
use fchem_rung_meso::decide_touch::{Dwell, Foam, Study, Verdict};
use fchem_rung_meso::handoff::{Handoff, Record, Resolved};

const EXAMPLE: &str = include_str!("../../fchem-cli/examples/inputs/duty/assumed-lots.toml");

fn n(text: &str) -> Rational {
    text.parse().unwrap()
}

/// A center, its error, and the name under which that error is shared.
type Given<'a> = (&'a str, &'a str, Option<&'a str>);

fn own<'a>(value: &'a str, error: &'a str) -> Given<'a> {
    (value, error, None)
}

struct Case<'a> {
    melting: Given<'a>,
    fusion: Given<'a>,
    cold: Option<Given<'a>>,
    /// Whether `cold` is a measured freezing temperature and not the supercooling.
    measured: bool,
    reference: [Given<'a>; 2],
    contact: bool,
}

const REFERENCE: [Given<'static>; 2] = [("25.69", "0", None), ("103.4", "0", None)];

impl Case<'_> {
    fn text(&self) -> String {
        let head = &EXAMPLE[..EXAMPLE.find("[evidence.").unwrap()];
        let duties = &EXAMPLE[EXAMPLE.find("[duty.").unwrap()..];
        let (contact, recharge) = duties.split_at(duties.find("[duty.overnight]").unwrap());
        let mut text = head.to_owned();
        let mut add = |lot: &str, name: &str, basis: &str, unit: &str, given: Given<'_>| {
            let sample = if lot == "new" { "A-1" } else { "B-1" };
            let (value, error, shared) = given;
            let shared = shared.map_or(String::new(), |s| format!(", shared = \"{s}\""));
            text += &format!(
                "[evidence.{lot}-{name}]\nlot = \"{lot}\"\nsample = \"{sample}\"\nproperty = \"{name}\"\n{basis}\nvalue = \"{value}\"\nunit = \"{unit}\"\nstatus = \"assumed\"\nmethod = \"none\"\nsource = \"test\"\npreparation = \"in capsules, as in the foam\"\npressure = \"ambient\"\nerror = [{{ half_width = \"{error}\", unit = \"{}\", means = \"range\", source = \"test\"{shared} }}]\n\n",
                if unit == "degC" { "K" } else { unit },
            );
        };
        let (middle, pcm) = ("endpoint = \"midpoint\"", "per = \"pcm\"");
        add("new", "melting", middle, "degC", self.melting);
        add("new", "fusion-heat", pcm, "J/g", self.fusion);
        if let Some(cold) = self.cold {
            let (name, unit) = if self.measured {
                ("freezing", "degC")
            } else {
                ("supercooling", "K")
            };
            add("new", name, middle, unit, cold);
        }
        add("current", "melting", middle, "degC", self.reference[0]);
        add("current", "fusion-heat", pcm, "J/g", self.reference[1]);
        if self.contact {
            text += contact;
        }
        if self.cold.is_some() {
            text += recharge;
        }
        text
    }

    fn record(&self) -> Resolved {
        let record = Record::read(&self.text()).unwrap();
        match record.resolve(None).unwrap() {
            Handoff::Ready(resolved) => *resolved,
            Handoff::Needs(needs) => panic!("{needs:?}"),
        }
    }

    fn ask(&self) -> Joint {
        Study::published().unwrap().joint(&self.record()).unwrap()
    }

    fn refused(&self) -> String {
        let study = Study::published().unwrap();
        let refusal = study.joint(&self.record()).unwrap_err();
        assert_eq!(refusal.code, RefusalCode::NetworkDomain, "{refusal}");
        refusal.reason
    }
}

/// The contact question alone.
fn contact<'a>(melting: Given<'a>, fusion: Given<'a>) -> Case<'a> {
    Case {
        melting,
        fusion,
        cold: None,
        measured: false,
        reference: REFERENCE,
        contact: true,
    }
}

fn both<'a>(melting: Given<'a>, fusion: Given<'a>, cold: Given<'a>) -> Case<'a> {
    Case {
        cold: Some(cold),
        ..contact(melting, fusion)
    }
}

fn verdicts(joint: &Joint) -> (Verdict, Vec<Verdict>) {
    let each = joint.each.iter().map(|single| single.found.verdict);
    (joint.all.verdict, each.collect())
}

const YES: Verdict = Verdict::Satisfied;
const NO: Verdict = Verdict::Violated;
const OPEN: Verdict = Verdict::Indeterminate;

#[test]
fn two_errors_together_can_undo_what_each_alone_leaves_standing() {
    let ask = |k, j| contact(own("26.19", k), own("113.4", j)).ask();
    assert_eq!(ask("0.2", "0").all.verdict, YES);
    assert_eq!(ask("0", "2").all.verdict, YES);
    let open = ask("0.2", "2");
    assert_eq!(open.all.verdict, OPEN);
    // Either value, once confirmed, settles it.
    assert_eq!(
        open.settled_by,
        [vec![Unsure::Melting], vec![Unsure::Fusion]]
    );
    assert_eq!(
        contact(own("23.50", "0.1"), own("88", "1"))
            .ask()
            .all
            .verdict,
        YES
    );
    let recharge = Case {
        contact: false,
        ..both(own("27.10", "0"), own("100", "0"), own("4", "0.1"))
    };
    assert_eq!(verdicts(&recharge.ask()), (OPEN, vec![OPEN]));
}

#[test]
fn each_duty_is_possible_and_both_together_are_not() {
    // One duty needs a melting point below about 26.5 °C and the other one above 27 °C.
    let joint = both(own("26.75", "0.75"), own("113.4", "0"), own("4", "0")).ask();
    // Duties are in the order of their names: overnight, sitting-down.
    assert_eq!(verdicts(&joint), (NO, vec![OPEN, OPEN]));
    assert!(joint.each.iter().all(|single| single.found.holds.is_some()));
    assert_eq!((joint.all.holds, joint.all.open), (None, 0));
    assert!(joint.settled_by.is_empty());
    // The best the two halves can do, as computed from the table by hand and in Python.
    let upper = both(own("27.125", "0.375"), own("113.4", "0"), own("4", "0")).ask();
    assert_eq!(upper.each[1].range.hi(), n("-0.24522224"));
    let lower = both(own("26.375", "0.375"), own("113.4", "0"), own("4", "0")).ask();
    assert_eq!(lower.each[0].range.hi(), n("-0.12181136"));
    assert_eq!((upper.all.verdict, lower.all.verdict), (NO, NO));
}

/// Both ends of the melting range and its middle fail, and a state between them holds. Python found it with fractions.
#[test]
fn a_state_between_the_ends_can_be_the_only_one_that_holds() {
    let ask = |melting, error| {
        both(own(melting, error), own("113.4", "0"), own("3", "0"))
            .ask()
            .all
    };
    for (melting, verdict) in [("25.5", NO), ("26.25", YES), ("27", NO), ("28.5", NO)] {
        assert_eq!(ask(melting, "0").verdict, verdict, "{melting}");
    }
    let found = ask("27", "1.5");
    assert_eq!(found.verdict, OPEN);
    let melting = found.holds.unwrap().state[0];
    assert!(n("25.5") < melting && melting < n("27"), "{melting}");
    assert!(found.fails.is_some());
}

/// Each number fits, and the heat between them has too many digits. A shorter one is never put in its place.
#[test]
fn numbers_with_too_many_digits_are_refused() {
    let zeros = "0".repeat(21);
    let (melting, fusion) = (format!("27.{zeros}1"), format!("200.{zeros}1"));
    let case = both(own(&melting, "0.3"), own(&fusion, "10"), own("2", "0.5"));
    let refusal = Study::published().unwrap().joint(&case.record());
    assert_eq!(refusal.unwrap_err().code, RefusalCode::Overflow);
}

#[test]
fn the_example_holds_and_says_nothing_more() {
    let Handoff::Ready(record) = Record::read(EXAMPLE).unwrap().resolve(None).unwrap() else {
        panic!("the example is complete")
    };
    let joint = Study::published().unwrap().joint(&record).unwrap();
    assert_eq!(verdicts(&joint), (YES, vec![YES, YES]));
    assert!(joint.settled_by.is_empty() && joint.all.fails.is_none());
}

#[test]
fn a_shared_error_moves_both_foams_together() {
    let mut case = contact(own("26.19", "0.5"), own("113.4", "0"));
    case.reference[0] = own("25.69", "0.5");
    assert_eq!(case.ask().all.verdict, OPEN);
    // The same two errors, from one temperature scale.
    case.melting.2 = Some("dsc");
    case.reference[0].2 = Some("dsc");
    let joint = case.ask();
    assert_eq!(verdicts(&joint), (YES, vec![YES]));
    // The plain range does not know that, and still includes zero.
    assert!(joint.each[0].range.contains_zero());
    // Two scales are two errors.
    case.reference[0].2 = Some("another dsc");
    assert_eq!(case.ask().all.verdict, OPEN);

    // An error of the melting point moves the freezing point too, unless the supercooling takes it back.
    let mut cold = both(own("25", "0"), own("150", "0"), own("2", "0"));
    cold.contact = false;
    cold.melting = ("25", "0.3", Some("scale"));
    assert_eq!(cold.ask().all.verdict, OPEN);
    cold.cold = Some(("2", "0.3", Some("scale")));
    let still = cold.ask().all;
    cold.melting = own("25", "0");
    cold.cold = Some(own("2", "0"));
    assert_eq!(still.verdict, cold.ask().all.verdict);
}

#[test]
fn a_tie_is_open_and_no_measurement_settles_it() {
    let tie = contact(own("25.69", "0"), own("103.4", "0")).ask();
    assert_eq!((tie.all.verdict, tie.all.open), (OPEN, 0));
    assert_eq!((&tie.all.holds, &tie.all.fails), (&None, &None));
    assert!(tie.all.unclear.is_some());
    assert_eq!(tie.each[0].center, Rational::ZERO);
    assert_eq!(tie.each[0].allowance, n("0.096"));
    let near = contact(own("25.69", "0.1"), own("103.4", "1")).ask();
    assert_eq!(near.all.verdict, OPEN);
    assert!(near.settled_by.is_empty());
}

/// The recharged fraction is linear in the fusion heat between two points of the table, so two values give the heat at which
/// it equals the target exactly.
#[test]
fn a_recharge_that_equals_its_target_stays_open() {
    let margin = |fusion: Rational| {
        let mut case = both(own("25.23", "0"), own("222", "0"), own("2", "0"));
        case.contact = false;
        let mut record = case.record();
        record.rival.fusion.center = fusion;
        Study::published().unwrap().joint(&record).unwrap()
    };
    let zero = |at: fn(&Joint) -> Rational| {
        let (a, b) = (n("222"), n("223"));
        let (at_a, at_b) = (at(&margin(a)), at(&margin(b)));
        assert_ne!(at_a, at_b);
        let share = at_a.checked_div(at_a.checked_sub(at_b).unwrap()).unwrap();
        margin(a.checked_add(share).unwrap())
    };
    let equal = zero(|joint| joint.each[0].center);
    assert_eq!(equal.each[0].center, Rational::ZERO);
    assert_eq!(equal.all.verdict, OPEN);
    assert!(equal.all.holds.is_none() && equal.all.fails.is_none());
    // Equality at the end of the numerical allowance is no strict sign either.
    let touching = zero(|joint| joint.each[0].range.lo());
    assert_eq!(touching.each[0].range.lo(), Rational::ZERO);
    assert_eq!(touching.all.verdict, OPEN);
}

#[test]
fn what_the_table_does_not_cover_is_refused_whole() {
    let warm = both(own("33", "0"), own("150", "0"), own("6", "0"));
    assert!(warm.refused().contains("fully liquid"));
    let edge = contact(own("37.9", "0.2"), own("150", "0"));
    assert!(edge.refused().contains("the melting point with its error"));
    let rich = contact(own("27", "0"), own("249", "2"));
    assert!(rich.refused().contains("the fusion heat with its error"));
    let below = both(own("27", "0"), own("150", "0"), own("0.3", "0.5"));
    assert!(below.refused().contains("below zero"));
    let deep = both(own("31", "0"), own("150", "0"), own("8", "0.5"));
    assert!(deep.refused().contains("the supercooling leaves"));
    // A foam that melts at 22 °C is inside the table. It freezes at 18 °C, and the message has to say that.
    let early = both(own("22", "0"), own("150", "0"), own("4", "0")).refused();
    assert!(
        early.starts_with("the freezing temperature with its error leaves"),
        "{early}"
    );
    let study = Study::published().unwrap();
    let foam = Foam {
        melting_c: n("22"),
        fusion_j_g: n("150"),
        ..study.reference
    };
    let alone = study.recharge(&foam, (n("4"), Rational::ZERO), n("0.9"));
    assert_eq!(alone.unwrap_err().reason, early);
}

/// A wrong unit shows in the value that the message repeats.
#[test]
fn a_value_outside_the_table_is_shown_with_its_unit() {
    let ends = |joint: Case<'_>, end: &str| {
        let said = joint.refused();
        assert!(said.ends_with(end), "{said}");
    };
    // From 150 °C on, a melting point is taken for kelvin and refused when the record is read. Below, the table refuses it.
    let kelvin = contact(own("300.15", "0.3"), own("150", "0"));
    let said = Record::read(&kelvin.text()).unwrap_err().to_string();
    assert!(
        said.contains("melting is 300.15 °C, which looks like kelvin"),
        "{said}"
    );
    let high = contact(own("149", "0.3"), own("150", "0"));
    ends(high, "range, 18 to 38 °C: it is 148.7 to 149.3");
    let joules = contact(own("27", "0"), own("200000", "0"));
    ends(joules, "range, 50 to 250 J/g: it is 200000");
    let cold = both(own("22", "0"), own("150", "0"), own("4", "0"));
    ends(cold, "range, 20 to 28 °C: it is 18");
    let close = contact(own("37.9", "0.101"), own("150", "0"));
    ends(close, "it is 37.8 to just over 38");
}

#[test]
fn a_margin_that_only_touches_zero_stays_open() {
    let study = Study::published().unwrap();
    // The reference takes up most at 23.315 °C, a point of the table. Its range holds that point off every cut.
    let mut case = contact(own("27", "0"), own("113.4", "0"));
    case.reference[0] = own("23.315", "0");
    let at_peak = case.record();
    case.reference[0] = own("23.415", "0.3");
    let mut record = case.record();
    let lowest = |fusion: Rational| {
        let mut one = at_peak.clone();
        one.rival.fusion.center = fusion;
        study.joint(&one).unwrap().each[0].range.lo()
    };
    // Between two table points the margin is linear in the fusion heat, so two values give its zero.
    let (a, b) = (n("151"), n("152"));
    let (at_a, at_b) = (lowest(a), lowest(b));
    assert!(at_a.is_negative() && at_b > Rational::ZERO);
    let share = at_a.checked_div(at_a.checked_sub(at_b).unwrap()).unwrap();
    let zero = a.checked_add(share).unwrap();
    assert_eq!(lowest(zero), Rational::ZERO);

    record.rival.fusion.center = zero;
    let touching = study.joint(&record).unwrap().all;
    assert_eq!((touching.verdict, touching.open), (OPEN, 1));
    assert!(touching.holds.is_some() && touching.fails.is_none() && touching.unclear.is_none());
    // The search gives up on one small piece. It does not cut for ever.
    assert!(touching.boxes < 100, "{}", touching.boxes);
    record.rival.fusion.center = zero.checked_add(n("0.01")).unwrap();
    assert_eq!(study.joint(&record).unwrap().all.verdict, YES);
}

#[test]
fn all_129_small_sets_of_states_get_the_verdict_of_the_definition() {
    let signs = [-1, 0, 1].map(Rational::integer);
    let states: Vec<[Rational; 2]> = signs.iter().flat_map(|u| signs.map(|v| [*u, v])).collect();
    let verdict = |state: &[Rational; 2]| of_margins(&state.map(RationalInterval::point));
    let (mut count, mut apart, mut common) = ([0; 3], 0, 0);
    for bits in 1_u32..1 << states.len() {
        if bits.count_ones() > 3 {
            continue;
        }
        let mut set: Vec<_> = (0..states.len())
            .filter(|i| bits >> i & 1 == 1)
            .map(|i| states[i])
            .collect();
        let found = together(set.iter().map(verdict));
        // The definition itself, without the function under test.
        let every = |test: fn(&[Rational; 2]) -> bool| set.iter().all(test);
        let expected = if every(|s| s.iter().all(|m| *m > Rational::ZERO)) {
            YES
        } else if every(|s| s.iter().any(|m| m.is_negative())) {
            NO
        } else {
            OPEN
        };
        assert_eq!(found, expected, "{set:?}");
        count[[YES, NO, OPEN].iter().position(|v| *v == found).unwrap()] += 1;
        let possible = |i: usize| set.iter().any(|s| s[i] > Rational::ZERO);
        if possible(0) && possible(1) {
            apart += 1;
            common += usize::from(set.iter().any(|s| verdict(s) == YES));
        }
        set.reverse();
        set.extend(set.clone());
        assert_eq!(together(set.iter().map(verdict)), found);
    }
    assert_eq!((count, apart, common), ([1, 25, 103], 61, 37));
    assert_eq!(together([]), OPEN);
}

/// The margins at one state, by the older functions for one duty.
fn margins_at(state: [Rational; 5], cold: Option<Rational>) -> Vec<(Rational, Rational)> {
    let study = Study::published().unwrap();
    let zero = Rational::ZERO;
    let foam = |melting_c, fusion_j_g| Foam {
        melting_c,
        fusion_j_g,
        melting_error_k: zero,
        fusion_error_j_g: zero,
    };
    let rival = foam(state[0], state[1]);
    let mut decisions = Vec::new();
    if let Some(cold) = cold {
        decisions.push(study.recharge(&rival, (cold, zero), n("0.9")).unwrap());
    }
    let reference = foam(state[3], state[4]);
    decisions.push(study.contact(&rival, &reference, Dwell::HalfHour).unwrap());
    decisions
        .iter()
        .map(|d| (d.range.lo(), d.range.hi()))
        .collect()
}

fn same(witness: &Witness, cold: bool) {
    let below = cold.then(|| witness.state[0].checked_sub(witness.state[2]).unwrap());
    let found: Vec<_> = witness.margins.iter().map(|m| (m.lo(), m.hi())).collect();
    assert_eq!(found, margins_at(witness.state, below));
}

#[test]
fn sampled_states_never_contradict_a_verdict() {
    let mut seed = 0x0051_8103_u64;
    let mut below = |limit: u64| {
        // A 64-bit LCG with Knuth's constants. The high bits are the good ones.
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) % limit
    };
    let mut seen = [0_usize; 3];
    for _ in 0..60 {
        let hundredths = |value: u64| format!("{}.{:02}", value / 100, value % 100);
        let values = [
            hundredths(2500 + below(300)),
            hundredths(below(60)),
            hundredths(8000 + below(9000)),
            hundredths(below(600)),
            hundredths(150 + below(200)),
            hundredths(below(80)),
            hundredths(below(30)),
        ];
        let shared = (below(2) == 0).then_some("scale");
        let mut case = both(
            (&values[0], &values[1], shared),
            own(&values[2], &values[3]),
            own(&values[4], &values[5]),
        );
        case.reference[0] = ("25.69", &values[6], shared);
        let joint = case.ask();
        for witness in [&joint.all.holds, &joint.all.fails, &joint.all.unclear]
            .into_iter()
            .flatten()
        {
            same(witness, true);
        }
        match joint.all.verdict {
            YES => seen[0] += 1,
            NO => seen[1] += 1,
            OPEN => seen[2] += 1,
        }
        for _ in 0..12 {
            // A tenth of the way at a time, from one end of each error to the other.
            let mut z = || Rational::new(i128::from(below(21)) - 10, 10).unwrap();
            let (a, b, c, d) = (z(), z(), z(), z());
            let d = if shared.is_some() { a } else { d };
            let move_by = |value: &str, error: &str, z: Rational| {
                n(value)
                    .checked_add(n(error).checked_mul(z).unwrap())
                    .unwrap()
            };
            let melting = move_by(&values[0], &values[1], a);
            let cold = move_by(&values[4], &values[5], c);
            let state = [
                melting,
                move_by(&values[2], &values[3], b),
                melting.checked_sub(cold).unwrap(),
                move_by("25.69", &values[6], d),
                n("103.4"),
            ];
            let margins = margins_at(state, Some(cold));
            let holds = margins.iter().all(|(lo, _)| *lo > Rational::ZERO);
            let fails = margins.iter().any(|(_, hi)| *hi < Rational::ZERO);
            assert!(joint.all.verdict != YES || holds, "{values:?} {state:?}");
            assert!(joint.all.verdict != NO || fails, "{values:?} {state:?}");
        }
    }
    // Otherwise the agreement would mean little.
    assert!(seen.iter().all(|count| *count >= 5), "{seen:?}");
}

/// The questions of `docs/delivery/FW-77/decide_parity.py`, with the answers of the Python program.
const PARITY: &str = include_str!("../../fchem-cli/tests/data/decide_touch_parity.tsv");

#[test]
fn one_duty_alone_gets_the_answer_of_the_python_program() {
    let study = Study::published().unwrap();
    let (mut answered, mut refused) = (0, 0);
    for line in PARITY.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let fields: Vec<&str> = line.split('\t').collect();
        let words: Vec<&str> = fields[0].split_whitespace().collect();
        let option = |name: &str, nth: usize, default: &'static str| {
            let at = words.iter().position(|w| *w == name);
            at.map_or(default, |at| words[at + nth])
        };
        let is_contact = words[0] == "contact";
        let mut case = both(
            own(words[1], option("--errors", 1, "0")),
            own(words[2], option("--errors", 2, "0")),
            own(
                option("--supercooling", 1, "0"),
                option("--supercooling-error", 1, "0"),
            ),
        );
        case.reference[0].1 = option("--reference-errors", 1, "0");
        case.reference[1].1 = option("--reference-errors", 2, "0");
        case.contact = is_contact;
        if is_contact {
            case.cold = None;
        }
        let text = case
            .text()
            .replace(
                "seconds = \"1800\"",
                &format!("seconds = \"{}\"", option("--seconds", 1, "1800")),
            )
            .replace(
                "target = \"0.9\"",
                &format!("target = \"{}\"", option("--threshold", 1, "0.9")),
            );
        let joint = Record::read(&text)
            .and_then(|record| record.resolve(None))
            .ok()
            .and_then(|handoff| match handoff {
                Handoff::Ready(record) => study.joint(&record).ok(),
                Handoff::Needs(needs) => panic!("{line}: {needs:?}"),
            });
        if fields[1] == "refused" {
            assert!(joint.is_none(), "{line}");
            refused += 1;
            continue;
        }
        let joint = joint.unwrap_or_else(|| panic!("refused: {line}"));
        let [one] = &joint.each[..] else {
            panic!("{line}: {joint:?}")
        };
        let expected = match fields[2] {
            "rival" | "meets" => YES,
            "reference" | "below" => NO,
            _ => OPEN,
        };
        assert_eq!(verdicts(&joint), (expected, vec![expected]), "{line}");
        assert_eq!(
            [one.center, one.range.lo(), one.range.hi()],
            [n(fields[3]), n(fields[4]), n(fields[5])],
            "{line}"
        );
        answered += 1;
    }
    // The table has every duration and every target, and questions that nobody may answer.
    assert!(answered > 180 && refused > 5, "{answered} {refused}");
}

#[test]
fn a_wider_error_can_open_a_verdict_and_never_turn_it() {
    let mut seed = 0x0051_8104_u64;
    let mut below = |limit: u64| {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) % limit
    };
    let hundredths = |value: u64| format!("{}.{:02}", value / 100, value % 100);
    let (mut kept, mut opened) = (0, 0);
    for _ in 0..40 {
        let center = [2500 + below(300), 8000 + below(9000), 150 + below(200)];
        let error = [below(30), below(300), below(40)];
        let more = [below(30), below(300), below(40)];
        let ask = |errors: [u64; 3]| {
            let (c, e) = (center.map(hundredths), errors.map(hundredths));
            let state = both(own(&c[0], &e[0]), own(&c[1], &e[1]), own(&c[2], &e[2]));
            state.ask().all.verdict
        };
        let narrow = ask(error);
        let wide = ask([0, 1, 2].map(|i| error[i] + more[i]));
        assert!(wide == OPEN || wide == narrow, "{center:?} {error:?}");
        kept += usize::from(wide != OPEN);
        opened += usize::from(wide == OPEN && narrow != OPEN);
    }
    // Counted with a Python port of the search.
    assert_eq!((kept, opened), (22, 9));
}

#[test]
fn the_values_of_two_alternatives_are_never_mixed() {
    let alternative = |name: &str, melting: &str, cold: &str| {
        format!(
            "\n[alternative.{name}]\nsource = \"test\"\nvalues = [{{ evidence = \"new-melting\", value = \"{melting}\", unit = \"degC\" }}, {{ evidence = \"new-supercooling\", value = \"{cold}\", unit = \"K\" }}]\n"
        )
    };
    let foam = |melting, cold| both(melting, own("200", "0"), cold);
    let text = foam(own("27", "0"), own("2", "0")).text()
        + &alternative("cool", "21", "0.5")
        + &alternative("warm", "27", "2");
    let record = Record::read(&text).unwrap();
    let study = Study::published().unwrap();
    let found: Vec<Verdict> = record
        .alternatives
        .iter()
        .map(|one| match record.with(one).resolve(None).unwrap() {
            Handoff::Ready(state) => study.joint(&state).unwrap().all.verdict,
            Handoff::Needs(needs) => panic!("{needs:?}"),
        })
        .collect();
    assert_eq!(
        (&found[..], together(found.clone())),
        (&[NO, YES][..], OPEN)
    );
    // The melting point of one with the supercooling of the other would freeze at 19 °C, outside the table.
    let crossed = foam(own("21", "0"), own("2", "0")).refused();
    assert!(crossed.contains("freezing temperature"), "{crossed}");
    // So would a range around both. That says nothing about the two.
    let around = foam(own("24", "3"), own("1.25", "0.75")).refused();
    assert!(around.contains("freezing temperature"), "{around}");
}

/// Melting and freezing were both measured.
fn measured<'a>(melting: Given<'a>, fusion: Given<'a>, freezing: Given<'a>) -> Case<'a> {
    Case {
        measured: true,
        ..both(melting, fusion, freezing)
    }
}

#[test]
fn no_state_freezes_above_its_melting_point() {
    // One scale, so the foam would freeze half a kelvin above its melting point wherever the scale is.
    let (warm, warmer) = (("25", "0.5", Some("dsc")), ("25.5", "0.5", Some("dsc")));
    let never = measured(warm, own("200", "0"), warmer).refused();
    assert!(never.contains("above its melting point"), "{never}");
    // On two scales there are states in which it does not.
    let joint = measured(own("25", "0.5"), own("200", "0"), own("25.5", "0.5")).ask();
    for witness in [&joint.all.holds, &joint.all.fails, &joint.all.unclear]
        .into_iter()
        .flatten()
    {
        assert!(witness.state[2] <= witness.state[0], "{:?}", witness.state);
    }

    // The recharge needs a freezing point above the melting point that the contact needs. Sampled in Python: all 861
    // states with freezing below melting fail, and among the others some hold.
    let mut near = measured(own("23.4", "0.1"), own("250", "0"), own("23.4", "0.1"));
    near.reference = [own("23.315", "0"), own("248.7", "0")];
    let text = near.text();
    assert_eq!(text.matches("target = \"0.9\"").count(), 1);
    let record = Record::read(&text.replace("target = \"0.9\"", "target = \"0.95\"")).unwrap();
    let Handoff::Ready(record) = record.resolve(None).unwrap() else {
        panic!("the record is complete")
    };
    let joint = Study::published().unwrap().joint(&record).unwrap();
    assert_eq!((joint.all.verdict, joint.all.open), (NO, 0));
    assert!(joint.all.holds.is_none() && joint.all.unclear.is_none());
}

#[test]
fn a_measured_freezing_point_gets_the_verdict_of_the_same_supercooling() {
    let fusion = own("200", "0");
    for (freezing, below, verdict) in [("25", "2", YES), ("21", "6", NO)] {
        let one = measured(own("27", "0"), fusion, own(freezing, "0")).ask();
        let other = both(own("27", "0"), fusion, own(below, "0")).ask();
        assert_eq!(verdicts(&one), verdicts(&other), "{freezing}");
        assert_eq!(one.all.verdict, verdict, "{freezing}");
    }
    // The 8 K of the study count for the largest supercooling in the ranges: 32.5 - 23 °C here.
    let deep = measured(own("32", "0.5"), own("240", "5"), own("23.4", "0.4")).refused();
    assert!(deep.contains("the supercooling leaves"), "{deep}");
}

#[test]
fn the_advice_names_what_was_measured() {
    // At 23 °C it gives back too little and at 23.5 °C enough, as sampled in Python.
    let settled = |cold: Given<'static>, measured: bool| {
        let mut case = both(own("27", "0"), own("200", "0"), cold);
        (case.contact, case.measured) = (false, measured);
        let joint = case.ask();
        assert_eq!(joint.all.verdict, OPEN);
        joint.settled_by
    };
    assert_eq!(
        settled(own("3.4", "1"), false),
        [vec![Unsure::Supercooling]]
    );
    assert_eq!(settled(own("23.6", "1"), true), [vec![Unsure::Freezing]]);
    assert_eq!(
        (Unsure::Supercooling.as_str(), Unsure::Freezing.as_str()),
        ("supercooling", "freezing")
    );
}

/// If the whole error of a value is one that another value shares, then confirming either value fixes that error for both.
#[test]
fn a_confirmed_value_fixes_the_error_that_it_shares() {
    let reference = [own("25.69", "0.2"), own("103.4", "2")];
    let dsc = Some("dsc");
    let below = Case {
        reference,
        ..both(("28.5", "0.6", dsc), own("170", "5"), ("0.8", "0.6", dsc))
    };
    let joint = below.ask();
    assert_eq!(verdicts(&joint), (OPEN, vec![YES, OPEN]));
    assert_eq!(
        joint.settled_by,
        [vec![Unsure::Melting], vec![Unsure::Supercooling]]
    );

    let measured = Case {
        reference,
        measured: true,
        ..both(
            ("26.83", "0.54", dsc),
            own("106.82", "5.33"),
            ("24.23", "0.11", dsc),
        )
    };
    let joint = measured.ask();
    assert_eq!(verdicts(&joint), (OPEN, vec![YES, OPEN]));
    assert_eq!(
        joint.settled_by,
        [vec![Unsure::Melting], vec![Unsure::Freezing]]
    );

    // With an error of its own besides, a confirmed melting point says only that the two cancel. The freezing temperature
    // could then leave the table, so this value promises nothing. That is no reason to refuse the question.
    let one = "half_width = \"0.6\", unit = \"K\", means = \"range\", source = \"test\", shared = \"dsc\" }]";
    let two = one.replace(
        "}]",
        "}, { half_width = \"0.05\", unit = \"K\", means = \"range\", source = \"test\" }]",
    );
    let text = below.text().replacen(one, &two, 1);
    let Handoff::Ready(record) = Record::read(&text).unwrap().resolve(None).unwrap() else {
        panic!("{text}")
    };
    assert_eq!(record.rival.melting.widths.len(), 2);
    let joint = Study::published().unwrap().joint(&record).unwrap();
    assert_eq!(joint.all.verdict, OPEN);
    assert_eq!(joint.settled_by, [vec![Unsure::Supercooling]]);
}
