use std::collections::{BTreeMap, BTreeSet};
use std::io::IsTerminal;

use super::LabError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Json,
    Table,
}

#[derive(Clone, Debug)]
pub struct Request {
    pub command: String,
    pub mechanism: String,
    pub mixture: BTreeMap<String, f64>,
    pub mode: String,
    pub temperature_k: f64,
    pub pressure_pa: f64,
    pub entropy_j_k: Option<f64>,
    pub end_time_s: f64,
    pub samples: usize,
    pub rop: bool,
    pub flux_element: Option<String>,
    pub flux_svg: Option<String>,
    pub sensitivity: bool,
    pub reaction_ids: Vec<String>,
    pub quantity: String,
    pub confidence_interval: bool,
    pub wall_s: u64,
    pub format: Format,
    pub argv: Vec<String>,
    pub spec: Option<String>,
}

pub enum Action {
    Help,
    Schema,
    Run(Request),
}

fn finite(text: &str, flag: &str) -> Result<f64, LabError> {
    let value: f64 = text
        .parse()
        .map_err(|_| LabError::usage(format!("{flag}: expected a number")))?;
    if !value.is_finite() {
        return Err(LabError::usage(format!("{flag}: expected a finite number")));
    }
    Ok(value)
}

fn positive(text: &str, flag: &str) -> Result<f64, LabError> {
    let value: f64 = text
        .parse()
        .map_err(|_| LabError::usage(format!("{flag}: expected a number")))?;
    if !value.is_finite() || value <= 0.0 {
        return Err(LabError::usage(format!(
            "{flag}: expected a finite, strictly positive number"
        )));
    }
    Ok(value)
}

pub fn mixture(text: &str) -> Result<BTreeMap<String, f64>, LabError> {
    let mut result = BTreeMap::new();
    if text.is_empty() || text.len() > 65_536 {
        return Err(LabError::usage("mixture must contain 1..=65536 bytes"));
    }
    for pair in text.split(',') {
        let (name, amount) = pair
            .split_once(':')
            .ok_or_else(|| LabError::usage("expected SPECIES:MOLES pairs"))?;
        let name = name.trim();
        if name.is_empty() || name.len() > 128 || name.chars().any(char::is_control) {
            return Err(LabError::usage("invalid species name"));
        }
        if result
            .insert(name.to_owned(), positive(amount.trim(), "--mix amount")?)
            .is_some()
        {
            return Err(LabError::usage(format!("duplicate mixture species {name}")));
        }
        if result.len() > 128 {
            return Err(LabError::usage("at most 128 input species are supported"));
        }
    }
    let total: f64 = result.values().sum();
    if !total.is_finite() || total <= 0.0 {
        return Err(LabError::usage("mixture total is not finite and positive"));
    }
    Ok(result)
}

