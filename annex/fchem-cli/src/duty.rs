//! `fchem decide touch joint`: do contact and recharge hold for one and the same foam (FW-81.04)?
//!
//! `fchem_rung_meso::handoff` reads the record of lots, evidence and duties. `fchem_rung_meso::decide_touch::joint` looks
//! at all states in the declared ranges, and `apart` at the measurements that could tell listed alternatives apart. This
//! module confirms a saved `screen melting` result, and writes the answer or what is missing.

use std::collections::BTreeSet;

use fchem_elements::codec::document_hash;
use fchem_elements::{Rational, RationalInterval};
use fchem_rung_meso::decide_touch::apart::{Apart, Pair, apart};
use fchem_rung_meso::decide_touch::joint::{Joint, Unsure, Witness, together, units};
use fchem_rung_meso::decide_touch::{Dwell, GRID, SCENARIO, SOLVER, Study, Verdict, WRITER};
use fchem_rung_meso::handoff::{
    Fault, Freezing, Handoff, Input, Material, Need, Property, Question, Record, Resolved, SCREEN,
    Screen, needs_after,
};

use crate::decide::{down, exact, up};
use crate::envelope::{Outcome, Refused};
use crate::json::{self, Value};
use crate::sources::Sources;
use crate::{replay, screen};

pub(crate) const USAGE: &str =
    "fchem decide touch joint [RECORD.toml|-] [--screen RESULT.json] [--product]";

const SUPERCOOLING: &str = "FCHEM-PROT-SUPERCOOL-UNMODELLED";
const UNRESOLVED: &str = "FCHEM-RUNG-SOURCE-UNRESOLVED";
const NO_LIMIT: &str = "FCHEM-GYM-THRESHOLD-UNSET";

const PRODUCT: &str = "Indeterminate";
const PRODUCT_WHY: &str = "The verdict above is about one model and the ranges in the record. Whether a product is good enough stays open: no owner limit is set for the first touch, for longer contact or for recharge (OPEN-OWN-05, OPEN-OWN-11), nothing measured has validated the model, and repeated use was not asked.";

impl From<Fault> for Refused {
    fn from(fault: Fault) -> Self {
        match fault {
            Fault::Record { what, fix } => Self::usage(what, fix),
            Fault::Refused(refusal) => refusal.into(),
        }
    }
}

fn wrong(what: impl Into<String>) -> Refused {
    Refused::usage(what, format!("Usage: {USAGE}"))
}

#[derive(Default)]
struct Asked<'a> {
    record: Option<&'a str>,
    /// A saved result of `screen melting`.
    screen: Option<&'a str>,
    /// Asks for a verdict about a product.
    product: bool,
}

pub(crate) fn takes_inputs(args: &[String]) -> bool {
    arguments(args).is_ok_and(|asked| {
        // A product verdict requires the owner's thresholds, never the traces.
        // Still expose two pipes to validate_stdin, which rejects them before I/O.
        !asked.product || (asked.record == Some("-") && asked.screen == Some("-"))
    })
}

fn arguments(args: &[String]) -> Result<Asked<'_>, Refused> {
    let mut asked = Asked::default();
    let mut rest = args;
    if let [first, more @ ..] = args
        && !first.starts_with("--")
    {
        asked.record = Some(first);
        rest = more;
    }
    loop {
        rest = match rest {
            [] => break,
            [flag, more @ ..] if flag == "--product" && !asked.product => {
                asked.product = true;
                more
            }
            [flag, file, more @ ..]
                if flag == "--screen" && asked.screen.is_none() && !file.starts_with("--") =>
            {
                asked.screen = Some(file);
                more
            }
            [flag, ..] if flag == "--screen" => return Err(wrong("--screen takes one file, once")),
            [other, ..] => return Err(wrong(format!("unknown argument {other}"))),
        };
    }
    if asked.record.is_none() && asked.screen.is_none() {
        return Err(wrong("name a record of lots and duties, or a saved screen"));
    }
    Ok(asked)
}

