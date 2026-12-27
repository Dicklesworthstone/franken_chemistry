//! Read molar functions or complete cell spectra for fixed-pressure melting.
//! Keep measured, computed, calibrated and invented inputs explicit.

use crate::envelope::{Outcome, Refused};
use crate::json::{self, Value};
use crate::sources::{Sources, unread};
use fchem_elements::{Rational as Q, RationalInterval as Bounds};
use fchem_formula::Formula;
use fchem_molgraph::{StereoState, read_smiles};
use fchem_rung_meso::fusion::{
    Fusion, Isobar, MAX_COUPLINGS, MAX_SOLIDS, MAX_TEMPERATURES, Phase, PhaseData, Reference,
};
use fchem_rung_network::digits;
use std::collections::BTreeMap;

mod cell;
pub(crate) mod liquidus;

pub(crate) const USAGE: &str =
    "fchem screen fusion FILE|- --origin computed|measured|calibrated|synthetic --source TEXT";
const LAYOUT: &str = "Use a molar melting request as in annex/fchem-cli/examples/inputs/two-solids.json. Give plain decimal values in K, Pa and J/mol with at most six decimal places.";
const DOMAIN: &str = "FCHEM-RUNG-OUT-OF-DOMAIN";
const LIMITS: [&str; 3] = [
    "The graph identifies one substance. All phase functions come from the declared source on a common pressure, energy and entropy reference.",
    "Complete condensed phases, nonnegative heat capacities and positive fusion heat are assumed. A candidate is not proof of phase identity.",
    "Heat refers to the last crystal melting. It excludes earlier solid transitions and says nothing about rate, supercooling or bulk convergence.",
];

pub(crate) struct Request<'a> {
    path: &'a str,
    origin: &'a str,
    source: &'a str,
}

pub(crate) fn request(args: &[String]) -> Result<Request<'_>, Refused> {
    request_for(args, USAGE)
}

fn request_for<'a>(
    args: impl IntoIterator<Item = &'a String>,
    syntax: &str,
) -> Result<Request<'a>, Refused> {
    let usage = || {
        Refused::usage(
            "give one phase file, its origin and its source",
            format!("Usage: {syntax}"),
        )
    };
    let args: Vec<_> = args.into_iter().take(6).collect();
    let &[path, a, b, c, d] = args.as_slice() else {
        return Err(usage());
    };
    let (origin, source) = match (a.as_str(), c.as_str()) {
        ("--origin", "--source") => (b.as_str(), d.as_str()),
        ("--source", "--origin") => (d.as_str(), b.as_str()),
        _ => return Err(usage()),
    };
    if path.starts_with("--")
        || !matches!(origin, "computed" | "measured" | "calibrated" | "synthetic")
        || source.starts_with("--")
        || !named(source, 512)
    {
        return Err(usage());
    }
    Ok(Request {
        path,
        origin,
        source,
    })
}

fn named(x: &str, limit: usize) -> bool {
    !x.is_empty() && x.len() <= limit && x.trim() == x && !x.chars().any(char::is_control)
}

fn invalid(reason: impl Into<String>) -> Refused {
    Refused::usage(reason, LAYOUT)
}

fn fields<'a, const N: usize>(v: &'a Value, names: [&str; N]) -> Result<[&'a Value; N], Refused> {
    let Value::Object(pairs) = v else {
        return Err(invalid(format!(
            "expected object with {}",
            names.join(", ")
        )));
    };
    if pairs.len() != N {
        return Err(invalid(format!(
            "expected exactly the fields {}",
            names.join(", ")
        )));
    }
    let mut values = [v; N];
    for (name, value) in names.iter().zip(&mut values) {
        *value = v
            .get(name)
            .ok_or_else(|| invalid(format!("missing {name}")))?;
    }
    Ok(values)
}

fn number(v: &Value) -> Result<Q, Refused> {
    let Value::Number(token) = v else {
        return Err(invalid("expected a number, without quotes"));
    };
    token
        .parse()
        .map_err(|_| invalid("expected a representable plain decimal number"))
}

