//! BD-045.07: e2e check J-B-02/requirement subject: the state-qualified subject parts of TASK-J-B-02-01's atom
//! `(obs probe_tack_work :after E)` built through the public API from the bead-owned fixture
//! `data/journeys/j-b-02-coating-refusal/fixtures/requirement_subject.toml`, one §56.0 line per part.
//!
//! Parts: the coating `SpecimenRef` (virtual, conditioned), the ordered `ExposureHistoryId` of E (aging, skin-oil,
//! humidity), the `StateCheckpointRef` chain (root and one per segment, verified against the specimen and E), and the
//! `ReadoutBinding` of the tack protocol to the final checkpoint with its cache key. The fixture check keeps ambient RH
//! (segment rows) and specimen moisture (checkpoint rows) apart; the planted case copies the humidity segment's ambient
//! RH into the last checkpoint's specimen moisture, and the check must refuse it.
//!
//! Lines are non-journey checks (`journey` null, the journey in `stage` and `journey_id`): J-B-02's `journey.toml`
//! (BD-018) declares no `requirement` stage and no stage owned by `fchem-specimen`, so a journey line here would name a
//! stage the journey does not have.
//!
//! Green proves: every part builds from the fixture, the chain verifies, a rerun gives the same parts, and the fixture
//! check refuses ambient RH as specimen moisture. Green does NOT prove: BD-066's journey composition or its stage
//! outcomes, BD-041's formulation and route ids (stand-ins here), any moisture or tack value, or `crates_exercised`
//! (G-SUB-06 reads BD-066's receipt; this crate was created 2026-11-30).

mod support;

use fchem_elements::Rational;
use fchem_elements::codec;
use fchem_registry::{FormulationId, ProcessRouteId};
use fchem_specimen::{
    CandidateDesign, ExposureHistory, ExposureSegment, ReadoutBinding, Reservoirs, SegmentKind,
    SegmentSpec, SpecimenRef, StateCheckpointRef,
};
use std::collections::BTreeMap;
use std::time::Instant;
use support::{LogLine, b3};

const BEAD: &str = "BD-045.07";
const CRATE_CREATED: &str = "2026-11-30";
const FIXTURE: &str =
    include_str!("../../../data/journeys/j-b-02-coating-refusal/fixtures/requirement_subject.toml");
const STAND_IN_DOMAIN: &str = "org.franken-chemistry.test-stand-in.v1";

type Table = BTreeMap<String, String>;

/// The TOML subset the fixture uses: comments, `[[name]]` headers, `key = "string"`.
fn tables(text: &str) -> (Table, Vec<(String, Table)>) {
    let (mut top, mut rows) = (Table::new(), Vec::<(String, Table)>::new());
    for line in text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        if let Some(name) = line.strip_prefix("[[").and_then(|l| l.strip_suffix("]]")) {
            rows.push((name.to_owned(), Table::new()));
        } else if let Some((key, value)) = line.split_once('=') {
            let value = value.trim();
            let value = value
                .strip_prefix('"')
                .and_then(|v| v.strip_suffix('"'))
                .unwrap_or(value);
            let target = match rows.last_mut() {
                Some((_, row)) => row,
                None => &mut top,
            };
            assert!(
                target
                    .insert(key.trim().to_owned(), value.to_owned())
                    .is_none(),
                "duplicate key in {line}"
            );
        }
    }
    (top, rows)
}

struct Fixture {
    top: Table,
    conditioning: Vec<Table>,
    segments: Vec<Table>,
    checkpoints: Vec<Table>,
}

fn parse(text: &str) -> Fixture {
    let (top, rows) = tables(text);
    let pick = |name: &str| {
        rows.iter()
            .filter(|(n, _)| n == name)
            .map(|(_, t)| t.clone())
            .collect()
    };
    Fixture {
        conditioning: pick("conditioning"),
        segments: pick("segment"),
        checkpoints: pick("checkpoint"),
        top,
    }
}

fn rational(text: &str) -> Result<Rational, String> {
    text.parse().map_err(|e| format!("{text:?}: {e:?}"))
}

fn segment(row: &Table) -> Result<ExposureSegment, String> {
    let get = |k: &str| {
        row.get(k)
            .map(String::as_str)
            .ok_or_else(|| format!("segment row lacks {k}"))
    };
    let kind = match get("kind")? {
        "exposure" => SegmentKind::Exposure,
        "recovery" => SegmentKind::Recovery,
        other => return Err(format!("segment kind {other:?}")),
    };
    ExposureSegment::new(SegmentSpec {
        kind,
        duration_s: rational(get("duration_s")?)?,
        temperature_k: rational(get("temperature_k")?)?,
        ambient_rh: rational(get("ambient_rh")?)?,
        medium: get("medium")?.to_owned(),
        strain: rational(get("strain")?)?,
        irradiance_w_m2: rational(get("irradiance_w_m2")?)?,
    })
    .map_err(|e| e.to_string())
}

