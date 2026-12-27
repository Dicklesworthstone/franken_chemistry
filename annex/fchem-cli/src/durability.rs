//! `fchem durability screen`: the MR47 screen over a written requirement (plan §39.8, §39.10).
//!
//! The screen, the plan assembly and the check against the protocol register are `fchem-claim`'s. This module only
//! selects the applicable default or reads a supplied plan.

use std::collections::BTreeMap;

use fchem_claim::refusal::mr47;
use fchem_claim::refusal::plan::{
    Contingency, CostBasis, CostEstimate, MeasureAction, PlannedAction, ProtocolCitation,
    ProtocolId, Unresolved,
};
use fchem_claim::refusal::plan_assembly::{PlanDeclaration, residual};
use fchem_claim::refusal::requirement::Requirement;
use fchem_claim::refusal::resolvable::{self, ProtocolRegister};
use fchem_claim::refusal::value::DurCode;
use fchem_elements::Rational;
use fchem_formulation::recipe::toml::{self, Value};
use fchem_rung_network::digits as shown;

use crate::envelope::{Outcome, Refused, readable};
use crate::json;
use crate::sources::Sources;

const COATING_PLAN: &str =
    include_str!("../../../data/journeys/j-b-02-coating-refusal/protocols.toml");
const COATING_PLAN_PATH: &str = "data/journeys/j-b-02-coating-refusal/protocols.toml";
const REGISTER: &str =
    include_str!("../../../data/journeys/j-b-02-coating-refusal/expected/protocol_register.tsv");

type Table = BTreeMap<String, Value>;

/// Split at the `[[name]]` headers, which the recipe reader does not take, and read each body with it.
fn sections(text: &str) -> Result<Vec<(String, Table)>, String> {
    let mut sections = vec![(String::new(), String::new())];
    for line in text.lines() {
        if let Some(name) = line
            .trim()
            .strip_prefix("[[")
            .and_then(|l| l.strip_suffix("]]"))
        {
            sections.push((name.to_owned(), String::new()));
        } else if let Some((_, body)) = sections.last_mut() {
            body.push_str(line);
            body.push('\n');
        }
    }
    sections
        .into_iter()
        .map(|(name, body)| Ok((name, toml::parse(&body).map_err(|e| e.to_string())?)))
        .collect()
}

fn text<'a>(table: &'a Table, key: &str) -> Result<&'a str, String> {
    match table.get(key) {
        Some(Value::Str(value)) => Ok(value),
        _ => Err(format!("`{key}` is missing or is not a string")),
    }
}

/// The measurement plan in a `fchem.journey-protocols.v2` file.
fn plan(file: &str) -> Result<PlanDeclaration, String> {
    let sections = sections(file)?;
    let root = &sections[0].1;
    if text(root, "schema_version")? != "fchem.journey-protocols.v2" {
        return Err("schema_version is not fchem.journey-protocols.v2".into());
    }
    let unit = text(root, "cost_unit")?;
    let basis = match text(root, "cost_basis")? {
        "illustrative" => CostBasis::Illustrative,
        "declared" => CostBasis::Declared,
        other => return Err(format!("cost_basis {other:?} is not known")),
    };
    let mut controls: BTreeMap<&str, Option<String>> = BTreeMap::new();
    let mut declaration = PlanDeclaration {
        steps: Vec::new(),
        contingencies: Vec::new(),
    };
    for (name, table) in &sections[1..] {
        match name.as_str() {
            "protocol" => {
                let control = table
                    .contains_key("control")
                    .then(|| text(table, "control").map(str::to_owned))
                    .transpose()?;
                controls.insert(text(table, "id")?, control);
            }
            "step" => {
                let Some(Value::Array(cited)) = table.get("protocols") else {
                    return Err("a step has no protocols".into());
                };
                let protocols = cited
                    .iter()
                    .map(|value| {
                        let Value::Str(id) = value else {
                            return Err("a protocol id is not a string".to_owned());
                        };
                        Ok(ProtocolCitation {
                            id: ProtocolId::parse(id)
                                .ok_or_else(|| format!("{id:?} is not a protocol id"))?,
                            control: controls
                                .get(id.as_str())
                                .ok_or_else(|| format!("{id} has no [[protocol]] entry"))?
                                .clone(),
                        })
                    })
                    .collect::<Result<Vec<_>, String>>()?;
                let cost = |key: &str| text(table, key)?.parse().map_err(|e| format!("{key}: {e}"));
                declaration.steps.push(MeasureAction {
                    label: text(table, "label")?.to_owned(),
                    protocols,
                    cost: CostEstimate {
                        unit: unit.to_owned(),
                        expected: cost("cost_expected")?,
                        range: Some((cost("cost_lo")?, cost("cost_hi")?)),
                        basis,
                    },
                });
            }
            "contingency" => declaration.contingencies.push(Contingency {
                after: text(table, "after")?.to_owned(),
                if_observed: text(table, "if_observed")?.to_owned(),
                then: text(table, "then")?.to_owned(),
            }),
            other => return Err(format!("unknown section [[{other}]]")),
        }
    }
    Ok(declaration)
}

