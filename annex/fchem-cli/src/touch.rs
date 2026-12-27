//! `fchem meso touch`: how much heat a foam of one's own takes up from the skin (fc-bd-001-aibjf).
//!
//! The calculation is `fchem_rung_meso::touch`. This module reads the arguments, asks when a value looks like one in
//! another unit, and writes the record.

mod pair;
mod scan;

use std::collections::BTreeMap;
use std::ops::RangeInclusive;

use fchem_elements::Rational;
use fchem_rung_meso::touch::{Answer, Contact, Layer, Melting};
use fchem_rung_network::digits;

use crate::envelope::{Outcome, Refused};
use crate::json;
use crate::sources::Sources;

pub(crate) const USAGE: &str = "fchem meso touch --thickness-mm MM --conductivity W_MK --density KG_M3 --heat-capacity J_GK [--pcm-share SHARE --melting ONSET_C END_C --fusion-heat J_G | --pcm-share SHARE --ideal-pair FIRST_SHARE --first NAME G_MOL MELT_K J_G --second NAME G_MOL MELT_K J_G | --instantaneous-scan FILE|- --cycle N --scan-gain G --scan-mass-mg MG] --start START_C --skin SKIN_C --resistance M2K_W --source TEXT [--seconds SECONDS...]";

/// Each option and how many values it takes. 0 stands for one or more.
const OPTIONS: [(&str, usize); 19] = [
    ("--thickness-mm", 1),
    ("--conductivity", 1),
    ("--density", 1),
    ("--heat-capacity", 1),
    (SHARE, 1),
    (MELTING, 2),
    (FUSION, 1),
    (pair::RECIPE, 1),
    (pair::FIRST, 4),
    (pair::SECOND, 4),
    (scan::FILE, 1),
    (scan::CYCLE, 1),
    (scan::GAIN, 1),
    (scan::MASS, 1),
    ("--start", 1),
    ("--skin", 1),
    ("--resistance", 1),
    ("--source", 1),
    ("--seconds", 0),
];
const SHARE: &str = "--pcm-share";
const MELTING: &str = "--melting";
const FUSION: &str = "--fusion-heat";
/// The three options of a uniform melting interval.
const PCM: [&str; 3] = [SHARE, MELTING, FUSION];
/// First touch, half an hour, one night.
const SECONDS: [&str; 3] = ["60", "1800", "28800"];
const MOST_TIMES: usize = 12;
/// Limits in °C. Between them, a temperature of a room or a body in kelvin is always too high.
const COLDEST: i128 = -100;
const HOTTEST_SKIN: i128 = 50;
const HOTTEST_MELTING: i128 = 100;
/// The highest contact resistance in m² K/W.
const MOST_RESISTANCE: i128 = 2;

const LIMITATIONS: [&str; 6] = [
    "The skin keeps one temperature, as if blood flow replaced all the heat it gives. Skin that cools gives less.",
    "The resistance stands for cover, air gaps and pressure, and it does not change. Only a measurement on your construction gives it.",
    "Heat flows straight into the layer, and none leaves at its back or its sides. The weight on a foam makes it thinner and denser: give thickness, density and conductivity as they are under it.",
    "The material melts without delay, evenly between the two temperatures of --melting. What melts below the temperature of --start counts as melted before the touch.",
    "The numerical error is the error of the calculation only. Repeat the question with the ends of your ranges to see what the errors of the inputs do.",
    "Heat taken up is not a comfort or coolness rating.",
];

const SCAN_LIMITS: [&str; 8] = [
    LIMITATIONS[0],
    LIMITATIONS[1],
    LIMITATIONS[2],
    "This scenario treats the excess signal on one programmed ramp as an instantaneous local heating law, zero outside the scan. It does not resolve lag, rate dependence, cooling or recharge.",
    "Use current foam properties, the same conditioning history and sensible heat capacity alone. If mass_basis is assumed, the later coupon mass was not recorded.",
    "scan_heat_share includes signal below the starting temperature. scan_uptake_kj_m2 counts only the change. Neither measures the fraction melted. if_no_scan_kj_m2 omits the excess and recalculates heat flow.",
    "Errors estimate discretization of total and comparison heat and flow only. They do not cover inputs, scan shape, share, uptake or the physical assumptions.",
    LIMITATIONS[5],
];