/// Nobody but the owner can say what is good enough for a product.
fn no_product_verdict() -> Refused {
    let mut refused = Refused::typed(
        NO_LIMIT,
        "no owner limit is set for contact or recharge (OPEN-OWN-11), so no foam can be called good enough for a product. A target in a record is only the target of that record",
        "Leave out --product to ask whether the foam meets the targets of the record.",
    );
    refused.deciding = Some(
        "The owner's limits for contact and recharge (OPEN-OWN-11), then heat traces of both foams (PROT-TOUCH-02).".to_owned(),
    );
    refused.protocols = vec!["PROT-TOUCH-02".to_owned()];
    refused
}

/// A saved result of `screen melting`. Its command runs again here, and only the new answer is used.
fn saved_screen(file: &str, sources: &Sources) -> Result<Screen, Refused> {
    let (command, now) = replay::confirmed(file, &["screen", "melting"], sources)?;
    if now.get("refusal") != Some(&Value::Null) {
        return Err(Refused::typed(
            UNRESOLVED,
            format!("{file} is a refusal, so it has no melting temperature"),
            "Name a result of screen melting that has an estimate.",
        ));
    }
    let payload = now.get("payload").unwrap_or(&Value::Null);
    let lost = |path: &str| Refused::internal(format!("screen melting gave no usable {path}"));
    let text = |value: &Value, path: &str| -> Result<String, Refused> {
        let text = value.at(path).and_then(Value::as_str);
        text.map(str::to_owned).ok_or_else(|| lost(path))
    };
    let number = |value: &Value, path: &str| -> Result<Rational, Refused> {
        let text = match value.at(path) {
            Some(Value::Text(text) | Value::Number(text)) => text,
            _ => return Err(lost(path)),
        };
        text.parse().map_err(|_| lost(path))
    };
    let list = |path: &str| {
        let items = payload.get(path).and_then(Value::as_array);
        items.ok_or_else(|| lost(path))
    };
    let references = list("references")?
        .iter()
        .map(|reference| Ok((text(reference, "structure")?, number(reference, "tm_K")?)));
    let limitations = list("limitations")?.iter().map(|sentence| {
        let sentence = sentence.as_str().map(str::to_owned);
        sentence.ok_or_else(|| lost("limitations"))
    });
    let bytes = sources
        .text(file)
        .map_err(|why| Refused::usage(format!("cannot read {file}: {why}"), "Check the path."))?;
    Ok(Screen {
        structure: screen::structure(&text(payload, "target.smiles")?)?,
        tm_k: number(payload, "tm_K_exact")?,
        if_references_are_off_k: [
            number(payload, "if_references_are_off.exact_lo")?,
            number(payload, "if_references_are_off.exact_hi")?,
        ],
        worst_past_error_k: number(payload, "worst_past_error_K")?,
        exploratory: payload.get("exploratory") == Some(&Value::Bool(true)),
        references: references.collect::<Result<_, Refused>>()?,
        command,
        result_blake3: format!("b3:{}", document_hash(bytes).to_hex()),
        rule_blake3: text(payload, "rule.blake3")?,
        limitations: limitations.collect::<Result<_, Refused>>()?,
    })
}

fn screen_json(screen: &Screen, used: bool) -> Result<String, Refused> {
    let references: Vec<String> = screen
        .references
        .iter()
        .map(|(name, tm_k)| {
            format!(
                "{{\"structure\":{},\"tm_K\":{}}}",
                json::string(name),
                exact(*tm_k)
            )
        })
        .collect();
    let words: Vec<&str> = std::iter::once("fchem")
        .chain(screen.command.iter().map(String::as_str))
        .collect();
    let [lo, hi] = screen.if_references_are_off_k;
    Ok(format!(
        "{{\"structure\":{},\"tm_K\":{},\"used\":{used},\"exploratory\":{},\"if_references_are_off_K\":{{\"lo\":{},\"hi\":{}}},\"worst_past_error_K\":{},\"references\":[{}],\"command_line\":{},\"result_blake3\":{},\"rule_blake3\":{},\"limitations\":{}}}",
        json::string(&screen.structure.to_string()),
        down(screen.tm_k)?,
        screen.exploratory,
        down(lo)?,
        up(hi)?,
        up(screen.worst_past_error_k)?,
        references.join(","),
        json::strings(&words),
        json::string(&screen.result_blake3),
        json::string(&screen.rule_blake3),
        json::strings(&screen.limitations),
    ))
}

