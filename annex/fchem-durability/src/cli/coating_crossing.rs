//! Evaluate an authored coating endpoint failure law at a finite exposure horizon.

use crate::crossing::{
    FailureEvent, FailureLaw, FailureSchedule, InspectionPath, InspectionRule, MAX_CHECKPOINTS,
    MAX_PATHS, path_refusal,
};
use crate::{Rational, Result};
use fchem_elements::RationalInterval;
use std::collections::BTreeMap;
use std::process::ExitCode;

use super::{outcome, read_text, string, tack_panel};
use crate::tack_documents::MAX_DOCUMENT_BYTES;
use crate::tack_documents::panel::{number, take};

/// The question of a crossing document, with the failure law it is asked about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrossingQuestion<'a> {
    pub population: &'a str,
    pub exposure_protocol: &'a str,
    pub endpoint_contract: &'a str,
    pub failure_definition: &'a str,
    pub law_source: &'a str,
    pub event: FailureEvent,
    pub rule: InspectionRule,
    pub schedule: FailureSchedule,
    pub horizon_s: Rational,
    /// `answer=point`: refuse bounds that differ.
    pub one_value: bool,
}

fn rationals(text: &str, name: &str) -> Result<Vec<Rational>> {
    let mut values = Vec::new();
    for raw in text.split(',') {
        if values.len() == MAX_CHECKPOINTS {
            return Err(path_refusal(format!("too many values for {name}")));
        }
        values.push(number(raw.trim(), name)?);
    }
    Ok(values)
}

impl<'a> CrossingQuestion<'a> {
    /// Read a document of `name=value` lines. The numbers are checked against each other only by `answer`.
    pub fn read(document: &'a str) -> Result<Self> {
        read(document)
    }

    /// The probability of the event, or its bounds.
    pub fn answer(&self) -> Result<RationalInterval> {
        let (law, event, rule) = (&self.schedule, self.event, self.rule);
        if self.one_value {
            let value = law.point_probability(event, rule, self.horizon_s)?;
            return Ok(RationalInterval::point(value));
        }
        law.probability(event, rule, self.horizon_s)
    }
}

fn read(document: &str) -> Result<CrossingQuestion<'_>> {
    if document.len() > MAX_DOCUMENT_BYTES {
        return Err(path_refusal("crossing document exceeds 1 MiB"));
    }
    let mut fields = BTreeMap::new();
    let mut paths = Vec::new();
    for (index, line) in document.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| path_refusal(format!("expected key=value on line {}", index + 1)))?;
        let (key, value) = (key.trim(), value.trim());
        if key == "path" {
            if paths.len() == MAX_PATHS {
                return Err(path_refusal("too many weighted paths"));
            }
            let (weight, bits) = value
                .split_once(',')
                .ok_or_else(|| path_refusal("a path needs weight,failed-bits"))?;
            let bits = bits.trim();
            if bits.len() > MAX_CHECKPOINTS || !bits.bytes().all(|b| b == b'0' || b == b'1') {
                return Err(path_refusal(
                    "path indicators must be at most 256 ASCII zeroes or ones",
                ));
            }
            paths.push(InspectionPath {
                weight: number(weight.trim(), "path weight")?,
                failed: bits.bytes().map(|b| b == b'1').collect(),
            });
        } else if fields.insert(key, value).is_some() {
            return Err(path_refusal(format!("duplicate field {key}")));
        }
    }
    let population = take(&mut fields, "population")?;
    let exposure = take(&mut fields, "exposure_protocol")?;
    let endpoint = take(&mut fields, "endpoint_contract")?;
    let failure = take(&mut fields, "failure_definition")?;
    let source = take(&mut fields, "law_source")?;
    for value in [population, exposure, endpoint, failure, source] {
        if value.is_empty() || value.len() > 1024 || value.chars().any(char::is_control) {
            return Err(path_refusal(
                "population, exposure, endpoint, failure definition and law source need nonblank bounded labels",
            ));
        }
    }
    let event = match take(&mut fields, "event")? {
        "first" => FailureEvent::First,
        "terminal" => FailureEvent::Terminal,
        "persistent" => FailureEvent::Persistent {
            dwell_s: number(take(&mut fields, "dwell_s")?, "dwell_s")?,
        },
        _ => return Err(path_refusal("event must be first, terminal or persistent")),
    };
    let rule = match take(&mut fields, "rule")? {
        "discrete" => InspectionRule::Discrete,
        "continuous" => InspectionRule::Continuous,
        _ => return Err(path_refusal("rule must be discrete or continuous")),
    };
    let absorbing = match take(&mut fields, "absorbing")? {
        "true" => true,
        "false" => false,
        _ => return Err(path_refusal("absorbing must be true or false")),
    };
    let times_s = rationals(take(&mut fields, "times_s")?, "times_s")?;
    let horizon_s = number(take(&mut fields, "horizon_s")?, "horizon_s")?;
    let maximum_horizon_s = number(take(&mut fields, "maximum_horizon_s")?, "maximum_horizon_s")?;
    let law = match take(&mut fields, "law")? {
        "marginals" if paths.is_empty() => {
            let shares = take(&mut fields, "probabilities")?;
            FailureLaw::Marginals(rationals(shares, "probabilities")?)
        }
        "weighted-inspections" => FailureLaw::WeightedInspections(paths),
        _ => {
            return Err(path_refusal(
                "use marginals with probabilities, or weighted-inspections with path rows",
            ));
        }
    };
    let requested = fields.remove("answer").unwrap_or("support");
    if let Some(key) = fields.keys().next() {
        return Err(path_refusal(format!("unexpected field {key}")));
    }
    let schedule = FailureSchedule {
        times_s,
        maximum_horizon_s,
        absorbing,
        law,
    };
    let one_value = match requested {
        "support" => false,
        "point" => true,
        _ => return Err(path_refusal("answer must be support or point")),
    };
    Ok(CrossingQuestion {
        population,
        exposure_protocol: exposure,
        endpoint_contract: endpoint,
        failure_definition: failure,
        law_source: source,
        event,
        rule,
        schedule,
        horizon_s,
        one_value,
    })
}

