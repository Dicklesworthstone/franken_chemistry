//! `fchem catalog query`: the measurements in the sealed packs, as their articles state them (FW-76.09).
//!
//! `fchem-packs` reads each source table and compiles it. Nothing is printed unless that gives exactly the sealed pack
//! and the rights record allows publishing.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use fchem_elements::codec::ContentHash;
use fchem_packs::emit::material_tsv::{self, SOURCE_FILE};
use fchem_packs::rights::{Purpose, PurposeScope};
use fchem_packs::seal::{Partition, SealedPack};

use crate::envelope::{Outcome, Refused};
use crate::json;
use crate::pack::{LIST_PACKS, options, profile, refused, sealed, unknown_id};
use crate::sources::Sources;

pub(crate) const USAGE: &str = "fchem catalog query [--pack ID] [--property TEXT] [--root DIR]";

const LIMITATIONS: [&str; 3] = [
    "Values are in SI units, to 12 digits. Unit 1 is a pure number: a share of 0.748 is 74.8%, also under a name that ends in _pct.",
    "plus_minus is the half-width the pack records from the article, at the confidence beside it. Without one, the article states none for that value.",
    "Each value is for one sample in one article. fchem did not measure or correct any of them.",
];

const MODEL_LIMITATION: &str = "model names the reviewed FW-50 calculation behind a derived literature value, and model_values counts those rows. Unflagged rows (null, shown as not given in tables) carry no admission and may still include other derived observables.";

/// Sealed composite digests of the reviewed FW-50 packs carrying `IndirectUnderModel` claims
/// (`docs/delivery/FW-50/stage_ccby_packs.py`). `CompositeManifest::digest_with` binds the pack
/// id, compiled hash, source table, rights and `provenance_ext` bytes; any other pack stays
/// unannotated rather than classified by name.
const FW50_MA11101896: &str = "92fb2b1ed5dd0a16fe0340d8d0c074b3fa2fa62ade2e86b70cfef3a8de169352";
const FW50_POLYM13081255: &str = "5bd8b583287b338fc3c3d004873714bf0de7ca5a8fca6043f58be5171411234b";
const FW50_IJMS23147904: &str = "8a567cc89d289e52915334c00e4e424fbaef8685fe2d815599b776b36319f881";

/// How a sealed SI unit is usually written. Any other unit is shown as sealed.
const UNITS: [(&str, &str); 8] = [
    ("m^-3*kg", "kg/m^3"),
    ("m^-3*mol", "mol/m^3"),
    ("m^-1*kg*s^-2", "Pa"),
    ("m^2*s^-2", "J/kg"),
    ("m^2*s^-2*K^-1", "J/(kg K)"),
    ("m*kg*s^-3*K^-1", "W/(m K)"),
    ("m^2*s^-1", "m^2/s"),
    ("1", "1"),
];

struct Row {
    property: String,
    pack: String,
    value: f64,
    /// Half-width and confidence.
    spread: Option<(f64, f64)>,
    unit: String,
    sample: String,
    method: String,
    place: String,
    model: Option<&'static str>,
}

struct Source {
    pack: String,
    licence: String,
    citation: String,
}

fn broken(pack: &str, what: impl std::fmt::Display) -> Refused {
    Refused::typed(
        "FCHEM-DATA-PACK-RULE",
        format!("{pack}: {what}"),
        "Restore data/chemdb from the repository, then run `fchem pack verify`.",
    )
}

/// `value` with at most 12 significant digits. The packs hold conversions such as 86.4% = 0.8640000000000001.
fn digits(value: f64) -> String {
    let short: f64 = format!("{value:.11e}").parse().unwrap_or(value);
    format!("{short}")
}

