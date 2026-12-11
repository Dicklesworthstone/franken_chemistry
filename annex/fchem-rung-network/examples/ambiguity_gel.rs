//! Synthetic §13.4 finite-support ambiguity control with one strict JSON result.

use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode};
use fchem_formulation::QuantityInput;
use fchem_polymer::{
    AmbiguityArchitecture, FiniteMwdSupport, MomentConstraint, MwdAmbiguitySet,
    MwdMoment, PopulationPoint,
};
use fchem_rung_network::{AmbiguityGelPoint, GelThresholdRange, gel_point_over_sets};

const SCHEMA: &str = "fchem.network.ambiguity.v1";
const HELP: &str = "ambiguity_gel [--exclude-tetrol] [--fw-upper RATIONAL] [--ratio RATIONAL] [--conversion RATIONAL]; synthetic finite joint support only; all results Estimated and unadmitted";

#[derive(Debug)]
enum Error {
    Input(Refusal),
    Polymer(fchem_polymer::Refusal),
}

impl From<Refusal> for Error {
    fn from(value: Refusal) -> Self {
        Self::Input(value)
    }
}

impl From<fchem_polymer::Refusal> for Error {
    fn from(value: fchem_polymer::Refusal) -> Self {
        Self::Polymer(value)
    }
}

fn invalid(reason: impl Into<String>) -> Error {
    Error::Input(Refusal::new(RefusalCode::NetworkDomain, reason, HELP))
}