fn is_digest(text: &str) -> bool {
    text.strip_prefix("b3:").is_some_and(|h| {
        h.len() == 64
            && h.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

/// The fixture check: ambient RH on environment rows only, specimen moisture on checkpoint rows only, one checkpoint
/// per chain link, and a stated specimen moisture only with its own measurement digest.
fn check_fixture(f: &Fixture) -> Result<(), String> {
    for row in f.conditioning.iter().chain(&f.segments) {
        if !row.contains_key("ambient_rh") {
            return Err(format!(
                "environment row {:?} lacks ambient_rh",
                row.get("name")
            ));
        }
        if row.contains_key("specimen_moisture") {
            return Err(format!(
                "environment row {:?} carries specimen_moisture",
                row.get("name")
            ));
        }
    }
    if f.checkpoints.len() != f.segments.len() + 1 {
        return Err(format!(
            "{} checkpoints for {} segments",
            f.checkpoints.len(),
            f.segments.len()
        ));
    }
    for (k, row) in f.checkpoints.iter().enumerate() {
        if row.get("depth").map(String::as_str) != Some(k.to_string().as_str()) {
            return Err(format!("checkpoint {k} has depth {:?}", row.get("depth")));
        }
        if row.contains_key("ambient_rh") {
            return Err(format!(
                "checkpoint {k} carries ambient_rh, an environment field"
            ));
        }
        let moisture = row
            .get("specimen_moisture")
            .ok_or(format!("checkpoint {k} lacks specimen_moisture"))?;
        let source = row
            .get("specimen_moisture_source")
            .ok_or(format!("checkpoint {k} lacks its moisture source"))?;
        match (moisture.as_str(), source.as_str()) {
            ("unstated", "unstated") => {}
            ("unstated", _) => {
                return Err(format!(
                    "checkpoint {k}: an unstated moisture cites a source"
                ));
            }
            (value, source) if !is_digest(source) => {
                let ambient = k
                    .checked_sub(1)
                    .and_then(|i| f.segments[i].get("ambient_rh"));
                return Err(if ambient.map(String::as_str) == Some(value) {
                    format!(
                        "checkpoint {k}: ambient RH accepted as specimen moisture ({value} copied from its segment)"
                    )
                } else {
                    format!(
                        "checkpoint {k}: specimen moisture {value} without its own measurement digest"
                    )
                });
            }
            (value, _) => {
                rational(value)?;
            }
        }
    }
    Ok(())
}

struct Parts {
    lines: Vec<String>,
    stable: Vec<String>,
}

fn stand_in(label: &str) -> [u8; 32] {
    fs_blake3::hash_domain(STAND_IN_DOMAIN, label.as_bytes()).0
}

fn build(f: &Fixture) -> Parts {
    check_fixture(f).expect("honest fixture");
    let top = |k: &str| {
        f.top
            .get(k)
            .unwrap_or_else(|| panic!("fixture lacks {k}"))
            .as_str()
    };
    assert_eq!(top("journey_id"), "J-B-02");
    assert_eq!(top("owner_crate"), "fchem-specimen");
    let fixture_input = b3(FIXTURE.as_bytes());
    let mut lines = Vec::new();
    let mut stable = Vec::new();
    let mut log = |part: &str, id: String, started: Instant, extra: Vec<(&str, String)>| {
        let mut line = LogLine::check(BEAD, format!("j-b-02/requirement-subject/{part}"), started)
            .input("fixture", fixture_input.clone())
            .extra("journey_id", support::json_str("J-B-02"))
            .extra("task", support::json_str(top("task")))
            .extra("part", support::json_str(part))
            .extra("id", support::json_str(&id))
            .extra("crate_created", support::json_str(CRATE_CREATED));
        for (k, v) in extra {
            line = line.extra(k, v);
        }
        lines.push(line.render());
        stable.push(format!("{part}|{id}"));
    };

    let started = Instant::now();
    let design = CandidateDesign {
        formulation: FormulationId::from_full_bytes(stand_in(top("formulation_label"))),
        route: ProcessRouteId::from_full_bytes(stand_in(top("route_label"))),
    };
    let conditioning: Vec<_> = f
        .conditioning
        .iter()
        .map(|r| segment(r).expect("conditioning"))
        .collect();
    let specimen = SpecimenRef::virtual_specimen(design, top("geometry"))
        .solver(top("solver"), top("solver_version"))
        .seed(top("seed").parse().expect("seed"))
        .conditioning(conditioning)
        .build()
        .expect("coating specimen");
    assert!(specimen.is_synthetic() && specimen.lot().is_none());
    log(
        "specimen",
        specimen.display(),
        started,
        vec![
            ("synthetic", "true".to_owned()),
            (
                "conditioning",
                support::json_str(&specimen.conditioning_id().unwrap().display()),
            ),
        ],
    );

    let started = Instant::now();
    let history = ExposureHistory::new(
        f.segments
            .iter()
            .map(|r| segment(r).expect("segment"))
            .collect(),
    );
    let names: Vec<String> = f
        .segments
        .iter()
        .map(|r| support::json_str(&r["name"]))
        .collect();
    log(
        "exposure",
        history.display(),
        started,
        vec![("segments", format!("[{}]", names.join(",")))],
    );

    let reservoirs = |row: &Table| {
        let mut r = Reservoirs::new();
        if row["specimen_moisture"] != "unstated" {
            r.insert(
                "specimen_moisture".to_owned(),
                rational(&row["specimen_moisture"]).expect("moisture"),
            );
        }
        r
    };
    let started = Instant::now();
    let mut chain = vec![
        StateCheckpointRef::root(
            &specimen,
            top("age_reference"),
            top("schema"),
            reservoirs(&f.checkpoints[0]),
        )
        .expect("root"),
    ];
    for row in &f.checkpoints[1..] {
        let next = chain
            .last()
            .unwrap()
            .advance(&history, reservoirs(row))
            .expect("advance");
        chain.push(next);
    }
    StateCheckpointRef::verify_chain(&chain, &specimen, &history)
        .expect("the chain matches specimen and E");
    for (k, checkpoint) in chain.iter().enumerate() {
        log(
            &format!("checkpoint-{k}"),
            checkpoint.display(),
            started,
            vec![
                (
                    "time_s",
                    support::json_str(&checkpoint.time_s().to_string()),
                ),
                (
                    "specimen_moisture",
                    support::json_str(&f.checkpoints[k]["specimen_moisture"]),
                ),
                ("pack_safe_len", checkpoint.pack_safe().len().to_string()),
            ],
        );
    }

    let started = Instant::now();
    let protocol = fs_blake3::hash_domain(STAND_IN_DOMAIN, top("protocol").as_bytes());
    let binding = ReadoutBinding::new(protocol, chain.last().unwrap());
    log(
        "readout-binding",
        binding.checkpoint().display(),
        started,
        vec![
            ("protocol", support::json_str(top("protocol"))),
            (
                "cache_key",
                support::json_str(&format!("b3:{}", binding.cache_key().to_hex())),
            ),
        ],
    );
    let _ = codec::encode(&specimen);
    Parts { lines, stable }
}

#[test]
fn e2e_j_b_02_requirement_subject_parts_are_built_and_logged() {
    let fixture = parse(FIXTURE);
    let first = build(&fixture);
    let second = build(&parse(FIXTURE));
    assert_eq!(
        first.stable, second.stable,
        "the subject parts are not reproducible"
    );
    assert_eq!(
        first.lines.len(),
        1 + 1 + 4 + 1,
        "specimen, exposure, four checkpoints, readout binding"
    );
    for line in &first.lines {
        assert!(
            line.contains("\"journey\":null") && line.contains("\"outcome\":\"PASS\""),
            "{line}"
        );
    }
    support::emit(
        "bd-045-07-e2e-j-b-02-requirement-subject.jsonl",
        &first.lines,
    );
}

#[test]
fn e2e_j_b_02_planted_ambient_rh_as_specimen_moisture_is_refused() {
    let started = Instant::now();
    let honest = parse(FIXTURE);
    let mut planted = parse(FIXTURE);
    let last = planted.checkpoints.len() - 1;
    let ambient = planted.segments[last - 1]["ambient_rh"].clone();
    planted.checkpoints[last].insert("specimen_moisture".to_owned(), ambient.clone());
    let err = match check_fixture(&planted) {
        Ok(()) => panic!("ambient RH accepted as specimen moisture"),
        Err(e) => e,
    };
    assert!(
        err.contains("ambient RH accepted as specimen moisture"),
        "{err}"
    );
    // A second shape: the environment field moved onto a checkpoint row.
    let mut moved = parse(FIXTURE);
    moved.checkpoints[last].insert("ambient_rh".to_owned(), ambient);
    assert!(
        check_fixture(&moved)
            .expect_err("ambient_rh on a checkpoint")
            .contains("environment field")
    );
    // A stated moisture with its own measurement digest passes, so the check is not "never state moisture".
    let mut sourced = parse(FIXTURE);
    sourced.checkpoints[last].insert("specimen_moisture".to_owned(), "3/100".to_owned());
    sourced.checkpoints[last].insert(
        "specimen_moisture_source".to_owned(),
        format!("b3:{}", "ab".repeat(32)),
    );
    check_fixture(&sourced).expect("a sourced specimen moisture is accepted");
    check_fixture(&honest).expect("honest control");
    let line = LogLine::check(
        BEAD,
        "j-b-02/requirement-subject/planted-ambient-rh-as-moisture",
        started,
    )
    .input("fixture", b3(FIXTURE.as_bytes()))
    .extra("journey_id", support::json_str("J-B-02"))
    .extra("caught", support::json_str(&err))
    .render();
    support::emit("bd-045-07-e2e-j-b-02-planted.jsonl", &[line]);
}
