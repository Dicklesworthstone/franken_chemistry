//! BD-038.09: e2e `J0-network/identity` (J-B-01): the polyol-class ingredients' `PolymerSpec` records, built
//! directly from repeat-unit graphs (§13.4), their MWDs validated and each `PolymerSpecId` logged.
//!
//! The ingredient list comes from BD-018's journey fixture `data/journeys/j-b-01-network/ingredients.toml`: its
//! `journey_id` and every `[[ingredient]]` with role `polyol` or `crosslinker`. Those cards carry no structures
//! (BD-065 owns their stage content), so each id's stand-in spec comes from `tests/data/j_b_01_polyol_specs.tsv`; a
//! polyol-class ingredient without a row fails, as does a row for an id the journey does not list (except the planted
//! row, which must refuse `FCHEM-IO-MWD-INVALID`). Each built spec must equal the spec parsed from its BigSMILES
//! cross-check string. One §56.0 line per row: journey `J-B-01`, stage `identity`, outcome `Evaluated` or `Refused`,
//! colour null; every LOG_SCHEMA rule is asserted except `git_rev`, which needs the runner's `FCHEM_GIT_REV`.
//!
//! Green does NOT prove anything about the real ingredients (the specs are stand-ins and the MWDs illustrative), nor
//! that `cargo xtask check-log` accepts the file (the runner applies it to the captured lines).

mod support;

use fchem_polymer::{
    Architecture, CalibrationBasis, Code, EndGroup, EndGroups, FunctionalityDistribution, GpcTrace,
    MolarMass, Moments, Mwd, MwdBasis, MwdForm, ParametricFamily, PolymerSpec, RepeatUnit,
    SiteType, StarArms, parse_bigsmiles,
};
use std::time::Instant;
use support::{Log, input_of, json_str, q, typed};

const INGREDIENTS: &str = include_str!("../../../data/journeys/j-b-01-network/ingredients.toml");
const SPECS: &str = include_str!("data/j_b_01_polyol_specs.tsv");

/// `journey_id` and the (id, role) of every `[[ingredient]]`. A line reader for the keys used, not a TOML parser: it
/// fails on any value it cannot read.
fn journey_ingredients(text: &str) -> (String, Vec<(String, String)>) {
    let value = |line: &str| -> String {
        let (_, raw) = line.split_once('=').expect("key = value");
        let raw = raw.trim();
        assert!(
            raw.len() >= 2
                && raw.starts_with('"')
                && raw.ends_with('"')
                && !raw[1..raw.len() - 1].contains('"'),
            "unreadable value in ingredients.toml: {line:?}"
        );
        raw[1..raw.len() - 1].to_owned()
    };
    let mut journey = None;
    let mut ingredients: Vec<(String, String)> = Vec::new();
    let mut in_ingredient = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_ingredient = line == "[[ingredient]]";
            if in_ingredient {
                ingredients.push((String::new(), String::new()));
            }
            continue;
        }
        let key = line.split('=').next().unwrap_or("").trim();
        match (in_ingredient, key) {
            (false, "journey_id") => journey = Some(value(line)),
            (true, "id") => ingredients.last_mut().unwrap().0 = value(line),
            (true, "role") => ingredients.last_mut().unwrap().1 = value(line),
            _ => {}
        }
    }
    assert!(
        ingredients
            .iter()
            .all(|(id, role)| !id.is_empty() && !role.is_empty()),
        "an ingredient lacks id or role"
    );
    (
        journey.expect("ingredients.toml has no journey_id"),
        ingredients,
    )
}

fn site_types(text: &str) -> Vec<SiteType> {
    text.chars()
        .map(|c| match c {
            '$' => SiteType::Dollar,
            '<' => SiteType::Lt,
            '>' => SiteType::Gt,
            other => panic!("unknown site type {other:?}"),
        })
        .collect()
}