fn report(document: &str) -> Result<String> {
    let question = CrossingQuestion::read(document)?;
    let support = question.answer()?;
    let dwell = match question.event {
        FailureEvent::Persistent { dwell_s } => string(&dwell_s.to_string()),
        _ => String::from("null"),
    };
    Ok(format!(
        concat!(
            "{{\"population\":{},\"exposure_protocol\":{},\"endpoint_contract\":{},",
            "\"failure_definition\":{},\"law_source\":{},\"event\":{},\"rule\":{},",
            "\"absorbing\":{},\"horizon_s\":\"{}\",\"law\":{},",
            "\"maximum_horizon_s\":\"{}\",\"dwell_s\":{},\"answer\":{},",
            "\"failure_probability\":{{\"lo\":\"{}\",\"hi\":\"{}\"}},",
            "\"authority\":\"unadmitted\",\"grants\":[],\"input_document\":{}}}"
        ),
        string(question.population),
        string(question.exposure_protocol),
        string(question.endpoint_contract),
        string(question.failure_definition),
        string(question.law_source),
        string(question.event.name()),
        string(match question.rule {
            InspectionRule::Discrete => "discrete",
            InspectionRule::Continuous => "continuous",
        }),
        question.schedule.absorbing,
        question.horizon_s,
        string(match question.schedule.law {
            FailureLaw::Marginals(_) => "marginals",
            FailureLaw::WeightedInspections(_) => "weighted-inspections",
        }),
        question.schedule.maximum_horizon_s,
        dwell,
        string(if question.one_value {
            "point"
        } else {
            "support"
        }),
        support.lo(),
        support.hi(),
        string(document),
    ))
}