const USAGE: &str = "Run `fchem durability screen REQUIREMENT [--plan PLAN] [--kelvin]`. `fchem durability screen --help` shows the layout of a requirement file, and annex/fchem-cli/examples/inputs/after-exposure.req is one.";
const CLEAR_EXAMPLE: &str = "annex/fchem-cli/examples/inputs/after-exposure.req";
const REFUSED_EXAMPLE: &str = "data/journeys/j-b-02-coating-refusal/tasks/TASK-J-B-02-01.req";
const HORIZON_PATTERNS: [&str; 6] = [
    "over-time",
    "never",
    "time-to-event",
    "(years N)",
    "(months N)",
    "(after-exposure ROUTE_ID)",
];
const LAYOUT: &str = concat!(
    "(task TASK_ID\n",
    "  (mode bounds-only)\n",
    "  (source \"<product question>\")\n",
    "  (horizon over-time | never | time-to-event | (years N) | (months N) | (after-exposure ROUTE_ID))\n",
    "  [(use-temperature-k KELVIN)]\n",
    "  [(tested-temperatures-k KELVIN ...)]\n",
    "  [(owner-input NAME unset OPEN-ID | set \"VALUE\")...]\n",
    "  (requirement (atom NAME (<op> (obs [PROT-ID] KEY [:after ROUTE_ID]) LIMIT)))+\n",
    "  [(counter-requirement NAME)...])",
);

/// A requirement file, for the help. `fchem-claim` reads it: the grammar stands in its `refusal::requirement`.
const EXAMPLE_LAYOUT: &str = "\
(task MY-TASK
  (mode bounds-only)
  (source \"The question in your own words\")
  (horizon (after-exposure E))                ; what it asks about time, see below
  (use-temperature-k 298.15)                  ; optional, in kelvin
  (tested-temperatures-k 298.15 333.15)       ; optional, in kelvin; where your tests were done
  (owner-input thresholds unset OPEN-OWN-11)  ; optional, a limit that nobody has set yet
  (requirement (atom no-tack (<= (obs probe_tack_work :after E) W_max))))

Without both temperatures, nothing compares the use with the tests, and the question can be clear.
E is a name of your choice. Nothing checks it.

The horizon is one of these:
";

/// What a requirement can ask about time. Only the first one is no statement about time in use.
const HORIZONS: [(&str, &str); 6] = [
    (
        "(after-exposure E)",
        "the state after the exposure that you call E; the only one that can be clear",
    ),
    ("(years 3)", "it holds for so many years of use"),
    ("(months 18)", "it holds for so many months of use"),
    ("over-time", "it holds for as long as the product is used"),
    ("never", "it never happens in use"),
    ("time-to-event", "how long it takes in use until it happens"),
];

/// The temperature of a test below this one could have been typed in °C.
const MAYBE_CELSIUS_K: i128 = 200;
/// Confirms that it was not.
const KELVIN: &str = "--kelvin";