fn typed_graphs(text: &str) -> Vec<(fchem_molgraph::Molecule, Vec<(usize, SiteType)>)> {
    text.split(';')
        .map(|part| {
            let (psmiles, types) = part.split_once('|').expect("psmiles|types");
            typed(psmiles, &site_types(types))
        })
        .collect()
}

fn architecture(text: &str) -> Architecture {
    match text.split_once(':') {
        None if text == "linear" => Architecture::Linear,
        None if text == "branched" => Architecture::Branched,
        Some(("star", arms)) => Architecture::Star(StarArms::new(arms.parse().unwrap()).unwrap()),
        Some(("network", entries)) => Architecture::NetworkPrecursor(
            FunctionalityDistribution::new(entries.split(',').map(|e| {
                let (f, x) = e.split_once('=').unwrap();
                (f.parse().unwrap(), q(x))
            }))
            .unwrap(),
        ),
        _ => panic!("unknown architecture {text:?}"),
    }
}

fn mwd(text: &str) -> Result<Mwd, fchem_polymer::Refusal> {
    let parts: Vec<&str> = text.split(':').collect();
    let basis = match parts[0] {
        "number" => MwdBasis::Number,
        "weight" => MwdBasis::Weight,
        other => panic!("unknown basis {other:?}"),
    };
    let form = if parts[1] == "trace" {
        let points = parts[2].split(',').map(|p| {
            let (m, a) = p.split_once('=').unwrap();
            (q(m), q(a))
        });
        let (kind, label) = parts[3].split_once('=').unwrap();
        let calibration = match kind {
            "conventional" => CalibrationBasis::Conventional(label.to_owned()),
            "universal" => CalibrationBasis::Universal(label.to_owned()),
            "absolute" => CalibrationBasis::Absolute(label.to_owned()),
            other => panic!("unknown calibration {other:?}"),
        };
        MwdForm::Tabulated {
            trace: GpcTrace::new(points)?,
            calibration,
        }
    } else {
        let family = match parts[1] {
            "flory-schulz" => ParametricFamily::FlorySchulz,
            "schulz-zimm" => ParametricFamily::SchulzZimm,
            other => panic!("unknown family {other:?}"),
        };
        let moment = |key: &str| {
            parts
                .iter()
                .find_map(|p| p.strip_prefix(key))
                .map(|v| MolarMass::exact(q(v)))
                .expect("moment")
        };
        MwdForm::Parametric {
            family,
            moments: Moments::MnMw {
                mn: moment("mn="),
                mw: moment("mw="),
            },
        }
    };
    Mwd::new(basis, form)
}