fn range(v: &Value) -> Result<Bounds, Refused> {
    let Some([lo, hi]) = v.as_array() else {
        return Err(invalid("supply two numbers for each molar energy range"));
    };
    Bounds::new(number(lo)?, number(hi)?).map_err(|_| invalid("molar energy bounds are reversed"))
}

fn series<T>(
    v: &Value,
    max: usize,
    parse: fn(&Value) -> Result<T, Refused>,
) -> Result<Vec<T>, Refused> {
    let values = v
        .as_array()
        .filter(|a| (2..=max).contains(&a.len()))
        .ok_or_else(|| invalid(format!("expected 2 to {max} entries in a phase series")))?;
    values.iter().map(parse).collect()
}

fn phase(v: &Value) -> Result<Phase, Refused> {
    let (reference, h) = if v.get("linear_coupling").is_some() {
        let [path, h] = fields(v, ["linear_coupling", "h_J_mol"])?;
        let [g0, lambda, means] = fields(path, ["g0_J_mol", "lambda", "mean_delta_u_J_mol"])?;
        (
            Reference::Linear {
                g0_j_mol: range(g0)?,
                lambda: series(lambda, MAX_COUPLINGS, number)?,
                mean_delta_u_j_mol: series(means, MAX_COUPLINGS, range)?,
            },
            h,
        )
    } else {
        let [g, h] = fields(v, ["g_ref_J_mol", "h_J_mol"])?;
        (Reference::Gibbs(range(g)?), h)
    };
    Ok(Phase {
        reference,
        h_j_mol: series(h, MAX_TEMPERATURES, range)?,
    })
}

fn read(v: &Value) -> Result<(&str, PhaseData), Refused> {
    let [operation, inputs] = fields(v, ["operation", "inputs"])?;
    if operation.as_str() != Some("melting") {
        return Err(invalid("expected the melting operation"));
    }
    let [name, phases] = fields(inputs, ["smiles", "phase_data"])?;
    substance(name, phases)
}

fn crystals<T>(
    solids: &Value,
    parse: fn(&Value) -> Result<T, Refused>,
) -> Result<BTreeMap<String, T>, Refused> {
    let Value::Object(entries) = solids else {
        return Err(invalid("identify the crystalline phases by name"));
    };
    if !(1..=MAX_SOLIDS).contains(&entries.len()) {
        return Err(invalid(format!("supply 1 to {MAX_SOLIDS} crystal forms")));
    }
    let mut crystals = BTreeMap::new();
    for (name, data) in entries {
        crystals.insert(name.clone(), parse(data)?);
    }
    Ok(crystals)
}

fn substance<'a>(name: &'a Value, phases: &Value) -> Result<(&'a str, PhaseData), Refused> {
    let smiles = name
        .as_str()
        .filter(|s| named(s, 2048))
        .ok_or_else(|| invalid("supply one SMILES for the substance"))?;
    if phases.get("molecules_per_cell").is_some()
        || phases.get("liquid").and_then(Value::as_array).is_some()
    {
        let p = cell::read(phases).map_err(|mut e| {
            e.fix = cell::LAYOUT.to_owned();
            e
        })?;
        return Ok((smiles, PhaseData::Cell(p)));
    }
    let [pressure, grid, liquid, solids] =
        fields(phases, ["pressure_Pa", "grid_K", "liquid", "crystals"])?;
    Ok((
        smiles,
        PhaseData::Molar(Isobar {
            pressure_pa: number(pressure)?,
            grid_k: series(grid, MAX_TEMPERATURES, number)?,
            liquid: phase(liquid)?,
            crystals: crystals(solids, phase)?,
        }),
    ))
}