/// The refusal that names what must still be measured.
fn missing(
    needs: &[Need],
    record: Option<&Record>,
    screen: Option<&Screen>,
) -> Result<Refused, Refused> {
    let cold = [Property::Supercooling, Property::Freezing].map(Property::as_str);
    let code = if needs.iter().any(|need| cold.contains(&need.what.as_str())) {
        SUPERCOOLING
    } else {
        UNRESOLVED
    };
    let list: Vec<String> = needs
        .iter()
        .map(|need| format!("{} of {}: {}", need.what, need.about, need.why))
        .collect();
    let fix = match needs.iter().find_map(|need| need.unknowable.as_ref()) {
        Some(why) => format!(
            "The record says that one of them cannot be measured ({why}). Ask about another lot, or measure the heat of the foam itself."
        ),
        None => "Add the values with their errors to the record. One that nobody measured needs status = \"assumed\".".to_owned(),
    };
    let mut refused = Refused::typed(
        code,
        format!("the record does not settle the inputs. {}", list.join(" ")),
        fix,
    );
    let mut measures: Vec<&str> = Vec::new();
    for need in needs.iter().filter(|need| need.unknowable.is_none()) {
        if !measures.contains(&need.measure.as_str()) {
            measures.push(&need.measure);
        }
    }
    refused.deciding = Some(measures.join(" ")).filter(|text| !text.is_empty());
    refused.protocols = ["PROT-DSC-02", "PROT-DSC-60"]
        .iter()
        .take(if code == SUPERCOOLING { 2 } else { 1 })
        .map(|name| (*name).to_owned())
        .collect();
    let needs: Vec<String> = needs
        .iter()
        .map(|need| {
            format!(
                "{{\"about\":{},\"what\":{},\"why\":{},\"measure\":{},\"cannot_be_measured\":{}}}",
                json::string(&need.about),
                json::string(&need.what),
                json::string(&need.why),
                json::string(&need.measure),
                json::optional(need.unknowable.as_deref())
            )
        })
        .collect();
    let meaning = record.map(Record::meaning_blake3);
    refused.payload = Some(format!(
        "{{\"schema\":\"fchem.decide-touch-joint-needs.v1\",\"needs\":[{}],\"screen\":{},\"record_blake3\":{}}}",
        needs.join(","),
        screen.map_or_else(|| Ok("null".to_owned()), |s| screen_json(s, false))?,
        json::optional(meaning.as_deref()),
    ));
    Ok(refused)
}

/// The answer for the lots as recorded, or for one of the listed alternatives.
struct Case<'a> {
    /// The name of the alternative.
    name: Option<&'a str>,
    source: Option<&'a str>,
    material: Resolved,
    joint: Joint,
}