/// Build the spec from the row's repeat-unit graphs (never from the string).
fn build(cells: &[&str]) -> Result<PolymerSpec, String> {
    let units = typed_graphs(cells[1])
        .into_iter()
        .map(|(m, s)| RepeatUnit::new(m, s).map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    let ends = if cells[2] == "-" {
        EndGroups::Unstated
    } else {
        EndGroups::Stated(
            typed_graphs(cells[2])
                .into_iter()
                .map(|(m, s)| EndGroup::new(m, s).map_err(|e| e.to_string()))
                .collect::<Result<Vec<_>, _>>()?,
        )
    };
    let mwd = mwd(cells[4]).map_err(|r| format!("{}: {}", r.code.as_str(), r.reason))?;
    PolymerSpec::new(units, architecture(cells[3]), ends, mwd).map_err(|e| e.to_string())
}

#[test]
fn j0_network_identity_builds_validates_and_logs_each_polyol_spec() {
    let (journey, ingredients) = journey_ingredients(INGREDIENTS);
    assert_eq!(journey, "J-B-01");
    let polyols: Vec<&str> = ingredients
        .iter()
        .filter(|(_, role)| role == "polyol" || role == "crosslinker")
        .map(|(id, _)| id.as_str())
        .collect();
    assert!(
        polyols.len() >= 2,
        "J-B-01 lists a diol and a triol: {polyols:?}"
    );
    let rows: Vec<Vec<&str>> = SPECS
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(|l| l.split('\t').collect())
        .collect();
    assert!(
        rows.iter().all(|r| r.len() == 6),
        "every fixture row has six cells"
    );
    for id in &polyols {
        assert!(
            rows.iter().any(|r| r[0] == *id),
            "journey polyol {id} has no fixture row"
        );
    }
    let ingredients_digest = input_of(INGREDIENTS);
    let mut log = Log::new("bd038_09_e2e_j0_network_identity.jsonl", "BD-038.09").journey("J-B-01");
    let (mut evaluated, mut planted_refused) = (0, 0);
    for row in &rows {
        let id = row[0];
        let planted = id.starts_with("planted-");
        assert!(
            planted || polyols.contains(&id),
            "fixture row {id} is not a J-B-01 polyol-class ingredient"
        );
        let started = Instant::now();
        let built = build(row);
        let inputs = vec![
            ("ingredients".to_owned(), ingredients_digest.clone()),
            ("spec_row".to_owned(), input_of(&row.join("\t"))),
        ];
        match (&built, planted) {
            (Ok(spec), false) => {
                // The string names the same graph content; the MWD and architecture come from fields.
                let parsed = parse_bigsmiles(row[5])
                    .unwrap_or_else(|r| panic!("{id}: cross-check string refused: {r}"))
                    .into_spec(spec.architecture().clone(), spec.mwd().clone())
                    .unwrap();
                assert_eq!(
                    parsed.id(),
                    spec.id(),
                    "{id}: graph-built and BigSMILES-parsed specs differ"
                );
                let mwd = spec.mwd();
                log.record(
                    "identity",
                    inputs,
                    vec![
                        ("ingredient".to_owned(), json_str(id)),
                        ("polymer_spec_id".to_owned(), json_str(&spec.id().display())),
                        ("mn_g_per_mol".to_owned(), json_str(&mwd.mn().to_string())),
                        ("mw_g_per_mol".to_owned(), json_str(&mwd.mw().to_string())),
                        (
                            "dispersity".to_owned(),
                            json_str(&mwd.dispersity().to_string()),
                        ),
                    ],
                    "Evaluated",
                    None,
                    started,
                );
                println!("{id}: {}", spec.id().display());
                evaluated += 1;
            }
            (Err(reason), true) => {
                assert!(
                    reason.starts_with(Code::MwdInvalid.as_str()),
                    "{id}: expected MWD-INVALID, got {reason}"
                );
                log.record(
                    "identity",
                    inputs,
                    vec![("ingredient".to_owned(), json_str(id))],
                    "Refused",
                    Some(Code::MwdInvalid.as_str()),
                    started,
                );
                planted_refused += 1;
            }
            (Ok(spec), true) => panic!("planted row {id} was accepted as {}", spec.id().display()),
            (Err(reason), false) => {
                panic!("stage identity, ingredient {id}: expected Evaluated, observed {reason}")
            }
        }
    }
    assert_eq!((evaluated, planted_refused), (polyols.len(), 1));
    let digest = log.emit();
    println!(
        "J0-network/identity: {evaluated} polyol specs, 1 planted refusal, log blake3 {digest}"
    );
}

#[test]
fn the_triol_trace_moments_are_exact() {
    // w = 1/4, 1/2, 1/4 at 2000, 3000, 4000 g/mol: Mn = 1/Σ(w/M) = 48000/17, Mw = Σ w·M = 3000.
    let row: Vec<&str> = SPECS
        .lines()
        .find(|l| l.starts_with("illustrative-triol\t"))
        .unwrap()
        .split('\t')
        .collect();
    let spec = build(&row).unwrap();
    assert_eq!(
        spec.mwd().mn(),
        fchem_elements::RationalInterval::point(q("48000/17"))
    );
    assert_eq!(
        spec.mwd().mw(),
        fchem_elements::RationalInterval::point(q("3000"))
    );
    assert!(
        matches!(spec.architecture(), Architecture::NetworkPrecursor(d) if d.fractions().len() == 1)
    );
}