fn string(value: &str) -> String {
    let mut out = String::from("\"");
    for character in value.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            control if control < ' ' => {
                out.push_str(&format!("\\u{:04x}", u32::from(control)));
            }
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

fn bounds(value: RationalInterval) -> String {
    format!(
        "[{},{}]",
        string(&value.lo().to_string()),
        string(&value.hi().to_string()),
    )
}

fn set_json(set: &MwdAmbiguitySet) -> String {
    let support = set.support();
    let (architecture, arms) = match support.architecture() {
        AmbiguityArchitecture::Linear => ("linear", None),
        AmbiguityArchitecture::Branched => ("branched", None),
        AmbiguityArchitecture::Star { arms } => ("star", Some(arms)),
        AmbiguityArchitecture::NetworkPrecursor => ("network-precursor", None),
    };
    let populations = support
        .points()
        .iter()
        .map(|point| {
            format!(
                "{{\"molar_mass_g_mol\":{},\"functionality\":{}}}",
                string(&point.molar_mass_g_mol().to_string()),
                point.functionality(),
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let constraints = set
        .constraints()
        .iter()
        .map(|constraint| {
            format!(
                "{{\"moment\":{},\"bounds\":{},\"source\":{}}}",
                string(constraint.moment().name()),
                bounds(constraint.bounds()),
                string(constraint.source()),
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let exclusions = set
        .exclusions()
        .iter()
        .map(|exclusion| {
            format!(
                "{{\"molar_mass_g_mol\":{},\"functionality\":{},\"source\":{}}}",
                string(&exclusion.population().molar_mass_g_mol().to_string()),
                exclusion.population().functionality(),
                string(exclusion.source()),
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let arms = arms.map_or_else(|| "null".to_owned(), |value| value.to_string());
    format!(
        concat!(
            "{{\"id\":{},\"basis\":\"number\",\"mass_unit\":\"g/mol\",",
            "\"architecture\":{},\"star_arms\":{},\"source\":{},",
            "\"finite_support_premise\":{},\"populations\":[{}],",
            "\"constraints\":[{}],\"exclusions\":[{}],",
            "\"vertex_count\":{},\"active_sets_checked\":{}}}",
        ),
        string(&set.id().to_string()),
        string(architecture),
        arms,
        string(support.source()),
        string(support.premise()),
        populations,
        constraints,
        exclusions,
        set.vertex_count(),
        set.active_sets_checked(),
    )
}

fn report(
    a: &MwdAmbiguitySet,
    b: &MwdAmbiguitySet,
    ratio: QuantityInput,
    premise: &str,
    conversion: Option<Rational>,
    synthetic: bool,
) -> Result<String, Error> {
    let result = gel_point_over_sets(a, b, ratio, premise)?;
    let query = match conversion {
        None => "null".to_owned(),
        Some(value) => format!(
            "{{\"conversion_a\":{},\"positive_gel\":{}}}",
            string(&value.to_string()),
            string(&format!("{:?}", result.positive_gel_at(value)?)),
        ),
    };
    let threshold = match result.threshold {
        GelThresholdRange::NoBranching => "{\"kind\":\"no-branching\"}".to_owned(),
        GelThresholdRange::Finite { squared, root } => format!(
            "{{\"kind\":\"finite\",\"squared\":{},\"root\":[{},{}]}}",
            bounds(squared),
            root.lo(),
            root.hi(),
        ),
        GelThresholdRange::UnboundedAbove {
            squared_lower,
            root_lower,
        } => format!(
            concat!(
                "{{\"kind\":\"unbounded-above\",\"squared_lower\":{},",
                "\"root_lower_enclosure\":[{},{}]}}",
            ),
            string(&squared_lower.to_string()),
            root_lower.lo(),
            root_lower.hi(),
        ),
    };
    Ok(format!(
        concat!(
            "{{\"schema\":{},\"synthetic\":{},\"colour\":{},\"admitted\":{},",
            "\"grants\":[],\"method\":{},\"family_a\":{},\"family_b\":{},",
            "\"cartesian_premise\":{},\"group_ratio\":{},\"group_ratio_source\":{},",
            "\"group_ratio_kind\":{},\"f_w_a\":{},\"f_w_b\":{},",
            "\"branching_factor\":{},\"threshold\":{},\"maximum_conversion_a\":{},",
            "\"threshold_reachable\":{},\"positive_gel_at_maximum\":{},\"query\":{}}}",
        ),
        string(SCHEMA),
        synthetic,
        string(AmbiguityGelPoint::COLOUR),
        AmbiguityGelPoint::ADMITTED,
        string(AmbiguityGelPoint::METHOD),
        set_json(a),
        set_json(b),
        string(&result.cartesian_premise),
        bounds(result.group_ratio.bounds()),
        string(result.group_ratio.source()),
        string(&format!("{:?}", result.group_ratio.kind())),
        bounds(result.side_a.bounds),
        bounds(result.side_b.bounds),
        bounds(result.branching_factor),
        threshold,
        string(&result.maximum_conversion_a.to_string()),
        string(&format!("{:?}", result.threshold_reachable)),
        string(&format!("{:?}", result.positive_gel_at_maximum)),
        query,
    ))
}

fn run(args: &[String]) -> Result<String, Error> {
    if args == ["--help"] {
        return Ok(format!("{{\"schema\":{},\"help\":{}}}", string(SCHEMA), string(HELP)));
    }
    if args.len() > 16 || args.iter().any(|arg| arg.len() > 1024) {
        return Err(invalid("arguments exceed the bounded example input size"));
    }
    let mut exclude_tetrol = false;
    let mut fw_upper = None;
    let mut ratio = None;
    let mut conversion = None;
    let mut index = 0;
    while index < args.len() {
        let option = args[index].as_str();
        if option == "--exclude-tetrol" {
            if exclude_tetrol {
                return Err(invalid("--exclude-tetrol is repeated"));
            }
            exclude_tetrol = true;
            index += 1;
            continue;
        }
        let destination = match option {
            "--fw-upper" => &mut fw_upper,
            "--ratio" => &mut ratio,
            "--conversion" => &mut conversion,
            _ => return Err(invalid(format!("unknown example option {option:?}"))),
        };
        if destination.is_some() {
            return Err(invalid(format!("{option} is repeated")));
        }
        let value = args.get(index + 1).ok_or_else(|| invalid(format!("{option} needs a rational")))?;
        *destination = Some(value.parse::<Rational>()?);
        index += 2;
    }
    let support = FiniteMwdSupport::new(
        [2, 3, 4]
            .into_iter()
            .map(|f| PopulationPoint::new(Rational::integer(2000), f))
            .collect::<Result<Vec<_>, _>>()?,
        AmbiguityArchitecture::NetworkPrecursor,
        "Synthetic §13.4 triol/diol-tetrol control; not a measured material.",
        "Only (2000 g/mol, f=2), (2000 g/mol, f=3), and (2000 g/mol, f=4) are possible.",
    )?;
    let mut constraints = Vec::new();
    for (kind, value) in [
        (MwdMoment::Mn, 2000),
        (MwdMoment::Mw, 2000),
        (MwdMoment::NumberFunctionality, 3),
    ] {
        constraints.push(MomentConstraint::new(
            kind,
            RationalInterval::point(Rational::integer(value)),
            format!("Synthetic exact {} control.", kind.name()),
        )?);
    }
    let mut a = MwdAmbiguitySet::new(support, constraints)?;
    if let Some(upper) = fw_upper {
        a = a.with_constraint(MomentConstraint::new(
            MwdMoment::GroupFunctionality,
            RationalInterval::new(Rational::integer(3), upper)?,
            "Synthetic additional group-functionality upper bound from --fw-upper.",
        )?)?;
    }
    if exclude_tetrol {
        a = a.without_population(
            PopulationPoint::new(Rational::integer(2000), 4)?,
            "Synthetic tetrol exclusion from --exclude-tetrol.",
        )?;
    }
    let b = MwdAmbiguitySet::new(
        FiniteMwdSupport::new(
            vec![PopulationPoint::new(Rational::integer(2000), 2)?],
            AmbiguityArchitecture::NetworkPrecursor,
            "Synthetic bifunctional B-family control; not a measured material.",
            "Only (2000 g/mol, f=2) is possible in family B.",
        )?,
        Vec::new(),
    )?;
    report(
        &a,
        &b,
        QuantityInput::illustrative(
            RationalInterval::point(ratio.unwrap_or(Rational::ONE)),
            "Synthetic fixed A/B group ratio; --ratio declares the control value.",
        )?,
        "Synthetic independently variable family populations at the declared common group ratio; explicit Cartesian product.",
        conversion,
        true,
    )
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(result) => println!("{result}"),
        Err(error) => {
            let (code, reason, actions) = match error {
                Error::Input(refusal) => (refusal.code.as_str(), refusal.reason, refusal.next_actions),
                Error::Polymer(refusal) => (refusal.code.as_str(), refusal.reason, refusal.next_actions),
            };
            let actions = actions.iter().map(|action| string(action)).collect::<Vec<_>>().join(",");
            println!(
                "{{\"schema\":{},\"refusal\":{{\"code\":{},\"reason\":{},\"next_actions\":[{}]}}}}",
                string(SCHEMA),
                string(code),
                string(&reason),
                actions,
            );
            std::process::exit(2);
        }
    }
}