fn help_json() -> String {
    let mut text = EXAMPLE_LAYOUT.to_owned();
    for (clause, meaning) in HORIZONS {
        text.push_str(&format!("  {clause:<20}{meaning}\n"));
    }
    format!(
        concat!(
            "{{\"usage\":{},\"options\":[",
            "\"REQUIREMENT|- reads a requirement file from a path or standard input (-).\",",
            "\"--plan PLAN supplies a measurement-plan TOML file. Only probe tack defaults to data/journeys/j-b-02-coating-refusal/protocols.toml.\",",
            "\"--kelvin confirms tests below 200 K were that cold.\"",
            "],\"input_format\":{},\"horizons\":{},\"layout\":{},\"examples\":{{\"clear\":{},\"service_life_refused\":{}}}}}"
        ),
        json::string("fchem durability screen REQUIREMENT|- [--plan PLAN] [--kelvin]"),
        json::string(&text),
        json::strings(&HORIZON_PATTERNS),
        json::string(LAYOUT),
        json::string(CLEAR_EXAMPLE),
        json::string(REFUSED_EXAMPLE),
    )
}

fn to_kelvin(celsius: Rational) -> Option<Rational> {
    celsius.checked_add(Rational::new(27315, 100).ok()?).ok()
}

/// Two decimals are enough for a converted temperature.
fn degrees(value: f64) -> String {
    let text = format!("{value:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// A test typed in °C looks colder than it was. That clears a question which the screen has to refuse. Real tests can be
/// that cold too, so if no other test clears the question, the user has to say which is meant.
fn in_kelvin(path: &str, requirement: &Requirement) -> Result<(), Refused> {
    let tested = requirement.tested_temperatures_k();
    let (Some(used), Some(coldest)) = (requirement.use_temperature_k(), tested.iter().min()) else {
        return Ok(());
    };
    let limit = Rational::integer(MAYBE_CELSIUS_K);
    if tested.iter().any(|value| *value >= limit && *value <= used) {
        return Ok(());
    }
    let typed = shown(*coldest);
    let celsius = coldest.numerator() as f64 / coldest.denominator() as f64 - 273.15;
    let conversions: Vec<String> = tested
        .iter()
        .copied()
        .filter(|&t| t < limit)
        .filter_map(|t| Some(format!("{} °C is {} K.", shown(t), shown(to_kelvin(t)?))))
        .collect();
    Err(Refused::usage(
        format!(
            "{path}: only tests below {MAYBE_CELSIUS_K} K clear this question, and `tested-temperatures-k` has {typed} K, which is {} °C",
            degrees(celsius)
        ),
        format!(
            "Give every temperature in kelvin: {} If the tests were that cold, add {KELVIN}.",
            conversions.join(" ")
        ),
    ))
}

fn still_open(items: &[Unresolved]) -> String {
    let open: Vec<String> = items
        .iter()
        .map(|u| readable(&format!("{} ({})", u.item, u.cites), &[]))
        .collect();
    json::strings(&open)
}

fn advice_for(
    code: DurCode,
    requirement: &Requirement,
    first: Option<String>,
) -> (String, Option<String>) {
    match (code, requirement.use_temperature_k()) {
        (DurCode::BelowTestedT, Some(value)) => {
            let used = shown(value);
            let there = format!("at {used} K or below");
            let slip = if value < Rational::integer(MAYBE_CELSIUS_K)
                && let Some(meant) = to_kelvin(value)
            {
                let meant = shown(meant);
                format!(" If the use is at {used} °C, write {meant}.")
            } else {
                String::new()
            };
            (
                format!(
                    "Measure {there}. A test at a higher temperature does not answer this question.{slip}"
                ),
                first.map(|label| format!("{label}, {there}")),
            )
        }
        _ => (
            "Ask about a state after a declared exposure instead, with `(horizon (after-exposure E))`, and measure it."
                .to_owned(),
            first,
        ),
    }
}

fn clear(question: &str, path: &str, requirement: &Requirement, confirmed: bool) -> Outcome {
    if !confirmed {
        in_kelvin(path, requirement)?;
    }
    let mut limitations = vec![
        "Clear means rule MR47 refuses nothing this requirement asks. It is not evidence that the requirement is met."
            .to_owned(),
    ];
    if requirement.use_temperature_k().is_none() || requirement.tested_temperatures_k().is_empty() {
        limitations.push(
            "The file does not give both use-temperature-k and tested-temperatures-k, so nothing compared the use with the tests."
                .to_owned(),
        );
    }
    Ok(format!(
        "{{\"schema\":\"fchem.durability-screen.v1\",{question},\"screen\":\"clear\",\"limitations\":{}}}",
        json::strings(&limitations)
    ))
}

fn observes_only(requirement: &Requirement, protocol: &str, keys: &[&str]) -> bool {
    requirement.observables().iter().all(|obs| {
        keys.contains(&obs.key.as_str())
            && obs
                .protocol
                .as_ref()
                .is_none_or(|id| id.as_str() == protocol)
    })
}

/// A checkpoint suggestion is not a costed plan or an experiment that decides field life.
fn without_plan(requirement: &Requirement, question: &str, path: &str, confirmed: bool) -> Outcome {
    let mr47::Screen::Refuse { code, what, .. } = mr47::screen(requirement) else {
        return clear(question, path, requirement, confirmed);
    };
    let (remedy, _) = advice_for(code, requirement, None);
    let (advice, protocols) = if observes_only(
        requirement,
        "PROT-DSC-03",
        &["pcm_latent_retention"],
    ) {
        (
            "Use PROT-DSC-03 to record isolated melting scans on the same whole coupon before and after \
             the declared cycles. Compare Q_N/Q_0 on the fixed original composite mass basis with \
             `fchem durability retention RECORD`. This measures retention at those checkpoints only.",
            vec!["PROT-DSC-03".to_owned()],
        )
    } else {
        (
            "Supply `--plan PLAN` covering every requested observable and protocol.",
            Vec::new(),
        )
    };
    Err(Refused {
        deciding: None,
        protocols,
        payload: Some(format!(
            "{{\"schema\":\"fchem.durability-screen.v1\",{question},\"screen\":\"refused\",\"plan_source\":\"none\",\"steps\":[],\"contingencies\":[],\"still_open\":{}}}",
            still_open(&residual(requirement))
        )),
        ..Refused::typed(code.as_str(), what, format!("{remedy} {advice}"))
    })
}

pub(crate) fn screen_arguments(args: &[String]) -> Result<(&str, Option<&str>, bool), Refused> {
    let option = |arg: &&String| arg.starts_with("--") && *arg != "--plan" && *arg != KELVIN;
    if let Some(unknown) = args.iter().find(option) {
        return Err(Refused::usage(format!("unknown argument {unknown}"), USAGE));
    }
    let invalid = || Refused::usage("expected one requirement file and its options", USAGE);
    let Some((path, flags)) = args.split_first() else {
        return Err(invalid());
    };
    if path.starts_with("--") {
        return Err(invalid());
    }
    let mut confirmed = false;
    let mut plan_path: Option<&str> = None;
    let mut options = flags.iter();
    while let Some(flag) = options.next() {
        match flag.as_str() {
            KELVIN if !confirmed => confirmed = true,
            "--plan" if plan_path.is_none() => {
                let plan = options
                    .next()
                    .filter(|p| !p.starts_with("--"))
                    .ok_or_else(invalid)?;
                plan_path = Some(plan);
            }
            _ => return Err(invalid()),
        }
    }
    Ok((path, plan_path, confirmed))
}

/// Screen one requirement file.
pub(crate) fn screen(args: &[String], sources: &Sources) -> Outcome {
    if matches!(args, [flag] if flag == "--help" || flag == "-h") {
        return Ok(help_json());
    }
    let (path, plan_path, confirmed) = screen_arguments(args)?;
    let read = |path: &str| {
        let text = sources.text(path).map(str::to_owned);
        text.map_err(|e| Refused::usage(format!("cannot read {path}: {e}"), USAGE))
    };
    let requirement = Requirement::parse(&read(path)?).map_err(|e| {
        let clauses: Vec<&str> = HORIZONS.iter().map(|(clause, _)| *clause).collect();
        Refused::usage(
            format!("{path}: {e}"),
            format!(
                "`fchem durability screen --help` shows the layout. The horizon is one of: {}. Forms: {}. Temperatures are in kelvin. Worked examples: {CLEAR_EXAMPLE} (clear) and {REFUSED_EXAMPLE} (service-life refusal).",
                clauses.join(", "), HORIZON_PATTERNS.join(", ")
            ),
        )
    })?;
    let question = format!(
        "\"task\":{},\"question\":{},\"horizon\":{}",
        json::string(requirement.task()),
        json::string(requirement.source()),
        json::string(&requirement.horizon().render())
    );
    let (plan_text, plan_source) = match plan_path {
        Some(path) => (read(path)?, path),
        None if observes_only(
            &requirement,
            "PROT-TACK-01",
            &["probe_tack_work", "probe_tack_max_stress"],
        ) =>
        {
            (COATING_PLAN.to_owned(), COATING_PLAN_PATH)
        }
        None => return without_plan(&requirement, &question, path, confirmed),
    };
    let declaration = plan(&plan_text).map_err(|e| {
        Refused::usage(
            format!("{plan_source}: {e}"),
            format!("Follow the layout of {COATING_PLAN_PATH}."),
        )
    })?;
    let decision = mr47::decide(&requirement, &declaration).map_err(|e| {
        Refused::usage(
            format!("{plan_source} gives no usable measurement plan: {e}"),
            "Declare at least one measurement step.",
        )
    })?;
    let Some(refusal) = decision else {
        return clear(&question, path, &requirement, confirmed);
    };
    let register = ProtocolRegister::parse(REGISTER)
        .map_err(|e| Refused::internal(format!("the compiled-in protocol register: {e}")))?;
    let fix = refusal.fix();
    if let Err(defects) = resolvable::check(fix, &register) {
        let defects: Vec<String> = defects.iter().map(ToString::to_string).collect();
        return Err(Refused::usage(
            format!(
                "{plan_source} cannot be carried out: {}",
                defects.join("; ")
            ),
            "Correct the plan's steps, costs and protocol ids.",
        ));
    }
    let steps: Vec<String> = fix.steps().iter().map(step_json).collect();
    let branches: Vec<String> = fix
        .contingencies()
        .iter()
        .map(|c| {
            format!(
                "{{\"after\":{},\"if_observed\":{},\"then\":{}}}",
                json::string(&c.after),
                json::string(&c.if_observed),
                json::string(&c.then)
            )
        })
        .collect();
    let labels: Vec<&str> = fix.steps().iter().map(PlannedAction::label).collect();
    let first = labels.first().map(|label| (*label).to_owned());
    let (advice, deciding) = advice_for(refusal.code(), &requirement, first);
    Err(Refused {
        deciding,
        protocols: fix
            .cited()
            .iter()
            .map(|id| id.as_str().to_owned())
            .collect(),
        payload: Some(format!(
            "{{\"schema\":\"fchem.durability-screen.v1\",{question},\"screen\":\"refused\",\"plan_source\":{},\"steps\":[{}],\"contingencies\":[{}],\"still_open\":{}}}",
            json::string(plan_source),
            steps.join(","),
            branches.join(","),
            still_open(fix.residual())
        )),
        ..Refused::typed(
            refusal.code().as_str(),
            refusal.what(),
            format!("{advice} In order: {}.", labels.join("; ")),
        )
    })
}

fn step_json(step: &PlannedAction) -> String {
    let protocols: Vec<&str> = step.protocols().iter().map(|p| p.id.as_str()).collect();
    let cost = step.cost();
    let range = cost.range.map_or_else(
        || "null".to_owned(),
        |(lo, hi)| {
            format!(
                "{{\"lo\":{},\"hi\":{},\"unit\":{}}}",
                json::string(&lo.to_string()),
                json::string(&hi.to_string()),
                json::string(&cost.unit)
            )
        },
    );
    format!(
        "{{\"measure\":{},\"protocols\":{},\"cost\":{range},\"cost_basis\":{}}}",
        json::string(step.label()),
        json::strings(&protocols),
        json::string(cost.basis.as_str())
    )
}