pub fn parse(args: &[String]) -> Result<Action, LabError> {
    if args.is_empty()
        || args == ["--help"]
        || args == ["--help-json"]
        || args == ["--help", "--json"]
    {
        return Ok(Action::Help);
    }
    if args == ["--schema"] {
        return Ok(Action::Schema);
    }
    if args.len() > 64 || args.iter().map(String::len).sum::<usize>() > 131_072 {
        return Err(LabError::usage("command exceeds bounded argument schema"));
    }
    let command = args[0].as_str();
    if !matches!(
        command,
        "reactor" | "equilibrate" | "titrate" | "mix" | "flash" | "cure" | "bz"
    ) {
        return Err(LabError::usage(
            "supported commands are reactor, equilibrate, titrate, mix, flash, cure and bz",
        ));
    }
    let mut req = Request {
        command: command.into(),
        mechanism: if command == "reactor" {
            "ohmech"
        } else {
            "gri30"
        }
        .into(),
        mixture: BTreeMap::new(),
        mode: if command == "reactor" { "uv" } else { "hp" }.into(),
        temperature_k: if command == "reactor" { 1000.0 } else { 300.0 },
        pressure_pa: 101325.0,
        entropy_j_k: None,
        end_time_s: 0.001,
        samples: 100,
        rop: false,
        flux_element: None,
        flux_svg: None,
        sensitivity: false,
        reaction_ids: Vec::new(),
        quantity: "tau_ign".into(),
        confidence_interval: false,
        wall_s: 240,
        format: if std::io::stdout().is_terminal() {
            Format::Table
        } else {
            Format::Json
        },
        argv: args.to_vec(),
        spec: None,
    };
    let mut seen = BTreeSet::new();
    let mut bz_f = None;
    let mut i = 1;
    while i < args.len() {
        let flag = args[i].as_str();
        if matches!(command, "titrate" | "mix" | "flash" | "cure" | "bz")
            && !matches!(flag, "--spec" | "--format" | "--budget-wall-s")
            && !(command == "bz" && flag == "--f")
        {
            return Err(LabError::usage(format!(
                "{flag} is not supported by {command}; put model inputs in --spec"
            )));
        }
        if !seen.insert(flag) {
            return Err(LabError::usage(format!("duplicate flag {flag}")));
        }
        i += 1;
        match flag {
            "--rop" => {
                req.rop = true;
                continue;
            }
            "--sensitivity" => {
                req.sensitivity = true;
                continue;
            }
            "--as-confidence-interval" => {
                req.confidence_interval = true;
                continue;
            }
            _ => {}
        }
        let value = args
            .get(i)
            .ok_or_else(|| LabError::usage(format!("missing value for {flag}")))?;
        i += 1;
        match flag {
            "--spec" => req.spec = Some(value.clone()),
            "--f" if command == "bz" => bz_f = Some(positive(value, flag)?),
            "--mech" => req.mechanism = value.clone(),
            "--mix" => req.mixture = mixture(value)?,
            "--mode" => req.mode = value.clone(),
            "--t-k" => req.temperature_k = positive(value, flag)?,
            "--p-pa" => req.pressure_pa = positive(value, flag)?,
            "--s-j-k" => req.entropy_j_k = Some(finite(value, flag)?),
            "--t-end-s" => req.end_time_s = positive(value, flag)?,
            "--samples" => {
                req.samples = value
                    .parse()
                    .map_err(|_| LabError::usage("samples must be an integer"))?;
                if !(1..=1000).contains(&req.samples) {
                    return Err(LabError::usage("samples must be in 1..=1000"));
                }
            }
            "--flux-element" => {
                if !matches!(value.as_str(), "C" | "H" | "O" | "N" | "Ar") {
                    return Err(LabError::physics(
                        "tracked element must belong to the C/H/O/N/Ar thermodynamic bank",
                    ));
                }
                req.flux_element = Some(value.clone());
            }
            "--flux-svg" => req.flux_svg = Some(value.clone()),
            "--reactions" => {
                req.reaction_ids = value.split(',').map(str::to_owned).collect();
                req.reaction_ids.sort();
                if req
                    .reaction_ids
                    .iter()
                    .any(|id| id.is_empty() || id.len() > 128)
                    || req.reaction_ids.windows(2).any(|pair| pair[0] == pair[1])
                    || req.reaction_ids.len() > 50
                {
                    return Err(LabError::usage(
                        "reactions must name 1..=50 distinct channel IDs",
                    ));
                }
            }
            "--quantity" => req.quantity = value.clone(),
            "--budget-wall-s" => {
                req.wall_s = value
                    .parse()
                    .map_err(|_| LabError::usage("wall budget must be an integer"))?;
                if req.wall_s == 0 || req.wall_s > 3600 {
                    return Err(LabError::new(
                        "FCHEM-GYM-EXCEEDS-MACHINE-LAW",
                        "wall budget must be in 1..=3600 seconds",
                        "Choose one bounded run of at most 3600 seconds.",
                        3,
                    ));
                }
            }
            "--format" => {
                req.format = match value.as_str() {
                    "json" => Format::Json,
                    "table" => Format::Table,
                    _ => return Err(LabError::usage("format must be json or table")),
                }
            }
            _ => return Err(LabError::usage(format!("unknown flag {flag}"))),
        }
    }
    if command == "bz" {
        if let Some(f) = bz_f {
            if req.spec.is_some() {
                return Err(LabError::usage("bz accepts either --f or --spec, not both"));
            }
            req.spec = Some(super::bz_spec::default_spec(f));
        }
        if req.spec.is_none() {
            return Err(LabError::usage("bz requires --f F or --spec JSON/@PATH"));
        }
    }
    if matches!(command, "titrate" | "mix" | "flash" | "cure" | "bz") {
        if req.spec.is_none() {
            return Err(LabError::usage(format!(
                "{command} requires --spec JSON or --spec @PATH"
            )));
        }
        return Ok(Action::Run(req));
    }
    if req.spec.is_some() {
        return Err(LabError::usage("--spec is not supported by this command"));
    }
    if req.mixture.is_empty() {
        return Err(LabError::usage("--mix is required"));
    }
    if req.command == "reactor" {
        req.mode = match req.mode.as_str() {
            "uv" | "isochoric" => "uv",
            "hp" | "isobaric" => "hp",
            _ => return Err(LabError::usage("reactor mode must be uv or hp")),
        }
        .into();
    } else {
        if !matches!(req.mode.as_str(), "tp" | "hp" | "uv" | "sv") {
            return Err(LabError::usage("equilibrium mode must be tp, hp, uv or sv"));
        }
        if seen.iter().any(|flag| {
            matches!(
                *flag,
                "--rop"
                    | "--sensitivity"
                    | "--as-confidence-interval"
                    | "--flux-element"
                    | "--flux-svg"
                    | "--reactions"
                    | "--quantity"
                    | "--samples"
                    | "--t-end-s"
            )
        }) {
            return Err(LabError::usage("reactor-only flag passed to equilibrate"));
        }
    }
    if req.entropy_j_k.is_some() && (req.command != "equilibrate" || req.mode != "sv") {
        return Err(LabError::usage(
            "--s-j-k is only valid for equilibrate --mode sv",
        ));
    }
    if req.command == "equilibrate" && req.mode == "sv" && req.entropy_j_k.is_none() {
        return Err(LabError::usage(
            "equilibrate --mode sv requires a finite total entropy --s-j-k in J/K",
        ));
    }
    if req.flux_svg.is_some() && req.flux_element.is_none() {
        return Err(LabError::usage("--flux-svg requires --flux-element"));
    }
    if (!req.reaction_ids.is_empty() || seen.contains("--quantity") || req.confidence_interval)
        && !req.sensitivity
    {
        return Err(LabError::usage(
            "reaction selection, quantity and confidence-interval flags require --sensitivity",
        ));
    }
    if !matches!(
        req.quantity.as_str(),
        "tau_ign" | "temperature_end" | "temperature_peak" | "x_co_end" | "x_no_end"
    ) {
        return Err(LabError::usage(
            "quantity must be tau_ign, temperature_end, temperature_peak, x_co_end or x_no_end",
        ));
    }
    if req.sensitivity
        && !req.confidence_interval
        && req.mechanism != "ohmech"
        && req.reaction_ids.is_empty()
    {
        return Err(LabError::usage(
            "GRI/custom sensitivities require explicit --reactions (at most 50 channels)",
        ));
    }
    Ok(Action::Run(req))
}

