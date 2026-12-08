//! Evaluate an authored coating endpoint failure law at a finite exposure horizon.

use fchem_durability::crossing::{
    FailureEvent, FailureLaw, FailureSchedule, InspectionPath, InspectionRule,
    MAX_CHECKPOINTS, MAX_PATHS, path_refusal,
};
use fchem_durability::{Rational, Result};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read};
use std::process::ExitCode;

#[path = "support/json.rs"]
mod json;
use json::quoted;

const MAX_BYTES: usize = 1024 * 1024;

fn rationals(text: &str) -> Result<Vec<Rational>> {
    let mut values = Vec::new();
    for raw in text.split(',') {
        if values.len() == MAX_CHECKPOINTS {
            return Err(path_refusal("too many checkpoint values"));
        }
        values.push(raw.trim().parse()?);
    }
    Ok(values)
}

fn take<'a>(fields: &mut BTreeMap<&str, &'a str>, key: &str) -> Result<&'a str> {
    fields.remove(key).ok_or_else(|| path_refusal(format!("missing {key}")))
}

fn report(document: &str) -> Result<String> {
    if document.len() > MAX_BYTES {
        return Err(path_refusal("crossing document exceeds 1 MiB"));
    }
    let mut fields = BTreeMap::new();
    let mut paths = Vec::new();
    for (index, line) in document.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') { continue; }
        let (key, value) = line.split_once('=')
            .ok_or_else(|| path_refusal(format!("expected key=value on line {}", index + 1)))?;
        let (key, value) = (key.trim(), value.trim());
        if key == "path" {
            if paths.len() == MAX_PATHS { return Err(path_refusal("too many weighted paths")); }
            let (weight, bits) = value.split_once(',')
                .ok_or_else(|| path_refusal("a path needs weight,failed-bits"))?;
            let bits = bits.trim();
            if bits.len() > MAX_CHECKPOINTS || !bits.bytes().all(|b| b == b'0' || b == b'1') {
                return Err(path_refusal("path indicators must be at most 256 ASCII zeroes or ones"));
            }
            paths.push(InspectionPath {
                weight: weight.trim().parse()?,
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
            return Err(path_refusal("population, exposure, endpoint, failure definition and law source need nonblank bounded labels"));
        }
    }
    let event_name = take(&mut fields, "event")?;
    let event = match event_name {
        "first" => FailureEvent::First,
        "terminal" => FailureEvent::Terminal,
        "persistent" => FailureEvent::Persistent { dwell_s: take(&mut fields, "dwell_s")?.parse()? },
        _ => return Err(path_refusal("event must be first, terminal or persistent")),
    };
    let rule_name = take(&mut fields, "rule")?;
    let rule = match rule_name {
        "discrete" => InspectionRule::Discrete,
        "continuous" => InspectionRule::Continuous,
        _ => return Err(path_refusal("rule must be discrete or continuous")),
    };
    let absorbing = match take(&mut fields, "absorbing")? {
        "true" => true,
        "false" => false,
        _ => return Err(path_refusal("absorbing must be true or false")),
    };
    let times_s = rationals(take(&mut fields, "times_s")?)?;
    let horizon_s = take(&mut fields, "horizon_s")?.parse()?;
    let maximum_horizon_s = take(&mut fields, "maximum_horizon_s")?.parse()?;
    let law_name = take(&mut fields, "law")?;
    let law = match law_name {
        "marginals" if paths.is_empty() => FailureLaw::Marginals(rationals(take(&mut fields, "probabilities")?)?),
        "weighted-inspections" => FailureLaw::WeightedInspections(paths),
        _ => return Err(path_refusal("use marginals with probabilities, or weighted-inspections with path rows")),
    };
    if let Some(key) = fields.keys().next() { return Err(path_refusal(format!("unexpected field {key}"))); }
    let schedule = FailureSchedule { times_s, maximum_horizon_s, absorbing, law };
    let support = schedule.probability(event, rule, horizon_s)?;
    Ok(format!(
        concat!(
            "{{\"population\":{},\"exposure_protocol\":{},\"endpoint_contract\":{},",
            "\"failure_definition\":{},\"law_source\":{},\"event\":{},\"rule\":{},",
            "\"absorbing\":{},\"horizon_s\":\"{}\",\"law\":{},",
            "\"failure_probability\":{{\"lo\":\"{}\",\"hi\":\"{}\"}},",
            "\"authority\":\"unadmitted\",\"grants\":[],\"input_document\":{}}}"
        ),
        quoted(population), quoted(exposure), quoted(endpoint), quoted(failure),
        quoted(source), quoted(event_name), quoted(rule_name), absorbing, horizon_s,
        quoted(law_name), support.lo(), support.hi(), quoted(document),
    ))
}

fn run(path: &str) -> Result<String> {
    let input: Box<dyn Read> = if path == "-" {
        Box::new(io::stdin())
    } else {
        Box::new(File::open(path).map_err(|e| path_refusal(format!("cannot open crossing document: {e}")))?)
    };
    let mut document = String::new();
    input.take(MAX_BYTES as u64 + 1).read_to_string(&mut document)
        .map_err(|e| path_refusal(format!("cannot read crossing document: {e}")))?;
    report(&document)
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [path] = args.as_slice() else {
        eprintln!("usage: coating_crossing FILE|-");
        return ExitCode::from(2);
    };
    if path == "-h" || path == "--help" {
        println!("usage: coating_crossing FILE|-\nCalculate first, persistent or terminal endpoint-failure probability under an authored exposure schedule.");
        return ExitCode::SUCCESS;
    }
    match run(path) {
        Ok(output) => { println!("{output}"); ExitCode::SUCCESS }
        Err(error) => {
            println!("{{\"refusal\":{},\"reason\":{},\"repair\":{}}}",
                quoted(error.code.as_str()), quoted(&error.reason), quoted(&error.next_actions.join(" ")));
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const INPUT: &str = include_str!("inputs/tack-crossing.exposure");

    #[test]
    fn synthetic_exposure_retains_scoped_first_and_terminal_events() {
        let first = report(INPUT).unwrap();
        assert!(first.contains("\"failure_probability\":{\"lo\":\"19/100\",\"hi\":\"19/100\"}"));
        assert!(first.contains(&quoted(INPUT)));
        let terminal = report(&INPUT.replace("event=first", "event=terminal")).unwrap();
        assert!(terminal.contains("\"failure_probability\":{\"lo\":\"1/10\",\"hi\":\"1/10\"}"));
        assert!(report(&INPUT.replace("absorbing=false", "absorbing=true")).is_err());
    }

    #[test]
    fn marginal_only_file_retains_uncertainty_and_mixed_sources_refuse() {
        let marginals = INPUT.lines().filter(|line| !line.starts_with("path="))
            .collect::<Vec<_>>().join("\n").replace("law=weighted-inspections", "law=marginals\nprobabilities=0.1,0.1");
        let record = report(&marginals).unwrap();
        assert!(record.contains("\"failure_probability\":{\"lo\":\"1/10\",\"hi\":\"1/5\"}"));
        assert!(report(&format!("{marginals}\npath=1,00")).is_err());
        assert!(report(&format!("{marginals}\nunknown=1")).is_err());
        assert!(report(&marginals.replace("event=first", "event=persistent")).is_err());
    }
}