fn model_basis(composite_digest: &str, property: &str, sample: &str) -> Option<&'static str> {
    match (composite_digest, property, sample) {
        (FW50_MA11101896, "pcm_mass_fraction_dsc_eq4", s) if s != "PCM" => {
            Some("Eq. 4 DSC enthalpy ratio")
        }
        (FW50_POLYM13081255, "crosslink_density_dma_affine", _) => {
            Some("affine elasticity at 1 Hz")
        }
        (FW50_IJMS23147904, "crosslink_density_dma_10Hz_affine", _) => {
            Some("affine elasticity at 10 Hz")
        }
        (FW50_IJMS23147904, "crosslink_density_flory_rehner_toluene", _) => {
            Some("Flory-Rehner in toluene at 295 K")
        }
        _ => None,
    }
}

/// The rows of one source table. A record that this command would have to leave out is an error.
fn rows(pack: &str, table: &str, composite_digest: &str) -> Result<Vec<Row>, Refused> {
    let number = |text: &str| {
        let value = text.parse::<f64>().ok().filter(|v| v.is_finite());
        value.ok_or_else(|| broken(pack, format!("{text:?} is not a number")))
    };
    let (mut observations, mut spreads) = (BTreeMap::new(), BTreeMap::new());
    let mut scalars = Vec::new();
    for line in table.lines().skip(1) {
        let fields: Vec<&str> = line.split('\t').collect();
        match fields[..] {
            ["observation", id, sample, method, place] => {
                observations.insert(id, (sample, method, place));
            }
            ["scalar", claim, seen, property, value, unit, "tabulated"] => {
                scalars.push((claim, seen, property, number(value)?, unit));
            }
            ["uncertainty", claim, "unstated", ..] => {
                spreads.insert(claim, None);
            }
            [
                "uncertainty",
                claim,
                "absolute",
                half,
                unit,
                confidence,
                "1",
            ] => {
                spreads.insert(claim, Some((number(half)?, number(confidence)?, unit)));
            }
            _ => {
                return Err(broken(
                    pack,
                    format!("this command cannot show the record {line:?}"),
                ));
            }
        }
    }
    let mut out = Vec::new();
    for (claim, seen, property, value, unit) in scalars {
        let (Some(&(sample, method, place)), Some(&spread)) =
            (observations.get(seen), spreads.get(claim))
        else {
            return Err(broken(
                pack,
                format!("{claim} has no single observation or no uncertainty record"),
            ));
        };
        if spread.is_some_and(|(_, _, of)| of != unit) {
            return Err(broken(
                pack,
                format!("{claim} and its uncertainty have different units"),
            ));
        }
        let usual = UNITS.iter().find(|(si, _)| *si == unit);
        out.push(Row {
            property: property.to_owned(),
            pack: pack.to_owned(),
            value,
            spread: spread.map(|(half, confidence, _)| (half, confidence)),
            unit: usual.map_or(unit, |(_, name)| name).to_owned(),
            sample: sample.to_owned(),
            method: method.to_owned(),
            place: place.to_owned(),
            model: model_basis(composite_digest, property, sample),
        });
    }
    Ok(out)
}

/// The measurements of one pack, after both checks.
fn read(root: &Path, pack: &SealedPack) -> Result<(Source, Vec<Row>), Refused> {
    let id = pack.entry.pack_id.as_str();
    let rights = profile(root, id, None, |e, _| refused(e))?;
    // The audit probes each grant in a context that satisfies its scope.
    // A catalogue query supplies no such context for its output.
    let unrestricted = PurposeScope::AnyUse.encode_token();
    if !rights
        .rows
        .iter()
        .any(|row| row.purpose == Purpose::Publish && row.allowed && row.scope == unrestricted)
    {
        return Err(Refused::typed(
            "FCHEM-DATA-RIGHTS-PURPOSE",
            format!(
                "{id}: the rights record {} does not allow Publish for an unrestricted query",
                rights.record_id.as_str()
            ),
            format!(
                "`fchem pack rights {id}` lists what is allowed. Name another pack with --pack."
            ),
        ));
    }
    let files = material_tsv::read_dir(&pack.dir).map_err(|e| refused(&e))?;
    let compiled = material_tsv::read(&files).map_err(|e| refused(&e))?;
    if material_tsv::compiled_digest(&compiled.pack) != pack.entry.content_hash {
        return Err(broken(
            id,
            format!("{SOURCE_FILE} does not compile to the sealed pack"),
        ));
    }
    let table = files.files.get(SOURCE_FILE).map(Vec::as_slice);
    let table = table.and_then(|bytes| std::str::from_utf8(bytes).ok());
    let table = table.ok_or_else(|| broken(id, format!("no text in {SOURCE_FILE}")))?;
    let source = Source {
        pack: id.to_owned(),
        licence: compiled.header.licence,
        citation: compiled.header.citation,
    };
    let composite = ContentHash(pack.entry.composite_digest).to_hex();
    Ok((source, rows(id, table, &composite)?))
}