fn identity(smiles: &str) -> Result<(String, Formula), Refused> {
    let issue = |e: fchem_molgraph::Refusal| {
        Refused::typed(
            e.code.as_str(),
            format!("{smiles:?}: {}", e.reason),
            e.next_actions.join(" "),
        )
    };
    let mol = read_smiles(smiles).map_err(issue)?;
    let id = mol.id().map_err(issue)?;
    let formula = mol.formula()?;
    if mol.graph().component_count() != 1 || formula.charge() != 0 {
        return Err(Refused::typed(
            DOMAIN,
            "expected one neutral molecular component",
            "Supply a single pure species and its own phase data. A mixture, salt or neat ion needs a separate model.",
        ));
    }
    if mol
        .stereo_elements()
        .map_err(issue)?
        .iter()
        .any(|s| s.state == StereoState::UnspecifiedPossible)
    {
        return Err(Refused::typed(
            "FCHEM-IO-SMILES-STEREO-AMBIG",
            "stereochemistry left open in the phase identity",
            "Identify the stereoisomer covered by the phase functions or supply a model for the mixture.",
        ));
    }
    Ok((id.display(), formula))
}

fn shown(bounds: Bounds) -> String {
    format!(
        r#"{{"lo":"{}","hi":"{}"}}"#,
        digits(bounds.lo()),
        digits(bounds.hi())
    )
}

fn method(phase: &Phase) -> &'static str {
    match &phase.reference {
        Reference::Gibbs(_) => "supplied",
        Reference::Linear { .. } => "linear coupling",
    }
}

fn payload(req: Request<'_>, smiles: &str, id: &str, p: &Isobar, result: &Fusion) -> Outcome {
    let possible = result
        .possible_last
        .iter()
        .map(|entry| {
            format!(
                r#"{{"crystal":{},"tm_K":{},"fusion_J_mol":{}}}"#,
                json::string(&entry.crystal),
                shown(entry.tm_k),
                shown(entry.heat_j_mol)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let crystals = result
        .solid_g_j_mol
        .iter()
        .map(|(name, &g)| {
            format!(
                r#"{{"crystal":{},"method":"{}","g_ref_J_mol":{}}}"#,
                json::string(name),
                method(&p.crystals[name]),
                shown(g)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    Ok(format!(
        concat!(
            r#"{{"schema":"fchem.screen-fusion.v1","target":{{"smiles":{},"molecule_id":{}}},"origin":{},"source":{},"#,
            r#""pressure_Pa":"{}","grid_K":{},"tm_K":{},"fusion_J_mol":{},"#,
            r#""possible_last":[{}],"earlier":{},"dominated":{},"#,
            r#""liquid":{{"method":"{}","g_ref_J_mol":{}}},"crystals":[{}],"limits":{}}}"#
        ),
        json::string(smiles),
        json::string(id),
        json::string(req.origin),
        json::string(req.source),
        digits(p.pressure_pa),
        json::strings(&p.grid_k.iter().copied().map(digits).collect::<Vec<_>>()),
        shown(result.tm_k),
        shown(result.heat_j_mol),
        possible,
        json::strings(&result.earlier),
        json::strings(&result.dominated),
        method(&p.liquid),
        shown(result.liquid_g_j_mol),
        crystals,
        json::strings(&LIMITS)
    ))
}

fn document(req: &Request<'_>, sources: &Sources, layout: &str) -> Result<Value, Refused> {
    let text = sources
        .text(req.path)
        .map_err(|e| unread(req.path, &e, layout))?;
    // Bound the work of the ordered JSON reader before constructing any arrays.
    if text.len() > 4 * 1024 * 1024
        || text.bytes().filter(|&b| b == b':').take(16385).count() > 16384
    {
        return Err(Refused::resource(
            "FCHEM-WK-BUDGET",
            "phase input too large",
            "Use at most 4 MiB, 16384 colons and 32 competing solids per component.",
        ));
    }
    Value::parse(text).map_err(|e| Refused::usage(e, layout))
}

pub(crate) fn run(args: &[String], sources: &Sources) -> Outcome {
    let req = request(args)?;
    let v = document(&req, sources, LAYOUT)?;
    let (smiles, p) = read(&v)?;
    let (id, _) = identity(smiles)?;
    match p {
        PhaseData::Molar(isobar) => payload(req, smiles, &id, &isobar, &isobar.fusion()?),
        PhaseData::Cell(levels) => cell::answer(req, smiles, &id, &levels),
    }
}
