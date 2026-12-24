//! Authored §13.4 finite-support families, with an optional synthetic control.

mod input;

use std::io::Read;
use std::process::ExitCode;

use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode};
use fchem_formulation::QuantityInput;
use fchem_polymer::{
    AmbiguityArchitecture, FiniteMwdSupport, MomentConstraint, MwdAmbiguitySet, MwdMoment,
    PopulationPoint,
};
use fchem_rung_network::{AmbiguityGelPoint, GelThresholdRange, gel_point_over_sets};

const SCHEMA: &str = "fchem.network.ambiguity.v1";
const HELP: &str = "ambiguity_gel --input PATH|-, without any other option; or ambiguity_gel [--exclude-tetrol] [--fw-upper RATIONAL] [--ratio RATIONAL] [--conversion RATIONAL] for the synthetic finite joint support control; all results Estimated and unadmitted";

/// The rows of the document and what they mean.
pub const INPUT_FORMAT: &str = input::HELP;

pub struct CliOutcome {
    pub output: String,
    pub exit_code: u8,
}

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

impl From<input::InputError> for Error {
    fn from(value: input::InputError) -> Self {
        match value {
            input::InputError::Input(error) => Self::Input(error),
            input::InputError::Polymer(error) => Self::Polymer(error),
        }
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
    built_in_synthetic_control: bool,
    authored: Option<&input::AuthoredInput>,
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
    let authored = authored.map_or_else(String::new, |input| {
        format!(
            ",\"run\":{},\"input\":{}",
            string(&input.run),
            input.metadata_json(),
        )
    });
    let (synthetic, input_mode) = if built_in_synthetic_control {
        ("true", "built-in-synthetic-control")
    } else {
        // Being user-authored establishes no empirical or synthetic status.
        ("null", "authored")
    };
    Ok(format!(
        concat!(
            "{{\"schema\":{},\"synthetic\":{},\"input_mode\":{},\"colour\":{},\"admitted\":{},",
            "\"grants\":[],\"method\":{},\"family_a\":{},\"family_b\":{},",
            "\"cartesian_premise\":{},\"group_ratio\":{},\"group_ratio_source\":{},",
            "\"group_ratio_kind\":{},\"f_w_a\":{},\"f_w_b\":{},",
            "\"branching_factor\":{},\"threshold\":{},\"maximum_conversion_a\":{},",
            "\"threshold_reachable\":{},\"positive_gel_at_maximum\":{},\"query\":{}{}}}",
        ),
        string(SCHEMA),
        synthetic,
        string(input_mode),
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
        authored,
    ))
}

fn run(args: &[String]) -> Result<String, Error> {
    if args == ["--help"] {
        return Ok(format!(
            "{{\"schema\":{},\"help\":{}}}",
            string(SCHEMA),
            string(HELP)
        ));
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
        let value = args
            .get(index + 1)
            .ok_or_else(|| invalid(format!("{option} needs a rational")))?;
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
        None,
    )
}

fn refused(error: Error, document: Option<&str>) -> CliOutcome {
    let (code, reason, actions) = match error {
        Error::Input(error) => (error.code.as_str(), error.reason, error.next_actions),
        Error::Polymer(error) => (error.code.as_str(), error.reason, error.next_actions),
    };
    let actions = actions
        .iter()
        .map(|action| string(action))
        .collect::<Vec<_>>()
        .join(",");
    // An arbitrarily large direct API string must not create an unbounded
    // refusal payload. Bounded successfully read documents remain unchanged.
    let document = document.filter(|text| text.len() <= input::MAX_INPUT_BYTES);
    let document_id = document
        .and_then(input::document_id)
        .map_or_else(|| "null".to_owned(), |id| string(&id));
    let document = document.map_or_else(|| "null".to_owned(), string);
    CliOutcome {
        output: format!(
            "{{\"schema\":{},\"colour\":\"Estimated\",\"admitted\":false,\"grants\":[],\"input_document_id\":{},\"input_document\":{},\"refusal\":{{\"code\":{},\"reason\":{},\"next_actions\":[{}]}}}}",
            string(SCHEMA),
            document_id,
            document,
            string(code),
            string(&reason),
            actions,
        ),
        exit_code: 2,
    }
}

/// Exactly the authored file/stdin parser and solver, without a fixture default.
pub fn execute_document(document: &str) -> CliOutcome {
    let result = (|| -> Result<String, Error> {
        let prepared = input::parse(document)?;
        report(
            &prepared.a,
            &prepared.b,
            prepared.group_ratio.clone(),
            &prepared.cartesian_premise,
            prepared
                .conversion
                .as_ref()
                .map(|value| value.bounds().lo()),
            false,
            Some(&prepared),
        )
    })();
    match result {
        Ok(output) => CliOutcome {
            output,
            exit_code: 0,
        },
        Err(error) => refused(error, Some(document)),
    }
}

/// Bounded UTF-8 intake shared with the native stdin path.
pub fn execute_reader(reader: impl Read) -> CliOutcome {
    match input::read_document(reader) {
        Ok(document) => execute_document(&document),
        Err(error) => refused(error.into(), None),
    }
}

pub fn execute(args: &[String]) -> CliOutcome {
    if args.len() > 16 {
        return refused(
            invalid("arguments exceed the bounded example input size"),
            None,
        );
    }
    if args.len() == 1 && matches!(args[0].as_str(), "--help" | "-h") {
        return CliOutcome {
            output: format!(
                "{{\"schema\":{},\"help\":{},\"input_format\":{}}}",
                string(SCHEMA),
                string(HELP),
                string(input::HELP),
            ),
            exit_code: 0,
        };
    }
    if args.iter().any(|argument| argument == "--input") {
        if args.len() != 2 || args[0] != "--input" {
            return refused(
                invalid(
                    "expected --input PATH|- alone; authored input cannot be combined with synthetic controls",
                ),
                None,
            );
        }
        return match input::read(&args[1]) {
            Ok(document) => execute_document(&document),
            Err(error) => refused(error.into(), None),
        };
    }
    match run(args) {
        Ok(output) => CliOutcome {
            output,
            exit_code: 0,
        },
        Err(error) => refused(error, None),
    }
}

/// Run this command on the arguments of the process and print its record.
pub fn main() -> ExitCode {
    let args = std::env::args_os()
        .skip(1)
        .take(18)
        .map(|argument| {
            argument
                .into_string()
                .map_err(|_| invalid("arguments must be UTF-8"))
        })
        .collect::<Result<Vec<_>, _>>();
    let result = match args {
        Ok(args) => execute(&args),
        Err(error) => refused(error, None),
    };
    println!("{}", result.output);
    ExitCode::from(result.exit_code)
}