fn wrong(what: String) -> Refused {
    Refused::usage(what, format!("Usage: {USAGE}"))
}

fn outside(what: String, fix: String) -> Refused {
    Refused::typed("FCHEM-RUNG-OUT-OF-DOMAIN", what, fix)
}

/// One end of the range for a number: its place as a fraction, and what to do about a number beyond it.
#[derive(Clone, Copy)]
struct End {
    at: (i128, i128),
    fix: &'static str,
    /// Other units that the number may be in, and their size in the unit of this command.
    other: &'static [(&'static str, f64)],
}

/// One number of the command line, as typed and as a value.
struct Number<'a> {
    option: &'a str,
    typed: &'a str,
    value: Rational,
}

impl<'a> Number<'a> {
    fn read(option: &'a str, typed: &'a str) -> Result<Self, Refused> {
        let value = typed
            .parse()
            .map_err(|_| wrong(format!("{option}: {typed:?} is not a plain decimal number")))?;
        Ok(Self {
            option,
            typed,
            value,
        })
    }

    fn float(&self) -> f64 {
        float(self.value)
    }

    fn beyond(&self, unit: &str, side: &str, limit: Rational, fix: String) -> Refused {
        let (option, typed, limit) = (self.option, self.typed, digits(limit));
        outside(
            format!("{option}: {typed}{unit} is {side} {limit}{unit}, the limit of this command"),
            fix,
        )
    }

    /// The value, unless it lies beyond one of the two ends.
    fn within(&self, unit: &str, lowest: End, highest: End) -> Result<f64, Refused> {
        let ratio = |(top, bottom)| Rational::new(top, bottom);
        let (low, high) = (ratio(lowest.at)?, ratio(highest.at)?);
        let (side, limit, end) = if self.value < low {
            ("below", low, lowest)
        } else if self.value > high {
            ("above", high, highest)
        } else {
            return Ok(self.float());
        };
        let readings = end
            .other
            .iter()
            .map(|(from, size)| (*from, self.float() * size));
        let fix = self.readings(end.fix, unit, float(low)..=float(high), readings);
        Err(self.beyond(unit, side, limit, fix))
    }