impl Case<'_> {
    fn tag(&self) -> String {
        format!("\"alternative\":{}", json::optional(self.name))
    }

    fn margins(&self) -> Result<Vec<String>, Refused> {
        let duties = self.material.duties.iter();
        duties
            .zip(&self.joint.each)
            .map(|(duty, one)| {
                Ok(format!(
                    "{{{},\"duty\":{},\"verdict\":{},\"at_center\":{},\"center\":{},\"lo\":{},\"hi\":{},\"units\":{},\"allowance\":{},\"exact_lo\":{},\"exact_hi\":{}}}",
                    self.tag(),
                    json::string(&duty.id),
                    json::string(one.found.verdict.as_str()),
                    json::string(one.standing.as_str()),
                    down(one.center)?,
                    down(one.range.lo())?,
                    up(one.range.hi())?,
                    json::string(units(&duty.question)),
                    up(one.allowance)?,
                    exact(one.range.lo()),
                    exact(one.range.hi()),
                ))
            })
            .collect()
    }

    fn witnesses(&self) -> Result<Vec<String>, Refused> {
        let found = &self.joint.all;
        [
            ("holds", &found.holds),
            ("fails", &found.fails),
            ("unclear", &found.unclear),
        ]
        .into_iter()
        .filter_map(|(shows, witness)| Some((shows, witness.as_ref()?)))
        .map(|(shows, witness)| self.witness(shows, witness))
        .collect()
    }

    fn witness(&self, shows: &str, witness: &Witness) -> Result<String, Refused> {
        let [melting, fusion, freezing, old_melting, old_fusion] = witness.state;
        let only = |there: bool, value: Rational| {
            if there {
                exact(value)
            } else {
                "null".to_owned()
            }
        };
        let old = self.material.reference.is_some();
        let duties = self.material.duties.iter();
        let margins = duties
            .zip(&witness.margins)
            .map(|(duty, margin): (_, &RationalInterval)| {
                Ok(format!(
                    "{{\"duty\":{},\"lo\":{},\"hi\":{}}}",
                    json::string(&duty.id),
                    down(margin.lo())?,
                    up(margin.hi())?
                ))
            })
            .collect::<Result<Vec<_>, Refused>>()?;
        Ok(format!(
            "{{{},\"shows\":{},\"melting_C\":{},\"fusion_J_g\":{},\"freezing_C\":{},\"reference_melting_C\":{},\"reference_fusion_J_g\":{},\"margins\":[{}]}}",
            self.tag(),
            json::string(shows),
            exact(melting),
            exact(fusion),
            only(self.material.rival.freezing.is_some(), freezing),
            only(old, old_melting),
            only(old, old_fusion),
            margins.join(","),
        ))
    }

    fn inputs(&self) -> Result<Vec<String>, Refused> {
        let mut rows = Vec::new();
        let materials = [Some(&self.material.rival), self.material.reference.as_ref()];
        for material in materials.into_iter().flatten() {
            rows.push(self.input(material, Property::Melting, &material.melting)?);
            rows.push(self.input(material, Property::Fusion, &material.fusion)?);
            match &material.freezing {
                Some(Freezing::Own(own)) => {
                    rows.push(self.input(material, Property::Freezing, own)?);
                }
                Some(Freezing::Below(cold)) => {
                    rows.push(self.input(material, Property::Supercooling, cold)?);
                }
                None => {}
            }
        }
        Ok(rows)
    }

    fn input(
        &self,
        material: &Material,
        property: Property,
        input: &Input,
    ) -> Result<String, Refused> {
        let errors = input
            .widths
            .iter()
            .map(|width| {
                Ok(format!(
                    "{{\"from\":{},\"half_width\":{},\"means\":{},\"source\":{},\"shared\":{}}}",
                    json::string(&width.from),
                    width.half.map_or_else(|| Ok("null".to_owned()), up)?,
                    json::string(&width.means),
                    json::string(&width.source),
                    json::optional(width.shared.as_deref()),
                ))
            })
            .collect::<Result<Vec<_>, Refused>>()?;
        Ok(format!(
            "{{{},\"role\":{},\"lot\":{},\"property\":{},\"basis\":{},\"value\":{},\"half_width\":{},\"unit\":{},\"from\":{},\"exact\":{},\"errors\":[{}]}}",
            self.tag(),
            json::string(material.lot.role.as_str()),
            json::string(&material.lot.id),
            json::string(property.as_str()),
            json::string(property.wanted()),
            down(input.center)?,
            up(input.error)?,
            json::string(property.unit()),
            json::strings(&input.through),
            exact(input.center),
            errors.join(","),
        ))
    }
}

fn lots(record: &Record) -> Vec<String> {
    record
        .lots
        .iter()
        .map(|lot| {
            let samples: Vec<&String> = lot.samples.iter().collect();
            let structure = lot.structure.map(|chain| chain.to_string());
            format!(
                "{{\"role\":{},\"lot\":{},\"material\":{},\"structure\":{},\"label\":{},\"samples\":{},\"preparation\":{}}}",
                json::string(lot.role.as_str()),
                json::string(&lot.id),
                json::string(&lot.material),
                json::optional(structure.as_deref()),
                json::string(&lot.label),
                json::strings(&samples),
                json::string(&lot.preparation),
            )
        })
        .collect()
}