/// One line per property and pack: how many values, the lowest and the highest.
fn summary(rows: &[Row], include_model: bool) -> Vec<String> {
    rows.chunk_by(|a, b| (&a.property, &a.pack) == (&b.property, &b.pack))
        .map(|group| {
            // `rows` is sorted by value within a group.
            let (first, last) = (&group[0], &group[group.len() - 1]);
            let (model_values, models) = if include_model {
                let count = group.iter().filter(|row| row.model.is_some()).count();
                let names: BTreeSet<&str> = group.iter().filter_map(|row| row.model).collect();
                let names: Vec<&str> = names.into_iter().collect();
                (
                    format!(",\"model_values\":{count}"),
                    format!(",\"models\":{}", json::strings(&names)),
                )
            } else {
                (String::new(), String::new())
            };
            format!(
                "{{\"property\":{},\"pack\":{},\"values\":{}{model_values},\"lowest\":{},\"highest\":{},\"unit\":{}{models}}}",
                json::string(&first.property),
                json::string(&first.pack),
                group.len(),
                digits(first.value),
                digits(last.value),
                json::string(&first.unit),
            )
        })
        .collect()
}

fn measurement(row: &Row, include_model: bool) -> String {
    let (half, confidence) = row.spread.map_or_else(
        || ("null".to_owned(), "null".to_owned()),
        |(half, confidence)| (digits(half), digits(confidence)),
    );
    let model = if include_model {
        format!(",\"model\":{}", json::optional(row.model))
    } else {
        String::new()
    };
    format!(
        "{{\"property\":{},\"sample\":{},\"value\":{},\"plus_minus\":{half},\"unit\":{},\"confidence\":{confidence},\"pack\":{},\"method\":{},\"place\":{}{model}}}",
        json::string(&row.property),
        json::string(&row.sample),
        digits(row.value),
        json::string(&row.unit),
        json::string(&row.pack),
        json::string(&row.method),
        json::string(&row.place),
    )
}