/// Run this command on the arguments of the process and print its record.
#[must_use]
pub fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|s| s == "tack-panel") {
        return emit(tack_panel::run(&args[1..]));
    }
    let [path] = args.as_slice() else {
        eprintln!("usage: coating_crossing FILE|-  OR  coating_crossing tack-panel PANEL TRACE...");
        return ExitCode::from(2);
    };
    if path == "-h" || path == "--help" {
        println!(
            "usage: coating_crossing FILE|-\nCalculate first, persistent or terminal endpoint-failure probability under an authored exposure schedule.\n       coating_crossing tack-panel PANEL TRACE... evaluates calibrated instrumental tack on a finite specimen roster."
        );
        return ExitCode::SUCCESS;
    }
    emit(
        read_text(
            path,
            MAX_DOCUMENT_BYTES,
            ["crossing document"; 2],
            "crossing document exceeds 1 MiB",
            path_refusal,
        )
        .and_then(|text| report(&text)),
    )
}

fn emit(result: Result<String>) -> ExitCode {
    let done = outcome(result);
    println!("{}", done.output);
    ExitCode::from(done.exit_code)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RefusalCode;
    const INPUT: &str = include_str!("../../examples/inputs/tack-crossing.exposure");

    #[test]
    fn synthetic_exposure_retains_scoped_first_and_terminal_events() {
        let first = report(INPUT).unwrap();
        assert!(first.contains("\"failure_probability\":{\"lo\":\"19/100\",\"hi\":\"19/100\"}"));
        assert!(first.contains(&string(INPUT)));
        let terminal = report(&INPUT.replace("event=first", "event=terminal")).unwrap();
        assert!(terminal.contains("\"failure_probability\":{\"lo\":\"1/10\",\"hi\":\"1/10\"}"));
        assert!(report(&INPUT.replace("absorbing=false", "absorbing=true")).is_err());
    }

    #[test]
    fn marginal_only_file_retains_uncertainty_and_mixed_sources_refuse() {
        let marginals = INPUT
            .lines()
            .filter(|line| !line.starts_with("path="))
            .collect::<Vec<_>>()
            .join("\n")
            .replace(
                "law=weighted-inspections",
                "law=marginals\nprobabilities=0.1,0.1",
            );
        let record = report(&marginals).unwrap();
        assert!(record.contains("\"failure_probability\":{\"lo\":\"1/10\",\"hi\":\"1/5\"}"));
        let unresolved = report(&format!("{marginals}\nanswer=point")).unwrap_err();
        assert_eq!(unresolved.code, RefusalCode::DurabilityPathLawUndeclared);
        let exact =
            report(&format!("{marginals}\nanswer=point").replace("event=first", "event=terminal"))
                .unwrap();
        assert!(exact.contains("\"answer\":\"point\""));
        assert_eq!(
            report(&marginals.replace("horizon_s=20", "horizon_s=two"))
                .unwrap_err()
                .code,
            RefusalCode::DurabilityPathLawUndeclared
        );
        assert!(report(&format!("{marginals}\npath=1,00")).is_err());
        assert!(report(&format!("{marginals}\nunknown=1")).is_err());
        assert!(report(&marginals.replace("event=first", "event=persistent")).is_err());
    }

    #[test]
    fn size_boundary_and_altered_headers_are_enforced() {
        let mut full = INPUT.to_owned();
        if !full.ends_with('\n') {
            full.push('\n');
        }
        full.push('#');
        full.extend(std::iter::repeat_n('x', MAX_DOCUMENT_BYTES - full.len()));
        assert_eq!(full.len(), MAX_DOCUMENT_BYTES);
        assert!(report(&full).is_ok());

        let mut over = full;
        over.push('x');
        assert_eq!(over.len(), MAX_DOCUMENT_BYTES + 1);
        let err = report(&over).unwrap_err();
        assert_eq!(err.code, RefusalCode::DurabilityPathLawUndeclared);
        assert!(err.reason.contains("exceeds 1 MiB"), "{}", err.reason);

        for altered in [
            format!("{INPUT}\nevent=first"),
            format!("{INPUT}\ndwell_s=10"),
            format!("{INPUT}\nprobabilities=0.1,0.1"),
            INPUT.replace("law=weighted-inspections", "law=other"),
            INPUT.replace("rule=discrete", "rule=other"),
            INPUT.replace("absorbing=false", "absorbing=yes"),
            format!("\u{feff}{INPUT}"),
        ] {
            let err = report(&altered).unwrap_err();
            assert_eq!(err.code, RefusalCode::DurabilityPathLawUndeclared);
        }
    }
}