/// What each duty asks, from which start, and what its number is a share of.
fn duties(record: &Record, study: &Study) -> Result<Vec<String>, Refused> {
    record
        .duties
        .iter()
        .map(|duty| {
            let (asks, seconds, phase, start, counts) = match &duty.question {
                Question::Contact(dwell) => (
                    "The rival takes up more heat than the reference.",
                    dwell.seconds(),
                    "solid, then warmed to",
                    study.room_c,
                    "heat into the foam per skin area",
                ),
                Question::Recharge { .. } => (
                    "The rival gives back more than the target.",
                    Dwell::Night.seconds(),
                    "all liquid at",
                    study.skin_c,
                    "latent heat given back, as a share of the full capacity and not of what melted",
                ),
            };
            let target = match &duty.question {
                Question::Recharge { target } => down(*target)?,
                Question::Contact(_) => "null".to_owned(),
            };
            let observed = duty
                .observed
                .iter()
                .map(|(share, (value, source))| {
                    Ok(format!(
                        "{{\"share\":{},\"value\":{},\"source\":{}}}",
                        json::string(share),
                        down(*value)?,
                        json::string(source)
                    ))
                })
                .collect::<Result<Vec<_>, Refused>>()?;
            // A temperature of the scenario, such as 22 °C, is a short decimal.
            let start = down(start)?;
            let start = start.trim_end_matches('0').trim_end_matches('.');
            Ok(format!(
                "{{\"duty\":{},\"asks\":{},\"seconds\":{seconds},\"starts\":{},\"counts\":{},\"target\":{target},\"target_source\":{},\"observed_not_used\":[{}]}}",
                json::string(&duty.id),
                json::string(asks),
                json::string(&format!("{phase} {start} °C")),
                json::string(counts),
                json::optional(duty.target_source.as_deref()),
                observed.join(","),
            ))
        })
        .collect()
}