/// `catalog query`.
pub(crate) fn query(args: &[String], sources: &Sources) -> Outcome {
    let (root, [pack, property], rest) = options(args, sources, ["--pack", "--property"])?;
    if let Some(word) = rest.first() {
        return Err(Refused::usage(
            format!("unexpected argument {word:?}"),
            "Give a pack with --pack and a part of a property's name with --property.",
        ));
    }
    // `data/inferred` holds computed values. They are not measurements.
    let corpus = sealed(&root, Partition::Root)?;
    let shown: Vec<&SealedPack> = match pack {
        Some(id) => {
            let known = corpus.packs.keys().map(|pack| pack.as_str());
            vec![
                corpus
                    .resolve(id)
                    .map_err(|e| unknown_id(&e, id, known, LIST_PACKS))?,
            ]
        }
        None => corpus.packs.values().collect(),
    };
    let (mut sources, mut found) = (Vec::new(), Vec::new());
    for pack in shown {
        let entry = &pack.entry;
        if (entry.kind.as_str(), entry.origin.as_str()) != ("material-tsv-v1", "Measured") {
            return Err(Refused::usage(
                format!(
                    "{} is a {} pack of origin {}, not a table of measurements",
                    entry.pack_id.as_str(),
                    entry.kind,
                    entry.origin
                ),
                "Name another pack with --pack. `fchem pack verify` lists them.",
            ));
        }
        let (source, rows) = read(&root, pack)?;
        sources.push(source);
        found.extend(rows);
    }
    if let Some(text) = property {
        // The sealed names join their words with `_`: `thermal conductivity` and `thermal-conductivity` find
        // `thermal_conductivity` (fc-bd-001-0f1r7). Both sides are read alike, so any name finds itself.
        let words = |name: &str| name.to_ascii_lowercase().replace([' ', '-'], "_");
        let text = words(text);
        found.retain(|row| words(&row.property).contains(&text));
    }
    if found.is_empty() {
        return Err(Refused::usage(
            format!(
                "no property name in {} contains {:?}",
                pack.unwrap_or("any pack"),
                property.unwrap_or_default()
            ),
            "Run `fchem catalog query` without --property to list the names.",
        ));
    }
    found.sort_by(|a, b| {
        (&a.property, &a.pack)
            .cmp(&(&b.property, &b.pack))
            .then(a.value.total_cmp(&b.value))
            .then_with(|| a.sample.cmp(&b.sample))
    });
    let used: BTreeSet<&str> = found.iter().map(|row| row.pack.as_str()).collect();
    let sources: Vec<String> = sources
        .iter()
        .filter(|source| used.contains(source.pack.as_str()))
        .map(|source| {
            format!(
                "{{\"pack\":{},\"licence\":{},\"citation\":{}}}",
                json::string(&source.pack),
                json::string(&source.licence),
                json::string(&source.citation)
            )
        })
        .collect();
    let include_model = found.iter().any(|row| row.model.is_some());
    let measurements = property.map_or_else(
        || "null".to_owned(),
        |_| {
            let rows: Vec<String> = found
                .iter()
                .map(|row| measurement(row, include_model))
                .collect();
            format!("[{}]", rows.join(","))
        },
    );
    let mut limitations = Vec::from(LIMITATIONS);
    if include_model {
        limitations.push(MODEL_LIMITATION);
    }
    Ok(format!(
        "{{\"schema\":\"fchem.catalog-query.v1\",\"pack\":{},\"property\":{},\"values\":{},\"properties\":[{}],\"measurements\":{measurements},\"sources\":[{}],\"limitations\":{}}}",
        json::optional(pack),
        json::optional(property),
        found.len(),
        summary(&found, include_model).join(","),
        sources.join(","),
        json::strings(&limitations),
    ))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{
        FW50_IJMS23147904, FW50_MA11101896, FW50_POLYM13081255, UNITS, digits, model_basis, rows,
    };

    const TABLE: &str = "frankensim.matdb-source.v1\n\
        observation\tobs-1\tP1\tDSC\tTable 1\n\
        scalar\tclaim-1\tobs-1\tgel_pct\t0.8640000000000001\t1\ttabulated\n\
        uncertainty\tclaim-1\tabsolute\t0.02\t1\t0.68\t1\n";

    #[test]
    fn conversions_lose_their_last_binary_place_and_nothing_else() {
        for (value, printed) in [
            (0.864_000_000_000_000_1, "0.864"),
            (10.200_000_000_000_001, "10.2"),
            (114_000.0, "114000"),
            (2.69e-7, "0.000000269"),
            (1.1e9, "1100000000"),
            (0.123_456_789_012, "0.123456789012"),
            (-55.1, "-55.1"),
            (0.0, "0"),
        ] {
            assert_eq!(digits(value), printed);
        }
    }

    /// The exponents of the base units in `a*b^2` or `a/(b c)`.
    fn dimensions(unit: &str) -> BTreeMap<String, i32> {
        let mut out = BTreeMap::new();
        for (part, sign) in unit.split('/').zip([1, -1]) {
            for factor in part.trim_matches(['(', ')']).split(['*', ' ']) {
                let (name, power) = factor.split_once('^').unwrap_or((factor, "1"));
                let base: &[(&str, i32)] = match name {
                    "1" => &[],
                    "Pa" => &[("kg", 1), ("m", -1), ("s", -2)],
                    "J" => &[("kg", 1), ("m", 2), ("s", -2)],
                    "W" => &[("kg", 1), ("m", 2), ("s", -3)],
                    _ => &[(name, 1)],
                };
                for (name, exponent) in base {
                    let sum = out.entry((*name).to_owned()).or_insert(0);
                    *sum += sign * exponent * power.parse::<i32>().unwrap();
                }
            }
        }
        out.retain(|_, exponent| *exponent != 0);
        out
    }

    #[test]
    fn a_usual_unit_has_the_dimensions_of_the_sealed_one() {
        for (sealed, usual) in UNITS {
            assert_eq!(dimensions(sealed), dimensions(usual), "{usual}");
        }
        assert_ne!(dimensions("m^2*s^-2"), dimensions("J/(kg K)"));
        assert_ne!(dimensions("m^-1*kg*s^-2"), dimensions("J/kg"));
    }

    #[test]
    fn a_record_that_would_be_left_out_is_refused() {
        let honest = rows("p", TABLE, "").ok().unwrap();
        assert_eq!(honest.len(), 1);
        assert_eq!(honest[0].spread, Some((0.02, 0.68)));
        assert_eq!(honest[0].model, None);
        for (from, to) in [
            ("absolute\t0.02\t1", "relative\t0.02\t1"),
            ("absolute\t0.02\t1", "absolute\t0.02\tK"),
            ("\ttabulated", "\tlinear"),
            ("claim-1\tobs-1", "claim-1\tobs-1,obs-2"),
            ("claim-1\tobs-1", "claim-1\tobs-2"),
            ("uncertainty\tclaim-1", "uncertainty\tclaim-2"),
            ("0.8640000000000001", "inf"),
            (
                "uncertainty",
                "validity\tclaim-1\ttemperature\t280\t300\tK\nuncertainty",
            ),
        ] {
            let planted = TABLE.replacen(from, to, 1);
            assert_ne!(planted, TABLE, "{from:?}");
            let refused = rows("p", &planted, "").err();
            let refused = refused.unwrap_or_else(|| panic!("{to:?} was accepted"));
            assert_eq!(refused.code, "FCHEM-DATA-PACK-RULE", "{to:?}");
        }
    }

    #[test]
    fn fw50_rules_flag_foams_and_network_models_but_not_the_pcm_reference() {
        assert_eq!(
            model_basis(FW50_MA11101896, "pcm_mass_fraction_dsc_eq4", "PUF-PCM5.0"),
            Some("Eq. 4 DSC enthalpy ratio")
        );
        assert_eq!(
            model_basis(FW50_MA11101896, "pcm_mass_fraction_dsc_eq4", "PCM"),
            None
        );
        assert_eq!(
            model_basis(FW50_POLYM13081255, "crosslink_density_dma_affine", "L1"),
            Some("affine elasticity at 1 Hz")
        );
        assert_eq!(
            model_basis(
                FW50_IJMS23147904,
                "crosslink_density_dma_10Hz_affine",
                "SUPUR-1"
            ),
            Some("affine elasticity at 10 Hz")
        );
        assert_eq!(
            model_basis(
                FW50_IJMS23147904,
                "crosslink_density_flory_rehner_toluene",
                "SUPUR-1"
            ),
            Some("Flory-Rehner in toluene at 295 K")
        );
        assert_eq!(
            model_basis("detached", "crosslink_density_dma_affine", "L1"),
            None
        );
    }
}