    /// `fix`, then what the number is in the unit of this command if it was meant in another one. A reading that this
    /// command would refuse too is left out.
    fn readings(
        &self,
        fix: &str,
        unit: &str,
        allowed: RangeInclusive<f64>,
        readings: impl IntoIterator<Item = (&'static str, f64)>,
    ) -> String {
        let mut fix = fix.to_owned();
        for (from, converted) in readings {
            if allowed.contains(&converted) {
                fix += &format!(" {} {from} is {}{unit}.", self.typed, short(converted, 5));
            }
        }
        fix
    }

    /// What to type when the number was meant in kelvin or in degrees Fahrenheit.
    fn in_celsius(&self, highest: f64) -> String {
        let value = self.float();
        let hundredths = |celsius: f64| (celsius * 100.0).round() / 100.0;
        self.readings(
            "Give every temperature in °C.",
            " °C",
            COLDEST as f64..=highest,
            [
                ("K", hundredths(value - 273.15)),
                ("°F", hundredths((value - 32.0) / 1.8)),
            ],
        )
    }

    /// A temperature in °C.
    fn celsius(&self, highest: i128) -> Result<f64, Refused> {
        let (low, high) = (Rational::integer(COLDEST), Rational::integer(highest));
        let (side, limit) = if self.value > high {
            ("above", high)
        } else if self.value < low {
            ("below", low)
        } else {
            return Ok(self.float());
        };
        Err(self.beyond(" °C", side, limit, self.in_celsius(highest as f64)))
    }
}

fn float(value: Rational) -> f64 {
    value.numerator() as f64 / value.denominator() as f64
}

/// The words after each option.
struct Given<'a>(BTreeMap<&'a str, Vec<&'a str>>);

impl<'a> Given<'a> {
    fn read(args: &'a [String]) -> Result<Self, Refused> {
        let mut given: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        let mut option = None;
        for word in args {
            if word.starts_with("--") {
                if !OPTIONS.iter().any(|(name, _)| name == word) {
                    return Err(wrong(format!("unknown option {word:?}")));
                }
                if given.insert(word, Vec::new()).is_some() {
                    return Err(wrong(format!("{word} is given twice")));
                }
                option = Some(word.as_str());
            } else if let Some(values) = option.and_then(|name| given.get_mut(name)) {
                values.push(word);
            } else {
                return Err(wrong(format!("{word:?} stands before the first option")));
            }
        }
        for (name, count) in OPTIONS {
            let Some(values) = given.get(name) else {
                continue;
            };
            let enough = if count == 0 {
                (1..=MOST_TIMES).contains(&values.len())
            } else {
                values.len() == count
            };
            if !enough {
                let takes = match count {
                    0 => format!("1 to {MOST_TIMES} values"),
                    1 => "one value".to_owned(),
                    more => format!("{more} values"),
                };
                let hint = if name == "--source" {
                    ". Put a text with spaces in quotes"
                } else {
                    ""
                };
                return Err(wrong(format!(
                    "{name} takes {takes}, not {}{hint}",
                    values.len()
                )));
            }
        }
        let paired = pair::FLAGS.iter().any(|name| given.contains_key(name));
        let pcm = PCM.iter().any(|name| given.contains_key(name));
        let scanned = scan::FLAGS.iter().any(|name| given.contains_key(name));
        if paired && (given.contains_key(MELTING) || given.contains_key(FUSION) || scanned) {
            return Err(wrong(
                "use --ideal-pair with --pcm-share, --first and --second only in place of a melting interval or whole-foam scan".to_owned(),
            ));
        }
        if pcm && scanned {
            return Err(wrong(
                "the whole-composite scan already includes its loading. Leave out --pcm-share, --melting and --fusion-heat".to_owned(),
            ));
        }
        let optional = |name: &str| {
            name == "--seconds"
                || !paired && pair::FLAGS.contains(&name)
                || paired && matches!(name, MELTING | FUSION)
                || !paired && !pcm && PCM.contains(&name)
                || !scanned && scan::FLAGS.contains(&name)
        };
        let missing: Vec<&str> = OPTIONS
            .iter()
            .map(|(name, _)| *name)
            .filter(|name| !given.contains_key(name) && !optional(name))
            .collect();
        if !missing.is_empty() {
            return Err(wrong(format!("not given: {}", missing.join(", "))));
        }
        Ok(Self(given))
    }

    fn words(&self, option: &str) -> &[&'a str] {
        self.0.get(option).map_or(&[], Vec::as_slice)
    }

