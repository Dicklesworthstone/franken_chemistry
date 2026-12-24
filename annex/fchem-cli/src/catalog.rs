//! `fchem catalog query`: the measurements in the sealed packs, as their articles state them (FW-76.09).
//!
//! `fchem-packs` reads each source table and compiles it. Nothing is printed unless that gives exactly the sealed pack
//! and the rights record allows publishing.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use fchem_packs::emit::material_tsv::{self, SOURCE_FILE};
use fchem_packs::rights::Purpose;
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

/// The rows of one source table. A record that this command would have to leave out is an error.
fn rows(pack: &str, table: &str) -> Result<Vec<Row>, Refused> {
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
        });
    }
    Ok(out)
}

/// The measurements of one pack, after both checks.
fn read(root: &Path, pack: &SealedPack) -> Result<(Source, Vec<Row>), Refused> {
    let id = pack.entry.pack_id.as_str();
    let rights = profile(root, id, None, |e, _| refused(e))?;
    if !rights
        .rows
        .iter()
        .any(|row| row.purpose == Purpose::Publish && row.allowed)
    {
        return Err(Refused::typed(
            "FCHEM-DATA-RIGHTS-PURPOSE",
            format!(
                "{id}: the rights record {} does not allow Publish",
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
    Ok((source, rows(id, table)?))
}

/// One line per property and pack: how many values, the lowest and the highest.
fn summary(rows: &[Row]) -> Vec<String> {
    rows.chunk_by(|a, b| (&a.property, &a.pack) == (&b.property, &b.pack))
        .map(|group| {
            // `rows` is sorted by value within a group.
            let (first, last) = (&group[0], &group[group.len() - 1]);
            format!(
                "{{\"property\":{},\"pack\":{},\"values\":{},\"lowest\":{},\"highest\":{},\"unit\":{}}}",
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

fn measurement(row: &Row) -> String {
    let (half, confidence) = row.spread.map_or_else(
        || ("null".to_owned(), "null".to_owned()),
        |(half, confidence)| (digits(half), digits(confidence)),
    );
    format!(
        "{{\"property\":{},\"sample\":{},\"value\":{},\"plus_minus\":{half},\"unit\":{},\"confidence\":{confidence},\"pack\":{},\"method\":{},\"place\":{}}}",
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
        let text = text.to_ascii_lowercase();
        found.retain(|row| row.property.to_ascii_lowercase().contains(&text));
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
    let measurements = property.map_or_else(
        || "null".to_owned(),
        |_| {
            let rows: Vec<String> = found.iter().map(measurement).collect();
            format!("[{}]", rows.join(","))
        },
    );
    Ok(format!(
        "{{\"schema\":\"fchem.catalog-query.v1\",\"pack\":{},\"property\":{},\"values\":{},\"properties\":[{}],\"measurements\":{measurements},\"sources\":[{}],\"limitations\":{}}}",
        json::optional(pack),
        json::optional(property),
        found.len(),
        summary(&found).join(","),
        sources.join(","),
        json::strings(&LIMITATIONS),
    ))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{UNITS, digits, rows};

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
        let honest = rows("p", TABLE).ok().unwrap();
        assert_eq!(honest.len(), 1);
        assert_eq!(honest[0].spread, Some((0.02, 0.68)));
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
            let refused = rows("p", &planted).err();
            let refused = refused.unwrap_or_else(|| panic!("{to:?} was accepted"));
            assert_eq!(refused.code, "FCHEM-DATA-PACK-RULE", "{to:?}");
        }
    }
}