/// The species map and selected reaction IDs are sorted; display format, output paths and
/// invocation spelling do not change scientific input identity. The byte digest of a
/// custom mechanism is supplied by the loader so replacing a file changes this identity.
impl Request {
    pub fn canonical(&self, mechanism_digest: &str, controls: &str) -> String {
        let mut fields = vec![
            "r003-lab-input-v1".into(),
            self.command.clone(),
            self.mode.clone(),
            mechanism_digest.into(),
            self.temperature_k.to_string(),
            self.pressure_pa.to_string(),
            self.entropy_j_k
                .map_or("unset".into(), |value| value.to_string()),
            self.end_time_s.to_string(),
            self.samples.to_string(),
            self.rop.to_string(),
            self.flux_element.clone().unwrap_or_default(),
            self.sensitivity.to_string(),
            self.quantity.clone(),
            self.confidence_interval.to_string(),
            self.wall_s.to_string(),
            controls.into(),
            "ignition-rise-k:200;grid:uniform".into(),
        ];
        for (name, amount) in &self.mixture {
            fields.push(name.clone());
            fields.push(amount.to_string());
        }
        fields.extend(self.reaction_ids.iter().cloned());
        fields
            .into_iter()
            .map(|field| format!("{}:{field}", field.len()))
            .collect()
    }
}