    /// Value `at` of an option that is given.
    fn number(&self, option: &'a str, at: usize) -> Result<Number<'a>, Refused> {
        let typed = self.words(option).get(at).copied().unwrap_or_default();
        Number::read(option, typed)
    }
}

/// The phase-change material: share of the foam, onset and end of melting in °C, and J per gram of the material.
struct Pcm {
    share: f64,
    onset_c: f64,
    end_c: f64,
    fusion_j_g: f64,
}

struct Question<'a> {
    thickness_mm: f64,
    conductivity: f64,
    density: f64,
    heat_capacity_j_g_k: f64,
    pcm: Option<Pcm>,
    contact: Contact,
    seconds: Vec<Number<'a>>,
    source: &'a str,
}

impl<'a> Question<'a> {
    fn read(given: &Given<'a>) -> Result<Self, Refused> {
        let thickness = "Give the thickness in mm.";
        let thickness_mm = given.number("--thickness-mm", 0)?.within(
            " mm",
            End {
                at: (1, 2),
                fix: thickness,
                other: &[("m", 1000.0), ("cm", 10.0), ("in", 25.4)],
            },
            End {
                at: (1000, 1),
                fix: thickness,
                other: &[("µm", 0.001)],
            },
        )?;
        let conductivity = "Give the conductivity in W/(m K). Most foams have 0.03 to 0.06.";
        let conductivity = given.number("--conductivity", 0)?.within(
            " W/(m K)",
            End {
                at: (1, 1000),
                fix: conductivity,
                other: &[],
            },
            End {
                at: (10, 1),
                fix: conductivity,
                other: &[("mW/(m K)", 0.001)],
            },
        )?;
        let density = "Give the density in kg/m³.";
        let density = given.number("--density", 0)?.within(
            " kg/m³",
            End {
                at: (5, 1),
                fix: density,
                other: &[("g/cm³", 1000.0), ("lb/ft³", 16.018_463)],
            },
            End {
                at: (25_000, 1),
                fix: density,
                other: &[("g/m³", 0.001)],
            },
        )?;
        let capacity = "Give the heat capacity in J/(g K). Most foams have 1.3 to 2.";
        let heat_capacity_j_g_k = given.number("--heat-capacity", 0)?.within(
            " J/(g K)",
            End {
                at: (1, 20),
                fix: capacity,
                other: &[],
            },
            End {
                at: (15, 1),
                fix: capacity,
                other: &[("J/(kg K)", 0.001)],
            },
        )?;

        let pcm = Pcm::read(given)?;
        let start = given.number("--start", 0)?;
        let skin = given.number("--skin", 0)?;
        let skin_c = skin.celsius(HOTTEST_SKIN)?;
        if start.value >= skin.value {
            // No foam is this warm before it is touched.
            let fix = if start.value > Rational::integer(45) {
                start.in_celsius(skin_c)
            } else {
                "Give the temperature of the foam before the touch to --start, and that of the skin to --skin.".to_owned()
            };
            return Err(outside(
                format!(
                    "--start: a foam of {} °C is not colder than skin of {} °C, so it takes up no heat",
                    start.typed, skin.typed
                ),
                fix,
            ));
        }

        let start_c = start.celsius(HOTTEST_SKIN)?;
        if skin_c <= start_c {
            return Err(outside(
                "the two temperatures coincide at working precision".to_owned(),
                "Give a resolvable temperature difference between the foam and the skin."
                    .to_owned(),
            ));
        }

        let resistance = given.number("--resistance", 0)?;
        let most = Rational::integer(MOST_RESISTANCE);
        if resistance.value > most {
            let typed = resistance.float();
            let fix = resistance.readings(
                "Give the resistance in m² K/W. It is one divided by the conductance.",
                " m² K/W",
                0.0..=float(most),
                [
                    ("tog", 0.1 * typed),
                    ("clo", 0.155 * typed),
                    ("W/(m² K)", 1.0 / typed),
                ],
            );
            return Err(resistance.beyond(" m² K/W", "above", most, fix));
        }
        if resistance.value < Rational::ZERO {
            let fix = "Give the resistance in m² K/W. 0 is perfect contact.".to_owned();
            return Err(resistance.beyond(" m² K/W", "below", Rational::ZERO, fix));
        }

        let numbers = given.words("--seconds");
        let numbers = if numbers.is_empty() {
            &SECONDS[..]
        } else {
            numbers
        };
        let seconds: Result<Vec<_>, _> = numbers
            .iter()
            .map(|typed| Number::read("--seconds", typed))
            .collect();
        let seconds = seconds?;
        for time in &seconds {
            let [lowest, highest] = [(1, 10), (604_800, 1)].map(|at| End {
                at,
                fix: "Give the length of the contact in seconds. One night is 28800.",
                other: &[],
            });
            time.within(" s", lowest, highest)?;
        }

        let [source] = given.words("--source") else {
            return Err(wrong("--source takes one value".to_owned()));
        };
        if source.trim().is_empty() {
            return Err(wrong("say where the values come from".to_owned()));
        }
        Ok(Self {
            thickness_mm,
            conductivity,
            density,
            heat_capacity_j_g_k,
            pcm,
            contact: Contact {
                start_c,
                skin_c,
                resistance_m2_k_w: resistance.float(),
            },
            seconds,
            source,
        })
    }