/// What would settle an open verdict, in one paragraph.
fn next(verdict: Verdict, cases: &[Case<'_>], told: &Apart, planned: &[String]) -> String {
    if verdict != Verdict::Indeterminate {
        let of = match cases {
            [Case { name: None, .. }] => "",
            _ => " of the listed alternatives",
        };
        return format!(
            "Nothing inside the declared ranges{of} changes this verdict. To test the model, measure the heat of contact and of recharge on both foams."
        );
    }
    let mut out = Vec::new();
    let sets = |sets: &mut dyn Iterator<Item = Vec<String>>| {
        let sets: Vec<String> = sets.map(|set| set.join(" with ")).collect();
        sets.join(", or ")
    };
    if !told.by.is_empty() {
        let by = told.by.iter();
        let names = sets(&mut by.map(|set| set.iter().map(|i| planned[*i].clone()).collect()));
        out.push(format!(
            "The alternatives lead to opposite verdicts. This tells them apart, whatever it reads: {names}."
        ));
    }
    if !told.left.is_empty() {
        out.push(if planned.is_empty() {
            "The alternatives lead to opposite verdicts, and the record plans no measurement. Add one as [measurement.NAME] with its error, and the answer says whether it can tell them apart.".to_owned()
        } else {
            "The planned measurements may give the same readings for two alternatives with opposite verdicts (not_told_apart). Plan one with a smaller error, or of another property.".to_owned()
        });
    }
    for case in cases {
        if case.joint.all.verdict != Verdict::Indeterminate {
            continue;
        }
        let about = case.name.map_or(String::new(), |name| format!("{name}: "));
        out.push(if case.joint.settled_by.is_empty() {
            format!("{about}Even exact inputs at the center values would leave it open, because a margin is inside the error of the table. Measure the heat of contact and of recharge on the foams.")
        } else {
            let by = case.joint.settled_by.iter();
            let names = sets(&mut by.map(|set| set.iter().map(|u| u.as_str().to_owned()).collect()));
            format!("{about}A better value would settle it if it confirms the center value: {names}.")
        });
    }
    out.join(" ")
}

fn pairs(list: &[Pair], cases: &[Case<'_>]) -> String {
    let name = |i: usize| json::string(cases[i].name.unwrap_or_default());
    let rows: Vec<String> = list
        .iter()
        .map(|[one, other]| format!("{{\"one\":{},\"other\":{}}}", name(*one), name(*other)))
        .collect();
    format!("[{}]", rows.join(","))
}

fn rows<'a>(cases: &[Case<'a>], of: fn(&Case<'a>) -> Result<Vec<String>, Refused>) -> Outcome {
    let mut all = Vec::new();
    for case in cases {
        all.extend(of(case)?);
    }
    Ok(format!("[{}]", all.join(",")))
}

fn answer(
    record: &Record,
    screen: Option<&Screen>,
    study: &Study,
    cases: &[Case<'_>],
    told: &Apart,
) -> Outcome {
    let verdict = together(cases.iter().map(|case| case.joint.all.verdict));
    let planned: Vec<String> = record.planned.iter().map(|p| p.id.clone()).collect();
    let alternatives: Vec<String> = cases
        .iter()
        .filter_map(|case| {
            Some(format!(
                "{{\"alternative\":{},\"verdict\":{},\"source\":{}}}",
                json::string(case.name?),
                json::string(case.joint.all.verdict.as_str()),
                json::optional(case.source)
            ))
        })
        .collect();
    let mut settled: Vec<String> = cases
        .iter()
        .flat_map(|case| {
            let sets = case.joint.settled_by.iter();
            sets.map(|set| {
                let names: Vec<&str> = set.iter().copied().map(Unsure::as_str).collect();
                format!(
                    "{{{},\"by\":\"better values\",\"together\":{}}}",
                    case.tag(),
                    json::strings(&names)
                )
            })
        })
        .collect();
    settled.extend(told.by.iter().map(|set| {
        let names: Vec<&String> = set.iter().map(|i| &planned[*i]).collect();
        format!(
            "{{\"alternative\":null,\"by\":\"planned measurements\",\"together\":{}}}",
            json::strings(&names)
        )
    }));
    let search: Vec<String> = cases
        .iter()
        .map(|case| {
            format!(
                "{{{},\"boxes\":{},\"open\":{}}}",
                case.tag(),
                case.joint.all.boxes,
                case.joint.all.open
            )
        })
        .collect();
    let replaced: BTreeSet<&str> = record
        .alternatives
        .iter()
        .flat_map(|one| one.values.keys().map(String::as_str))
        .collect();
    let replaced: Vec<&str> = replaced.into_iter().collect();
    let list = (!replaced.is_empty()).then(|| {
        format!(
            "One of the listed alternatives is taken to be the real foam. The recorded value of {} counts only if an alternative repeats it.",
            replaced.join(" and ")
        )
    });
    let mut seen = BTreeSet::new();
    let assumptions: Vec<&String> = list
        .iter()
        .chain(cases.iter().flat_map(|case| &case.material.conditions))
        .filter(|sentence| seen.insert(sentence.as_str()))
        .collect();
    let used = cases.iter().any(|case| {
        let from = &case.material.rival.melting.through;
        let old = case
            .material
            .reference
            .iter()
            .flat_map(|r| &r.melting.through);
        from.iter().chain(old).any(|step| step == SCREEN)
    });
    let limitations = [
        "This is a model result for one assumed construction and scenario. The heat and recharge values are a table that a Python slab model computed. No Rust kernel did, and the error of that model is unknown and not included.",
        "Each margin is widened by its allowance, the largest error found when the table was checked against the same model on a finer grid. It was measured at those points and is not a bound.",
        "The two duties start from different states. That both hold does not show that a foam recovers between two uses. That question needs the heat over two contacts with the rest between them, the melting and freezing enthalpy of one sample, and the time until it starts to freeze at the temperature of the rest.",
        "A recharged fraction above 1 comes from the allowance. No foam gives back more than its full capacity.",
        "Heat taken up is not a comfort or coolness rating.",
        "Where two inputs share an error, or melting and freezing were both measured, lo and hi of a margin can be wider than what is possible. The verdicts count a shared error once and leave out states in which the foam freezes above its melting point.",
        "The verdict counts every state in the ranges and says nothing about how likely one is.",
    ];
    Ok(format!(
        "{{\"schema\":\"fchem.decide-touch-joint.v1\",\"requirement\":\"One and the same foam meets every duty, each from its own start.\",\"verdict\":{},\"product_verdict\":{},\"product_verdict_because\":{},\"margins\":{},\"next\":{},\"duties\":[{}],\"alternatives\":[{}],\"settled_by\":[{}],\"opposed\":{},\"not_told_apart\":{},\"inputs\":{},\"lots\":[{}],\"witnesses\":{},\"search\":[{}],\"screen\":{},\"record_blake3\":{},\"source\":{{\"grid\":{},\"grid_blake3\":{},\"scenario\":{},\"scenario_blake3\":{},\"computed_by\":{},\"model\":{}}},\"assumptions\":{},\"limitations\":{}}}",
        json::string(verdict.as_str()),
        json::string(PRODUCT),
        json::string(PRODUCT_WHY),
        rows(cases, Case::margins)?,
        json::string(&next(verdict, cases, told, &planned)),
        duties(record, study)?.join(","),
        alternatives.join(","),
        settled.join(","),
        pairs(&told.opposed, cases),
        pairs(&told.left, cases),
        rows(cases, Case::inputs)?,
        lots(record).join(","),
        rows(cases, Case::witnesses)?,
        search.join(","),
        screen.map_or_else(|| Ok("null".to_owned()), |s| screen_json(s, used))?,
        json::string(&record.meaning_blake3()),
        json::string(GRID.path),
        json::string(&format!("b3:{}", GRID.blake3)),
        json::string(SCENARIO.path),
        json::string(&format!("b3:{}", SCENARIO.blake3)),
        json::string(WRITER),
        json::string(SOLVER),
        json::strings(&assumptions),
        json::strings(&limitations),
    ))
}

/// A refusal about one of the listed alternatives names it.
fn about(name: Option<&str>, refused: impl Into<Refused>) -> Refused {
    let mut refused = refused.into();
    if let Some(name) = name {
        refused.what = format!("alternative {name}: {}", refused.what);
    }
    refused
}

/// Do all duties of a record hold for one foam? If the record cannot say, what is missing?
pub(crate) fn joint(args: &[String], sources: &Sources) -> Outcome {
    let asked = arguments(args)?;
    if asked.product {
        return Err(no_product_verdict());
    }
    let screen = asked.screen;
    let screen = screen.map(|file| saved_screen(file, sources)).transpose()?;
    let Some(file) = asked.record else {
        // `arguments` lets this through only with a screen.
        let screen = screen.ok_or_else(|| wrong("name a record of lots and duties"))?;
        return Err(missing(&needs_after(&screen), None, Some(&screen))?);
    };
    let text = sources
        .text(file)
        .map_err(|why| Refused::usage(format!("cannot read {file}: {why}"), "Check the path."))?;
    let record = Record::read(text)?;
    let study = Study::published()?;

    let recorded = [(None, None, record.clone())];
    let listed = record.alternatives.iter();
    let listed: Vec<_> = listed
        .map(|one| {
            (
                Some(one.id.as_str()),
                Some(one.source.as_str()),
                record.with(one),
            )
        })
        .collect();
    let asked = if listed.is_empty() {
        &recorded[..]
    } else {
        &listed
    };
    let mut cases = Vec::new();
    for (name, source, one) in asked {
        let resolved = one.resolve(screen.as_ref());
        let material = match resolved.map_err(|why| about(*name, why))? {
            Handoff::Ready(material) => *material,
            Handoff::Needs(needs) => return Err(missing(&needs, Some(&record), screen.as_ref())?),
        };
        let joint = study.joint(&material).map_err(|why| about(*name, why))?;
        cases.push(Case {
            name: *name,
            source: *source,
            material,
            joint,
        });
    }
    let known: Vec<(Resolved, Verdict)> = cases
        .iter()
        .map(|case| (case.material.clone(), case.joint.all.verdict))
        .collect();
    let told = apart(&known, &record.planned)?;
    answer(&record, screen.as_ref(), study, &cases, &told)
}