    fn layer(&self) -> Layer {
        Layer {
            thickness_m: self.thickness_mm / 1000.0,
            conductivity_w_m_k: self.conductivity,
            density_kg_m3: self.density,
            heat_capacity_j_kg_k: self.heat_capacity_j_g_k * 1000.0,
            melting: self.pcm.as_ref().map(|pcm| Melting {
                onset_c: pcm.onset_c,
                end_c: pcm.end_c,
                heat_j_kg: pcm.share * pcm.fusion_j_g * 1000.0,
            }),
        }
    }
}

impl Pcm {
    const MIN: End = End {
        at: (1, 1_000_000),
        fix: "For a foam without phase-change material, leave out --pcm-share, --melting and --fusion-heat.",
        other: &[],
    };

    fn share(given: &Given<'_>) -> Result<Rational, Refused> {
        let share = given.number(SHARE, 0)?;
        share.within(
            "",
            Self::MIN,
            End {
                at: (1, 1),
                fix: "Give the share as a number up to 1.",
                other: &[("%", 0.01)],
            },
        )?;
        Ok(share.value)
    }

    fn read(given: &Given<'_>) -> Result<Option<Self>, Refused> {
        if given.words(SHARE).is_empty() || given.0.contains_key(pair::RECIPE) {
            return Ok(None);
        }
        let share = float(Self::share(given)?);
        let fusion_j_g = given.number(FUSION, 0)?.within(
            " J/g",
            Self::MIN,
            End {
                at: (3000, 1),
                fix: "Give the heat of fusion in J per gram of phase-change material.",
                other: &[("J/kg", 0.001)],
            },
        )?;
        let (onset, end) = (given.number(MELTING, 0)?, given.number(MELTING, 1)?);
        let (onset_c, end_c) = (
            onset.celsius(HOTTEST_MELTING)?,
            end.celsius(HOTTEST_MELTING)?,
        );
        if end_c < onset_c {
            return Err(outside(
                format!(
                    "--melting: the end at {} °C lies below the onset at {} °C",
                    end.typed, onset.typed
                ),
                "Give the onset first, then the end of the melting peak on heating.".to_owned(),
            ));
        }
        Ok(Some(Self {
            share,
            onset_c,
            end_c,
            fusion_j_g,
        }))
    }
}

/// A JSON number with a fixed number of decimals and no minus before a zero.
fn fixed(value: f64, places: usize) -> String {
    let text = format!("{value:.places$}");
    let zero = text.chars().all(|c| matches!(c, '-' | '0' | '.'));
    if zero {
        text.trim_start_matches('-').to_owned()
    } else {
        text
    }
}

/// At most this many decimals, for an advice.
fn short(value: f64, places: usize) -> String {
    let text = fixed(value, places);
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// Rounded up, plus what rounding the value itself to as many decimals can add.
fn error(value: f64, places: usize) -> String {
    let one = 10_f64.powi(places as i32);
    fixed(((value * one).ceil() + 1.0) / one, places)
}

/// `plain` is the answer for the same foam when nothing melts. A foam without phase-change material has none.
fn row(
    time: &Number<'_>,
    contact: &Contact,
    found: &Answer,
    plain: Option<&Answer>,
    scan: Option<&scan::Scan>,
) -> String {
    let moment = &found.moment;
    // One error for both heats.
    let error_j_m2 = plain
        .map_or(0.0, |plain| plain.error_j_m2)
        .max(found.error_j_m2);
    let melting = plain.map_or_else(String::new, |plain| {
        if let Some(scan) = scan {
            return scan.fields(plain.moment.heat_j_m2, moment.melted);
        }
        format!(
            "\"if_nothing_melted_kj_m2\":{},\"melted_share\":{},",
            fixed(plain.moment.heat_j_m2 / 1000.0, 4),
            fixed(moment.melted, 4)
        )
    });
    format!(
        "{{\"seconds\":{},\"heat_kj_m2\":{},\"numerical_error_kj_m2\":{},{melting}\"heat_flow_w_m2\":{},\"heat_flow_error_w_m2\":{},\"surface_c\":{},\"surface_error_c\":{},\"cells\":{}}}",
        time.float(),
        fixed(moment.heat_j_m2 / 1000.0, 4),
        error(error_j_m2 / 1000.0, 4),
        fixed(moment.flow_w_m2, 2),
        error(found.flow_error_w_m2, 2),
        fixed(moment.surface_c, 2),
        error(found.flow_error_w_m2 * contact.resistance_m2_k_w, 2),
        found.cells
    )
}

pub(crate) fn takes_scan(args: &[String]) -> bool {
    Given::read(args).is_ok_and(|given| given.0.contains_key(scan::FILE))
}

fn budget(time: &Number<'_>) -> Refused {
    Refused::resource(
        "FCHEM-WK-BUDGET",
        format!(
            "the calculation for {} s takes more steps than this command allows",
            time.typed
        ),
        "Ask for a shorter time. The thinner a layer is and the better it conducts heat, the more steps it takes.",
    )
}

pub(crate) fn touch(args: &[String], sources: &Sources) -> Outcome {
    let given = Given::read(args)?;
    let asked = Question::read(&given)?;
    if given.0.contains_key(pair::RECIPE) {
        return pair::compare(&given, &asked);
    }
    let (layer, contact) = (asked.layer(), asked.contact);
    let scan = scan::Scan::from_args(&given, sources, layer, &contact)?;
    let plain = (layer.melting.is_some() || scan.is_some()).then_some(Layer {
        melting: None,
        ..layer
    });
    let mut rows = Vec::new();
    for time in &asked.seconds {
        let budget = || budget(time);
        let seconds = time.float();
        let plain = plain
            .as_ref()
            .map(|p| p.after(&contact, seconds).ok_or_else(budget))
            .transpose()?;
        let found = match &scan {
            Some(scan) => scan.layer.after(&contact, seconds),
            None => layer.after(&contact, seconds),
        }
        .ok_or_else(budget)?;
        rows.push(row(time, &contact, &found, plain.as_ref(), scan.as_ref()));
    }
    let (record, most, limits): (&str, f64, &[&str]) = match &scan {
        Some(scan) => (&scan.record, scan.layer.most_j_m2(&contact), &SCAN_LIMITS),
        None => ("", layer.most_j_m2(&contact), &LIMITATIONS),
    };
    let pcm = asked.pcm.as_ref().map_or_else(String::new, |pcm| {
        format!(
            ",\"pcm_share\":{},\"melting_onset_c\":{},\"melting_end_c\":{},\"fusion_heat_j_g\":{}",
            pcm.share, pcm.onset_c, pcm.end_c, pcm.fusion_j_g
        )
    });
    Ok(format!(
        "{{\"schema\":\"fchem.meso-touch.v1\",\"model\":\"one layer, enthalpy method, explicit steps\",\"colour\":\"Estimated\",\"admitted\":false,\"layer\":{{\"thickness_mm\":{},\"conductivity_w_m_k\":{},\"density_kg_m3\":{},\"heat_capacity_j_g_k\":{}{pcm}}},\"contact\":{{\"start_c\":{},\"skin_c\":{},\"resistance_m2_k_w\":{}}},\"source\":{}{record},\"after\":[{}],\"most_kj_m2\":{},\"limitations\":{}}}",
        asked.thickness_mm,
        asked.conductivity,
        asked.density,
        asked.heat_capacity_j_g_k,
        contact.start_c,
        contact.skin_c,
        contact.resistance_m2_k_w,
        json::string(asked.source),
        rows.join(","),
        fixed(most / 1000.0, 4),
        json::strings(limits)
    ))
}
